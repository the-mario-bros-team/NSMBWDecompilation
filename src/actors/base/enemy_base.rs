//! `dEn_c`: 60 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80095240ThisArr, ActUnk800971f0ThisArr, ActUnk800a0550OtherArr, ActUnk800a0700TargetArr, ActUnk800a0a30ThisArr, ActUnk800a16a0ThisArr, ActUnk800a1830ThisArr};
use crate::game::layouts::{ActUnk800a1370ThisArr, RecRecA802f0660D, RecRecB802f06c0D, RecRecC802f0780D, RecW223ARecord, RecW223Block802f07a0, RecW223RecordE, RecW223cLabelTable, RecW223cRecordA, RecW223cRecordB, RecW84RecordTail, RecW84VariantTable};
use crate::game::layouts::{ActUnk80094e80VtableView, ActUnk80095130VtableView, ActUnk80095240VtableView, ActUnk80095c20VtableView, ActUnk80095c80VtableView, ActUnk80096330VtableView, ActUnk80096780VtableView, ActUnk80096790VtableView, ActUnk800967a0VtableView, ActUnk800967f0VtableView, ActUnk80097250VtableView, ActUnk80097700VtableView, ActUnk80097c40VtableView, ActUnk80097f70VtableView, ActUnk800a02d0VtableView, ActUnk800a0550VtableView, ActUnk800a0700VtableView, ActUnk800a0a30VtableView, ActUnk800a0dc0VtableView, ActUnk800a0ea0PositionView, ActUnk800a0ea0VtableView, ActUnk800a0fb0VtableView, ActUnk800a1190VtableView, ActUnk800a16a0VtableView, ActUnk800a1980VtableView, ActUnk800a1c80VtableView, ActUnk800a2670VtableView, ActUnk800a2750VtableView};
use crate::game::layouts::{DEnCHolder, DEnCInterfaceVtable, DEnCKind, DEnCKindPtr, DEnCOwner, DEnCOwnerVtable, DEnCPoint, DEnCRecorder, DEnCSlotVtable};
use crate::game::layouts::{DBgParameter, DCc, PlUnk80429f10, SFStateVirtualID};
use crate::game::layouts::{DaPlBase};
use crate::game::layouts::{DAcPy, DActorMultiState, FBase};
use crate::game::stage::*;
use crate::game::layouts::{DActor, DBaseActor, DEn};


// ---------------------------------------------------------------------------
// 0x80094E80
// ---------------------------------------------------------------------------

/// Constructs the `Wm` actor base object.
///
/// The storage is the incoming `r3`; the constructor installs two interface
/// sub-objects at `+0x394` and `+0x3D4` with their descriptor tables, runs
/// `0x8015FC90` over both, builds the marker record at `+0x484` through
/// [`d_ice_mng_construct`], allocates the 4-byte holder at `+0x51C`, and seeds the
/// position/scale defaults from `sdata2`.
///
/// # Original
/// - Ghidra: `FUN_80094e80` at `0x80094E80` (556 bytes)
/// - Symbol: `dEn_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/80094e80_FUN_80094e80.c`
/// - Removed: the modelled `0x802DCD60`/`0x802DCDAC` calls. They are the
///   `_savegpr_22`/`_restgpr_22` compiler helpers (register spill/restore
///   only); the object is the incoming `r3`.
/// - observed: `iVar4 = FUN_802dcd60();` followed by the literal store list and
///   the calls `FUN_80064110`, `FUN_8015fc90` (twice), `FUN_800b8440`,
///   `FUN_802b9210(4)` and `FUN_800646e0(...,3)`.
///
/// # Arguments
/// - `param_1`: object under construction (`r3`).
///
/// # Side effects
/// Writes the whole object, allocates 4 bytes for `+0x51C` and releases any
/// previous `+0x51C` holder through its vtable slot `+8`.
///
/// # Safety
/// `param_1` must be a writable object of at least `0x524` bytes and the two
/// `0x8015FC90` calls must stay inside it.
///
/// # Confidence
/// medium - every offset, vtable address and call is literal; the three
/// `sdata2` words copied into the object (`W69_F_SCALE`, `W69_W_114`,
/// `W69_W_F8`) hold values that were not read from the image.
pub unsafe fn d_en_ctor(param_1: usize) {
    let this = param_1;
    platform::call1(0x8006_4110, this as u32);
    // First interface sub-object at +0x394.
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR, 0x8031_1EB8);
    write_u32(this + DEn::OFFSET_VPTR, 0x8030_EBB8);
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0x4, 0x8031_1F28);
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0x8, 0x802F_EAF8);
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0xC, 0x8031_1F58);
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0x10, 0x8031_1F70);
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0x14, this as u32);
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0x18, 0);
    platform::call4(
        0x8015_FC90,
        (this + 0x3B0) as u32,
        (this + 0x39C) as u32,
        (this + 0x3A0) as u32,
        0x8037_7A04,
    );
    // Second interface sub-object at +0x3D4.
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0x40, 0x8031_1F28);
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0x4, 0x8031_1EF8);
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0x44, 0x802F_EAF8);
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0x48, 0x8031_1F58);
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0x4C, 0x8031_1F70);
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0x50, this as u32);
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0x54, 0);
    platform::call4(
        0x8015_FC90,
        (this + 0x3EC) as u32,
        (this + 0x3D8) as u32,
        (this + 0x3DC) as u32,
        0x8037_7A04,
    );
    let scale = read_u32(W69_F_SCALE);
    let zero = read_u32(W69_F_ZERO);
    // Final interface word set and the actor vtable.
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0x40, 0x8031_1EF8);
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR + 0x7C, (this + 0x398) as u32);
    write_u32(this + DActorMultiState::OFFSET_STATE_MGR, 0x8031_1E78);
    write_u32(this + DEn::OFFSET_VPTR, 0x8031_1BE0);
    DEn::at(this as usize).set_death_pending(0);
    DEn::at(this as usize).set_unk_438(0);
    DEn::at(this as usize).move_offset().set_x(f32::from_bits(zero));
    DEn::at(this as usize).move_offset().set_y(f32::from_bits(zero));
    DEn::at(this as usize).move_offset().set_z(f32::from_bits(zero));
    DEn::at(this as usize).set_unk_45a(false);
    DEn::at(this as usize).set_unk_45c(false);
    DEn::at(this as usize).set_unk_45e(false);
    DEn::at(this as usize).boyo_scale().set_x(f32::from_bits(scale));
    DEn::at(this as usize).boyo_scale().set_y(f32::from_bits(scale));
    DEn::at(this as usize).boyo_scale().set_z(f32::from_bits(scale));
    DEn::at(this as usize).set_boyo_unk_0c(f32::from_bits(scale));
    DEn::at(this as usize).set_boyo_unk_14(0);
    DEn::at(this as usize).set_ice_mng_owner(this as u32);
    d_ice_mng_construct(this + 0x484, this as u32);
    DEn::at(this as usize).set_timer_0(0);
    DEn::at(this as usize).set_timer_1(0);
    DEn::at(this).set_unk_510(1);
    DEn::at(this).set_unk_514(0x8031_1E60);
    DEn::at(this).set_unk_518(0);
    DEn::at(this).set_unk_51c(0);
    DEn::at(this).set_unk_520(this as u32);
    // 4-byte holder; the vtable at +0 is the ordinary single-word allocator.
    let holder = platform::call1(0x802B_9210, 4);
    if holder != 0 {
        DEnCHolder::at(holder as usize).set_unk_0(0x8030_5C50);
    }
    let previous = DEn::at(this).unk_51c() as usize;
    if previous != 0 {
        let vtable = read_u32(previous) as usize;
        platform::call2(ActUnk80094e80VtableView::at(vtable).unk_8() as usize, previous as u32, 1);
    }
    let slot_114 = read_u32(W69_W_114);
    let slot_f8 = read_u32(W69_W_F8);
    let zero_alt = read_u32(W69_F_ZERO);
    DEn::at(this).set_unk_51c(holder);
    DBaseActor::at(this as usize).set_gravity(f32::from_bits(slot_114));
    DBaseActor::at(this as usize).speed_target().set_x(f32::from_bits(zero_alt));
    DBaseActor::at(this as usize).speed_target().set_y(f32::from_bits(slot_f8));
    DBaseActor::at(this as usize).speed_target().set_z(f32::from_bits(zero_alt));
    DEn::at(this as usize).set_saved_gravity(f32::from_bits(slot_114));
    DEn::at(this as usize).set_saved_speed_target_y(f32::from_bits(slot_f8));
    DEn::at(this as usize).set_saved_fall_speed_limit(f32::from_bits(slot_f8));
    platform::call2(0x8006_46E0, this as u32, 3);
    DActor::at(this as usize).set_exec_stop_mask(8);
    DEn::at(this).set_unk_4fc(0);
    DEn::at(this as usize).set_timer_2(0);
    DEn::at(this as usize).set_timer_3(0);
    DEn::at(this as usize).set_timer_4(0);
    DEn::at(this as usize).set_timer_5(0);
}

// ---------------------------------------------------------------------------
// 0x80095130
// ---------------------------------------------------------------------------

/// Destroys a `Wm` actor base object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80095130` at `0x80095130` (160 bytes)
/// - Symbol: `dEn_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/80095130_FUN_80095130.c`
/// - observed: the `+0x514` vtable store to `&DAT_80311e60`, the release of the
///   `+0x51C` holder through vtable slot `+8` with argument `1`, then
///   `FUN_800b84e0(param_1 + 0x484,0xffffffff)`, `FUN_80067270(param_1,0)` and
///   the `0 < param_2` free through `0x80162920`.
///
/// # Arguments
/// - `this`: object to destroy, or `0`.
/// - `size`: byte size; the storage is released only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Reinstalls the base vtable at `+0x514`, releases the `+0x51C` holder and the
/// marker record at `+0x484`, unlinks the object from its manager, and frees it.
///
/// # Safety
/// A non-null `this` must be a live object built by [`d_en_ctor`].
///
/// # Confidence
/// high - every store, vtable slot and call is literal. The export prints
/// `(undefined4 *)(param_1 + 0x514) != (undefined4 *)0x0`, an address-versus-null
/// test that is always true once `this` is non-null; the code keeps only the
/// always-taken path.
pub unsafe fn d_en_dtor(this: usize, size: i32) -> usize {
    if this != 0 {
        let holder = DEn::at(this).unk_51c() as usize;
        DEn::at(this).set_unk_514(0x8031_1E60);
        if holder != 0 {
            let vtable = read_u32(holder) as usize;
            platform::call2(ActUnk80095130VtableView::at(vtable).unk_8() as usize, holder as u32, 1);
        }
        d_ice_mng_destruct(this + 0x484, -1);
        platform::call2(0x8006_7270, this as u32, 0);
        if size > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800951D0
// ---------------------------------------------------------------------------

/// Refreshes the cached position and runs one ground query.
///
/// # Original
/// - Ghidra: `FUN_800951d0` at `0x800951D0` (104 bytes)
/// - Symbol: `dEn_c::postCreate(fBase_c::MAIN_STATE_e)`
/// - Evidence: `work/ghidra/main-gb/export/800951d0_FUN_800951d0.c`
/// - observed: `FUN_80097f40();`, then
///   `FUN_80075270((double)*(float *)(param_1 + 0xac), (double)*(float *)(param_1 + 0xb0),
///   *(undefined1 *)(param_1 + 0x38f), 0)`; a non-zero result sets `+0x45D = 1`;
///   then `thunk_FUN_80161da0(param_1,param_2)`.
///
/// # Arguments
/// - `this`: `Wm` actor.
/// - `mode`: forwarded unchanged to `0x80161DA0`.
///
/// # Side effects
/// Copies `+0x47C` → `+0x464..+0x46C` (via [`d_en_boyon_init`]), sets `+0x45D` when
/// the ground query succeeds, and calls `0x80161DA0`.
///
/// # Safety
/// `this` must be a live actor of at least `0x524` bytes with a readable
/// `+0x47C` back-pointer.
///
/// # Confidence
/// medium - the argument order and the `+0x45D` store are literal, but the
/// export prints `FUN_80097f40()` without arguments (the register still holds
/// `this`), which the body restores.
pub unsafe fn d_en_post_create(this: usize, mode: u32) {
    d_en_boyon_init(this);
    let ground = call_f32x2_u32x2(
        0x8007_5270,
        DBaseActor::at(this as usize).pos().x(),
        DBaseActor::at(this as usize).pos().y(),
        DActor::at(this as usize).layer() as u32,
        0,
    );
    if ground != 0 {
        DEn::at(this as usize).set_in_water(true);
    }
    platform::call2(0x8016_1DA0, this as u32, mode);
}

// ---------------------------------------------------------------------------
// 0x80095240
// ---------------------------------------------------------------------------

/// Runs one frame of the `Wm` actor state machine.
///
/// # Original
/// - Ghidra: `FUN_80095240` at `0x80095240` (572 bytes)
/// - Symbol: `dEn_c::preExecute()`
/// - Evidence: `work/ghidra/main-gb/export/80095240_FUN_80095240.c`
/// - observed: the `0x800643f0` early-out, the `+0x394` interface lookup through
///   vtable slot `+0x28` and `+0x14` with descriptor `&DAT_80358004`, the
///   `+0x150`/`+0x218`/`+0x144` state switches, the `+0x50C`/`+0x500..+0x50A`
///   countdown block, the `+0x432` transition that sets `+0x390` and calls
///   `0x80097e30`, the `+0x228` tail call and the `countLeadingZeros` return.
///
/// # Arguments
/// - `this`: `Wm` actor.
///
/// # Returns
/// `1` when the byte at `+0x0B` is zero, `0` otherwise - the export computes
/// `countLeadingZeros(byte) >> 5`, which is exactly that test.
///
/// # Side effects
/// Calls up to five virtual slots, decrements the seven timers at
/// `+0x50C`/`+0x500..+0x50A`, and may set the `+0x390` "entered" flag.
///
/// # Safety
/// `this` must be a live actor with readable vtables at `+0x394` and `+0x60`.
///
/// # Confidence
/// medium - the control flow, offsets and calls are literal, but the status test
/// `-1 < (int)(-uVar2 | uVar2)` returned by vtable slot `+0x14` is kept verbatim
/// because its meaning could not be recovered.
pub unsafe fn d_en_pre_execute(this: usize) -> u32 {
    if platform::call1(0x8006_43F0, this as u32) == 0 {
        return 0;
    }
    if ActUnk80095240ThisArr::at(this).unk_390() == 0 {
        // Interface sub-object at +0x394: vtable slot +0x28 returns the state
        // owner, whose slot +0x14 is looked up with the 0x80358004 descriptor.
        let interface_vtable = ActUnk80095240ThisArr::at(this).unk_394() as usize;
        let owner = platform::call1(DEnCInterfaceVtable::at(interface_vtable).unk_28() as usize, (this + 0x394) as u32);
        let owner_vtable = DEnCOwner::at(owner as usize).unk_0() as usize;
        let status = platform::call2(DEnCOwnerVtable::at(owner_vtable).unk_14() as usize, owner, 0x8035_8004);
        // `neg`/`or`/`rlwinm. r0,r0,1,31,31` is the `status != 0` test
        // (`0x800952A0`-`0x800952AC`), not a sign test on the word.
        if status == 0 {
            let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
            if platform::call1(ActUnk80095240VtableView::at(vtable).unk_150() as usize, this as u32) != 0 {
                let word = read_u32(read_u32(W69_G_INPUT_STATE) as usize + 0x30);
                if word & 2 == 0 {
                    if word & 4 == 0 {
                        if word & 1 != 0 {
                            platform::call1(ActUnk80095240VtableView::at(vtable).unk_214() as usize, this as u32);
                        }
                    } else if platform::call1(ActUnk80095240VtableView::at(vtable).unk_218() as usize, this as u32) != 0 {
                        platform::call2(ActUnk80095240VtableView::at(vtable).unk_144() as usize, this as u32, 1);
                    }
                } else if platform::call1(ActUnk80095240VtableView::at(vtable).unk_218() as usize, this as u32) != 0 {
                    platform::call2(ActUnk80095240VtableView::at(vtable).unk_144() as usize, this as u32, 0);
                }
            }
        }
    }
    if DEn::at(this as usize).death_pending() == 0 {
        if DEn::at(this).unk_50c() != 0 {
            DEn::at(this).set_unk_50c(DEn::at(this).unk_50c() - 1);
        }
        for offset in [0x500usize, 0x502, 0x504, 0x506, 0x508, 0x50A] {
            let timer = read_u16(this + offset);
            if timer != 0 {
                write_u16(this + offset, timer - 1);
            }
        }
    } else {
        if ActUnk80095240ThisArr::at(this).unk_390() == 0 {
            DActor::at(this as usize).set_unk_390(true);
            d_en_set_nice_point_death(this);
            let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
            platform::call2(
                ActUnk80095240VtableView::at(vtable).unk_d4() as usize,
                this as u32,
                DEn::at(this as usize).death_state(),
            );
        }
        DEn::at(this as usize).set_death_pending(0);
    }
    let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
    platform::call1(ActUnk80095240VtableView::at(vtable).unk_228() as usize, this as u32);
    u32::from(ActUnk80095240ThisArr::at(this).unk_b() == 0)
}

// ---------------------------------------------------------------------------
// 0x80095480
// ---------------------------------------------------------------------------

/// `dEn_c::postExecute(fBase_c::MAIN_STATE_e)`: on `SUCCESS`, clears the actor's
/// `+0x34A` byte unless bit `8` of the `r13-0x5986` byte is set, then runs
/// `dActor_c::postExecute`.
///
/// # Original
/// - Ghidra: `FUN_80095480` at `0x80095480` (32 bytes)
/// - Symbol: `dEn_c::postExecute(fBase_c::MAIN_STATE_e)`
/// - Evidence: `work/ghidra/main-gb/export/80095480_FUN_80095480.c`
/// - observed: `if ((param_2 == 2) && ((*(byte *)(unaff_r13 + -0x5986) & 8) == 0))
///   { *(undefined1 *)(param_1 + 0x34a) = 0; }` followed by `FUN_80064490();`.
///
/// # Arguments
/// - `this`: `Wm` actor.
/// - `mode`: event/mode id; only the value `2` touches `+0x34A`.
///
/// # Side effects
/// Optionally clears `+0x34A` and calls `0x80064490(this, mode)`.
///
/// # Safety
/// `this` must be a live actor of at least `0x34B` bytes.
///
/// # Confidence
/// medium - the guard, the bit-3 test and the store are literal; the export
/// prints `FUN_80064490()` without arguments although its own export declares
/// `(undefined4 *param_1, int param_2)`, so the two registers are restored here.
pub unsafe fn d_en_post_execute(this: usize, mode: u32) {
    let actor = DEn { addr: this as u32 }.as_d_actor_multi_state().as_d_actor();
    if mode == MAIN_STATE_SUCCESS && read_u8(W69_G_PAUSE_FLAGS) & 8 == 0 {
        actor.set_unk_34a(0);
    }
    // dActor_c::postExecute, whose Rust body the gate checks.
    crate::game::player::d_actor_post_execute(this, mode);
}

// ---------------------------------------------------------------------------
// 0x800954A0
// ---------------------------------------------------------------------------

/// `dEn_c::preDraw`: whether `dActor_c::preDraw` allows drawing (0 or 1).
///
/// # Original
/// - Ghidra: `FUN_800954a0` at `0x800954A0` (44 bytes)
/// - Symbol: `dEn_c::preDraw()`
/// - Evidence: `work/ghidra/main-gb/export/800954a0_FUN_800954a0.c`
/// - observed: `uVar1 = FUN_80064540(); return (-uVar1 | uVar1) >> 0x1f;`
///
/// # Arguments
/// - `this`: forwarded to `0x80064540`.
///
/// # Returns
/// `1` when the status word is non-zero, `0` when it is zero.
///
/// # Side effects
/// One call to `0x80064540`.
///
/// # Safety
/// `this` must be acceptable to `0x80064540`.
///
/// # Confidence
/// medium - the shift idiom is a plain "non-zero" test; the parameter is
/// restored because the export declares `FUN_800954a0(void)` while its callee
/// `0x80064540` is declared `(int param_1)`.
pub unsafe fn d_en_pre_draw(this: usize) -> u32 {
    // dActor_c::preDraw, whose Rust body the gate checks.
    u32::from(crate::game::player::d_actor_pre_draw_80064540(this) != 0)
}

// ---------------------------------------------------------------------------
// 0x800954D0
// ---------------------------------------------------------------------------

/// Submits the `Wm_en_hit` effect at a three-word position record.
///
/// # Original
/// - Ghidra: `FUN_800954d0` at `0x800954D0` (80 bytes)
/// - Symbol: `dEn_c::hitdamageEffect(const mVec3_c&)`
/// - Evidence: `work/ghidra/main-gb/export/800954d0_FUN_800954d0.c`
/// - observed: `local_14 = param_2[1]; local_18 = *param_2;
///   local_10 = *(undefined4 *)(unaff_r2 + -0x6ea8);` then
///   `FUN_8016c890(s_Wm_en_hit_80311bb0,0,&local_18,0,0);`
///
/// # Arguments
/// - `_arg`: the first parameter is not read by the body.
/// - `point`: two-word source position; the third word comes from `sdata2`.
///
/// # Side effects
/// Builds a three-word stack record and calls `0x8016C890`.
///
/// # Safety
/// `point..point+8` must be readable; the name at `0x80311BB0` must be
/// NUL-terminated.
///
/// # Confidence
/// high - the record order and the five call arguments are literal; only the
/// third word's role (`// inferred:` z) is guessed.
pub unsafe fn d_en_hitdamage_effect(_arg: u32, point: usize) {
    let mut record = crate::platform::GuestLocal::new( [0u32;
 3]);
    record[0] = DEnCPoint::at(point).unk_0().to_bits();
    record[1] = DEnCPoint::at(point).unk_4().to_bits();
    record[2] = read_u32(W69_W_POINT_Z);
    platform::call5(
        0x8016_C890,
        0x8031_1BB0,
        0,
        record.as_mut_ptr() as u32,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x80095C20
// ---------------------------------------------------------------------------

/// Handles an event record by testing it through `0x800971F0`.
///
/// # Original
/// - Ghidra: `FUN_80095c20` at `0x80095C20` (92 bytes)
/// - Symbol: `dEn_c::Normal_VsPlHitCheck(dCc_c*, dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80095c20_FUN_80095c20.c`
/// - observed: `uVar2 = *(undefined4 *)(param_3 + 4);` then
///   `iVar1 = FUN_800971f0(param_1,uVar2);` and, when it is zero, the virtual
///   call `(**(code **)(*(int *)(param_1 + 0x60) + 0x220))(param_1,uVar2);`
///
/// # Arguments
/// - `this`: `Wm` actor.
/// - `_mode`: not read by the body.
/// - `event`: record whose second word is the event id.
///
/// # Side effects
/// One predicate call and, when it fails, one virtual call through slot
/// `+0x220`.
///
/// # Safety
/// `this` must carry a readable vtable at `+0x60`; `event..event+8` readable.
///
/// # Confidence
/// high - the load, the guard and the vtable slot are literal.
/// [`d_en_normal_vs_yoshi_hit_check`] has a byte-identical body.
pub unsafe fn d_en_normal_vs_pl_hit_check(this: usize, _mode: u32, event: usize) {
    let id = DCc::at(event).owner();
    // `mr r4,r31` / `bl 0x800971F0`, called by address as the listing does.
    if platform::call2(0x8009_71F0, this as u32, id) == 0 {
        let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
        platform::call2(ActUnk80095c20VtableView::at(vtable).unk_220() as usize, this as u32, id);
    }
}

// ---------------------------------------------------------------------------
// 0x80095C80
// ---------------------------------------------------------------------------

/// Handles an event record by testing it through `0x800971F0`.
///
/// # Original
/// - Ghidra: `FUN_80095c80` at `0x80095C80` (92 bytes)
/// - Symbol: `dEn_c::Normal_VsYoshiHitCheck(dCc_c*, dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80095c80_FUN_80095c80.c`
/// - observed: the same `param_3 + 4` load, `FUN_800971f0` guard and
///   `+0x220` virtual call as `0x80095C20`.
///
/// # Arguments
/// - `this`: `Wm` actor.
/// - `_mode`: not read by the body.
/// - `event`: record whose second word is the event id.
///
/// # Side effects
/// One predicate call and, when it fails, one virtual call through slot
/// `+0x220`.
///
/// # Safety
/// `this` must carry a readable vtable at `+0x60`; `event..event+8` readable.
///
/// # Confidence
/// high - duplicate of [`d_en_normal_vs_pl_hit_check`] at a different address.
pub unsafe fn d_en_normal_vs_yoshi_hit_check(this: usize, _mode: u32, event: usize) {
    let id = DCc::at(event).owner();
    if d_en_line_boundary_check(this, id as usize) == 0 {
        let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
        platform::call2(ActUnk80095c80VtableView::at(vtable).unk_220() as usize, this as u32, id);
    }
}

// ---------------------------------------------------------------------------
// 0x80096240
// ---------------------------------------------------------------------------

/// Reports whether a probed point sits below the zero plane.
///
/// # Original
/// - Ghidra: `FUN_80096240` at `0x80096240` (92 bytes)
/// - Symbol: `dEn_c::getPl_LRflag(const mVec3_c&)`
/// - Evidence: `work/ghidra/main-gb/export/80096240_FUN_80096240.c`
/// - observed: `local_18 = *param_2; local_14 = param_2[1];` then
///   `iVar1 = FUN_80064790(local_10,&local_18);` and
///   `return local_10[0] < *(float *)(unaff_r2 + -0x6eb8);`
///
/// # Arguments
/// - `_this`: incoming `r3`; unused by the body (the image overwrites `r3`
///   with the probe output buffer before the first use).
/// - `point`: two-word `(x, y)` input position read from `r4`
///   (`lfs r1,0x4(r4)` / `lfs r0,0x0(r4)`).
///
/// # Returns
/// `true` when the probe succeeded and its first output float is negative.
///
/// # Side effects
/// One call to the position probe `0x80064790`.
///
/// # Safety
/// `point..point+8` must be readable.
///
/// # Confidence
/// high - the copy order, the probe call and the comparison are literal.
pub unsafe fn d_en_get_pl_l_rflag(_this: u32, point: usize) -> bool {
    let mut probe = crate::platform::GuestLocal::new( [0u32;
 2]);
    probe[0] = DEnCPoint::at(point).unk_0().to_bits();
    probe[1] = DEnCPoint::at(point).unk_4().to_bits();
    let mut out = crate::platform::GuestLocal::new( [0f32;
 4]);
    if platform::call2(0x8006_4790, out.as_mut_ptr() as u32, probe.as_ptr() as u32) == 0 {
        return false;
    }
    out[0] < read_f32(W69_F_ZERO)
}

// ---------------------------------------------------------------------------
// 0x80096300
// ---------------------------------------------------------------------------

/// Compares a computed height against the scene's `+0x3C` limit.
///
/// # Original
/// - Ghidra: `FUN_80096300` at `0x80096300` (40 bytes)
/// - Symbol: `dEn_c::CeilCheck(float, dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80096300_FUN_80096300.c`
/// - observed: `return *(float *)(*(int *)(unaff_r13 + -0x5880) + 0x3c) <
///   (float)(param_1 + (double)*(float *)(param_2 + 0x20)) -
///   *(float *)(param_2 + 0x28);`
///
/// # Arguments
/// - `angle`: value added to the owner's `+0x20` field.
/// - `owner`: object holding `+0x20` and `+0x28`.
///
/// # Returns
/// `true` when the scene limit is below the adjusted value.
///
/// # Side effects
/// None - three loads and two arithmetic operations.
///
/// # Safety
/// `owner` must be readable through `+0x28` and [`G_BG_SCENE`] must hold a
/// readable pointer.
///
/// # Confidence
/// medium - the loads and the comparison are literal; the `(double)` cast is
/// Ghidra's rendering of paired-single `f32` arithmetic, so the arithmetic is
/// emitted in `f32`.
pub unsafe fn d_en_ceil_check(angle: f32, owner: usize) -> bool {
    let scene = read_u32(G_BG_SCENE) as usize;
    DBgParameter::at(scene).y() < (angle + f32::from_bits(FBase::at(owner).manager().connect_owner())) - f32::from_bits(FBase::at(owner).manager().execute_node().next())
}

// ---------------------------------------------------------------------------
// 0x80096330
// ---------------------------------------------------------------------------

/// Copies one kind byte from a matched object onto `+0x38D`.
///
/// # Original
/// - Ghidra: `FUN_80096330` at `0x80096330` (116 bytes)
/// - Symbol: `dEn_c::carry_check(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80096330_FUN_80096330.c`
/// - observed: `iVar1 = FUN_8012e400(param_2,param_1,1);` and, when non-zero,
///   `puVar2 = (**(code **)(*(int *)(param_2 + 0x60) + 0x6c))(param_2);`
///   followed by `*(undefined1 *)(param_1 + 0x38d) = *puVar2;`
///
/// # Arguments
/// - `this`: receiver; `+0x38D` is the destination byte.
/// - `other`: candidate object with the vtable at `+0x60`.
///
/// # Returns
/// `true` when `0x8012E400` matched.
///
/// # Side effects
/// Writes `+0x38D` only on a match.
///
/// # Safety
/// `other` must carry a readable vtable at `+0x60` with a valid `+0x6C` slot
/// that returns a readable string pointer.
///
/// # Confidence
/// high - the call, the vtable slot and the byte copy are literal.
pub unsafe fn d_en_carry_check(this: usize, other: usize) -> bool {
    let found = platform::call3(0x8012_E400, other as u32, this as u32, 1);
    if found != 0 {
        let vtable = read_u32(other + DActor::OFFSET_VPTR) as usize;
        let name = platform::call1(ActUnk80096330VtableView::at(vtable).unk_6c() as usize, other as u32) as usize;
        DActor::at(this as usize).set_owner_player((read_u8(name)) as i8);
    }
    found != 0
}

// ---------------------------------------------------------------------------
// 0x800967A0
// ---------------------------------------------------------------------------

/// Performs one state-transition call and latches the event flag.
///
/// # Original
/// - Ghidra: `FUN_800967a0` at `0x800967A0` (76 bytes)
/// - Symbol: `dEn_c::PlayerFumiJump(dActor_c*, float)`
/// - Evidence: `work/ghidra/main-gb/export/800967a0_FUN_800967a0.c`
/// - observed: `stwu r1,-0x10` / `mflr r0` / `mr r3,r4` / `li r5,0` /
///   `li r6,2` / `lwz r12,r3+0x60` / `lfs f2,r4+0x10C` / `li r4,1` /
///   `lwz r12,r12+0x3FC` / `bcctr 20,0l`. The incoming `r3` is overwritten by
///   `mr r3,r4`, so the virtual receiver is `r4` and the incoming `f1` is
///   forwarded unchanged as the first float.
/// - observed: the virtual call is `(receiver, 1, 0, 2, f1, receiver[+0x10C])`;
///   afterwards `lwz r3,r13-0x5770` / `li r0,1` / `stw r0,r3+0x138` latches the
///   event flag.
///
/// # Arguments
/// - `other`: the actor whose `+0x60` vtable supplies slot `+0x3FC`; its
///   `+0x10C` float becomes the second `f32` argument (the `r4` receiver).
/// - `value`: the incoming `f1`, forwarded unchanged as the first `f32`.
///
/// # Side effects
/// One virtual call `(other, 1, 0, 2, value, other[+0x10C])`, then writes `1`
/// to `[r13-0x5770]+0x138` ([`W69_G_EVENT_STATE`]).
///
/// # Safety
/// `other + 0x60` must hold a live vtable with a callable `+0x3FC` entry
/// accepting `(receiver, 1, 0, 2, f32, f32)`, and `r13-0x5770` must hold a
/// writable object.
///
/// # Confidence
/// high - every register move, both offsets and the flag store are literal.
/// `_this` is the incoming `r3`, overwritten at once (`mr r3,r4`); it is a
/// parameter so the adapter takes `other` from `r4`.
pub unsafe fn d_en_player_fumi_jump(_this: usize, other: usize, value: f32) {
    let vtable = read_u32(other + DActor::OFFSET_VPTR) as usize;
    let slot = ActUnk800967a0VtableView::at(vtable).unk_3fc() as usize;
    let call = crate::platform::guest_fn!(slot, fn(u32, u32, u32, u32, f32, f32) -> u32);
    call(other as u32, 1, 0, 2, value, DBaseActor::at(other).forward_speed());
    let state = read_u32(W69_G_EVENT_STATE) as usize;
    PlUnk80429f10::at(state).set_unk_138(1);
}

// ---------------------------------------------------------------------------
// 0x80096700
// ---------------------------------------------------------------------------

/// Tail-branches into the notice/effect spawner at `0x800967F0`.
///
/// # Original
/// - Ghidra: `thunk_FUN_800967f0` at `0x80096700` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80096700_thunk_FUN_800967f0.c`
/// - observed: `functions.tsv` gives 4 bytes, and the word at `0x80096700` in
///   `work/dol/main.elf` is `0x480000F0`, i.e. `b 0x800967F0` (opcode 18,
///   `LI = +0xF0`). The export prints the target body, which is the 236-byte
///   notice/effect spawner already translated as [`d_en_set_fumi_combo_score`].
///
/// # Arguments
/// - `this`: `Wm` actor owning the position and the `+0x510` selector,
///   forwarded unchanged in `r3`.
/// - `other`: object whose match index and kind byte are used, forwarded
///   unchanged in `r4`.
///
/// # Returns
/// Nothing; the tail branch returns the target's empty result to the caller.
///
/// # Side effects
/// None of its own; the target builds the position record and calls one of the
/// two spawners.
///
/// # Safety
/// Same contract as [`d_en_set_fumi_combo_score`]: `this` must be readable through `+0x510`
/// and `other` must carry a readable vtable at `+0x60`.
///
/// # Confidence
/// high - the 4-byte `b 0x800967F0` is verified in the ELF and the export is
/// the target body verbatim.
///
/// Symbol: `dEn_c::FumiScoreSet(dActor_c*)`
pub unsafe fn d_en_fumi_score_set(this: usize, other: usize) {
    platform::call2(0x8009_67F0, this as u32, other as u32);
}

// ---------------------------------------------------------------------------
// 0x800967F0
// ---------------------------------------------------------------------------

/// Spawns the notice/effect tied to a matched object.
///
/// # Original
/// - Ghidra: `FUN_800967f0` at `0x800967F0` (236 bytes)
/// - Symbol: `dEn_c::setFumiComboScore(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/800967f0_FUN_800967f0.c`
/// - observed: `iVar1 = FUN_8009f5f0(param_2);` guarded by `-1 < iVar1`, then
///   `FUN_8006ced0(auStack_28,param_1)`, the `+0xb0` y override with the
///   `r2-0x63f4` offset, the `+0x510` switch on `1`/`2`, and the two spawners
///   `FUN_800e1f80(...,1)` / `FUN_800e2220(...)`.
///
/// # Arguments
/// - `this`: `Wm` actor that owns the position and the `+0x510` selector.
/// - `other`: object whose match index and kind byte are used.
///
/// # Side effects
/// Builds a position record, reads the `r13-0x5630` owner and calls one of the
/// two spawners.
///
/// # Safety
/// `this` must be readable through `+0x510`; `other` must carry a readable
/// vtable at `+0x60` and a readable `+0x1080` byte.
///
/// # Confidence
/// medium - the index guard, the position build, the selector and both calls are
/// literal, but the export drops the arguments of `FUN_8006ced0`/the vcall and
/// the `r2-0x63f4` float offset's value was not read.
pub unsafe fn d_en_set_fumi_combo_score(this: usize, other: usize) {
    let index = platform::call1(0x8009_F5F0, other as u32) as i32;
    if index < 0 {
        return;
    }
    let mut point = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    platform::call2(0x8006_CED0, point.as_mut_ptr() as u32, this as u32);
    let y = DBaseActor::at(this as usize).pos().y() + read_f32(W69_F_SAMPLE_Y);
    point[1] = y.to_bits();
    let mode = DEn::at(this).unk_510();
    if !matches!(mode, 1 | 2) {
        return;
    }
    let owner = read_u32(W69_G_NOTICE_OWNER);
    let vtable = read_u32(other + DActor::OFFSET_VPTR) as usize;
    let kind = platform::call1(ActUnk800967f0VtableView::at(vtable).unk_6c() as usize, other as u32) as usize;
    // Both paths use lbz followed by extsb.
    let kind = DEnCKind::at(kind as usize).unk_0() as i8 as i32 as u32;
    match mode {
        1 => {
            platform::call5(
                0x800E_1F80,
                owner,
                point.as_mut_ptr() as u32,
                index as u32,
                kind,
                1,
            );
        }
        2 => {
            platform::call4(
                0x800E_2220,
                owner,
                point.as_mut_ptr() as u32,
                index as u32,
                kind,
            );
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x80096CA0
// ---------------------------------------------------------------------------

/// Queues event `0x15F` with a position built from the argument.
///
/// # Original
/// - Ghidra: `FUN_80096ca0` at `0x80096CA0` (84 bytes)
/// - Symbol: `dEn_c::fumistepSE(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80096ca0_FUN_80096ca0.c`
/// - observed: `FUN_8006ced0(auStack_20,param_1);`,
///   `uVar1 = *(undefined4 *)(unaff_r13 + -0x5924);`,
///   `FUN_8006a4b0(auStack_28,auStack_20);` and
///   `FUN_80197f00(uVar1,0x15f,auStack_28,0);`
///
/// # Arguments
/// - `source`: object the position is sampled from.
///
/// # Side effects
/// Two record builds and one event submission.
///
/// # Safety
/// `source` must be readable through the fields `0x8006CED0` samples and
/// `r13-0x5924` must hold a live event manager.
///
/// # Confidence
/// high - the event id, the manager load and the four call arguments are literal.
pub unsafe fn d_en_fumistep_se(source: u32) {
    let mut position = crate::platform::GuestLocal::new( [0u32;
 7]);
 // 0x1C-byte record filled by 0x8006CED0
    let mut packet = crate::platform::GuestLocal::new( [0u32;
 7]);
 // observed: only an 8-byte slot is reserved
    platform::call2(0x8006_CED0, position.as_mut_ptr() as u32, source);
    let manager = read_u32(W69_G_EVENT_MANAGER);
    platform::call2(
        0x8006_A4B0,
        packet.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32,
    );
    platform::call4(0x8019_7F00, manager, 0x15F, packet.as_mut_ptr() as u32, 0);
}

// ---------------------------------------------------------------------------
// 0x80096D00
// ---------------------------------------------------------------------------

/// Queues event `0x161` with a position built from the argument.
///
/// # Original
/// - Ghidra: `FUN_80096d00` at `0x80096D00` (84 bytes)
/// - Symbol: `dEn_c::yoshifumistepSE(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80096d00_FUN_80096d00.c`
/// - observed: byte-identical to `0x80096CA0` except for the event id `0x161`.
///
/// # Arguments
/// - `source`: object the position is sampled from.
///
/// # Side effects
/// Two record builds and one event submission.
///
/// # Safety
/// `source` must be readable through the fields `0x8006CED0` samples and
/// `r13-0x5924` must hold a live event manager.
///
/// # Confidence
/// high - the only difference from [`d_en_fumistep_se`] is the literal `0x161`.
pub unsafe fn d_en_yoshifumistep_se(source: u32) {
    let mut position = crate::platform::GuestLocal::new( [0u32;
 7]);
    let mut packet = crate::platform::GuestLocal::new( [0u32;
 7]);
    platform::call2(0x8006_CED0, position.as_mut_ptr() as u32, source);
    let manager = read_u32(W69_G_EVENT_MANAGER);
    platform::call2(
        0x8006_A4B0,
        packet.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32,
    );
    platform::call4(0x8019_7F00, manager, 0x161, packet.as_mut_ptr() as u32, 0);
}

// ---------------------------------------------------------------------------
// 0x80096E60
// ---------------------------------------------------------------------------

/// Runs the ground/side probe block and folds the results into one flag byte.
///
/// # Original
/// - Ghidra: `FUN_80096e60` at `0x80096E60` (248 bytes)
/// - Symbol: `dEn_c::EnBgCheck()`
/// - Evidence: `work/ghidra/main-gb/export/80096e60_FUN_80096e60.c`
/// - observed: `uVar1 = FUN_80096f60();`, the `+0xEC` zero store when it is
///   non-zero, `FUN_8006ef40(param_1 + 0x1ec,uVar1)` for bit `2`,
///   `FUN_80097050(param_1)` for bit `4`, and the `+0x274`/`+0x23C` guarded
///   `FUN_800d9a30(..., (uVar2 | uVar3 | uVar1) & 0x1f6000, 0.0f < +0xEC, 0)`
///   that clears bit `0x8000`.
///
/// # Arguments
/// - `this`: `Wm` actor.
///
/// # Returns
/// Bit `0` when the ground block reported contact, bit `1` from
/// `0x8006EF40`, bit `2` from [`d_en_en_bg_check_wall`].
///
/// # Side effects
/// Writes `+0xEC` and may clear the `0x8000` bit of `+0x274`.
///
/// # Safety
/// `this` must be a live actor of at least `0x278` bytes.
///
/// # Confidence
/// medium - every offset, mask and call is literal; the roles of the `0x8006EF40`
/// and `0x800D9A30` results are inferred from the bit folding.
pub unsafe fn d_en_en_bg_check(this: usize) -> u8 {
    let ground = d_en_en_bg_check_foot(this);
    let mut flags = u8::from(ground != 0);
    if flags != 0 {
        DBaseActor::at(this as usize).speed().set_y(f32::from_bits(read_u32(W69_F_ZERO)));
    }
    let near = platform::call2(0x8006_EF40, (this + 0x1EC) as u32, ground);
    if near != 0 {
        flags |= 2;
    }
    let side = d_en_en_bg_check_wall(this);
    if side != 0 {
        flags |= 4;
    }
    let status = DActor::at(this).bc().unk_88();
    if status & 0x8000 != 0 && status & 3 != 0 && DActor::at(this).bc().unk_50() != 0 {
        let hit = platform::call4(
            0x800D_9A30,
            DActor::at(this).bc().unk_50(),
            (near | side | ground) & 0x001F_6000,
            u32::from(read_f32(W69_F_ZERO) < DBaseActor::at(this as usize).speed().y()),
            0,
        );
        if hit == 0 {
            DActor::at(this).bc().set_unk_88(DActor::at(this).bc().unk_88() & 0xFFFF_7FFF);
        }
    }
    flags
}

// ---------------------------------------------------------------------------
// 0x80096F60
// ---------------------------------------------------------------------------

/// Refreshes the ground-contact block of the `Wm` actor.
///
/// # Original
/// - Ghidra: `FUN_80096f60` at `0x80096F60` (236 bytes)
/// - Symbol: `dEn_c::EnBgCheckFoot()`
/// - Evidence: `work/ghidra/main-gb/export/80096f60_FUN_80096f60.c`
/// - observed: the `+0x1F4` null test that clears `+0x44C..+0x454`, the
///   `FUN_80072bc0(+0x1EC)` return value, the two `+0x45C`/`+0x45E` clears, the
///   `FUN_80070cb0` branch that clears `+0x440..+0x448`, and the
///   `FUN_80070720` branch that copies `+0x20C..+0x214` into `+0x440..+0x448`
///   and sets `+0x45C` for state `3` / `+0x45E` for state `1`.
///
/// # Arguments
/// - `this`: `Wm` actor.
///
/// # Returns
/// The `0x80072BC0` status when `+0x1F4` is set, `0` otherwise.
///
/// # Side effects
/// Writes the three contact accumulators and the two contact flags.
///
/// # Safety
/// `this` must be a live actor of at least `0x460` bytes.
///
/// # Confidence
/// high - every branch, offset and store is literal.
pub unsafe fn d_en_en_bg_check_foot(this: usize) -> u32 {
    if DActor::at(this).bc().unk_8() == 0 {
        let zero = read_u32(W69_F_ZERO);
        DEn::at(this as usize).unk_44c().set_x(f32::from_bits(zero));
        DEn::at(this as usize).unk_44c().set_y(f32::from_bits(zero));
        DEn::at(this as usize).unk_44c().set_z(f32::from_bits(zero));
        return 0;
    }
    let status = platform::call1(0x8007_2BC0, (this + 0x1EC) as u32);
    DEn::at(this as usize).set_unk_45c(false);
    DEn::at(this as usize).set_unk_45e(false);
    if platform::call1(0x8007_0CB0, (this + 0x1EC) as u32) == 0 {
        let zero = read_u32(W69_F_ZERO);
        DEn::at(this as usize).move_offset().set_x(f32::from_bits(zero));
        DEn::at(this as usize).move_offset().set_y(f32::from_bits(zero));
        DEn::at(this as usize).move_offset().set_z(f32::from_bits(zero));
    } else {
        let state = platform::call1(0x8007_0720, (this + 0x1EC) as u32);
        if state == 3 {
            DEn::at(this as usize).set_unk_45c(true);
        }
        if state == 1 {
            DEn::at(this as usize).set_unk_45e(true);
        }
        DEn::at(this as usize).move_offset().set_x(DActor::at(this).bc().unk_20());
        DEn::at(this as usize).move_offset().set_y(DActor::at(this).bc().unk_24());
        DEn::at(this as usize).move_offset().set_z(DActor::at(this).bc().unk_28());
        let zero = read_u32(W69_F_ZERO);
        DEn::at(this as usize).unk_44c().set_x(f32::from_bits(zero));
        DEn::at(this as usize).unk_44c().set_y(f32::from_bits(zero));
        DEn::at(this as usize).unk_44c().set_z(f32::from_bits(zero));
    }
    status
}

// ---------------------------------------------------------------------------
// 0x80097050
// ---------------------------------------------------------------------------

/// Probes both side directions and merges the contact bits into `+0x274`.
///
/// # Original
/// - Ghidra: `FUN_80097050` at `0x80097050` (276 bytes)
/// - Symbol: `dEn_c::EnBgCheckWall()`
/// - Evidence: `work/ghidra/main-gb/export/80097050_FUN_80097050.c`
/// - observed: the `+0x1FC` null test, the `+0xAC - +0x238 < 0.0f` side pick,
///   the two `CONCAT44(0x43300000, ...) - *(double *)(r2 - 0x6e90)` conversions of
///   `*(char *)(r2 - 0x6ee0 + side)`, the two `FUN_80072cb0(+0x1EC, ...)` probes,
///   the `+0x34A & 3` third probe, and the `+0x274` OR-merge.
///
/// # Arguments
/// - `this`: `Wm` actor.
///
/// # Returns
/// The first probe's status word.
///
/// # Side effects
/// ORs the three probe results into `+0x274`.
///
/// # Safety
/// `this` must be a live actor of at least `0x278` bytes.
///
/// # Confidence
/// medium - all offsets and the three calls are literal; the float passed to
/// `0x80072CB0` is the signed side byte, which is inferred from the
/// `CONCAT44`/`0x43300000` integer→float idiom and from the `0x8042C1A0`
/// direction table used elsewhere.
pub unsafe fn d_en_en_bg_check_wall(this: usize) -> u32 {
    if DActor::at(this).bc().unk_10() == 0 {
        return 0;
    }
    let mut probe = crate::platform::GuestLocal::new( [0.0f32]);
    let mut side = (DBaseActor::at(this as usize).pos().x() - DActor::at(this).bc().unk_4c() < read_f32(W69_F_ZERO))
        as usize;
    probe[0] = (read_u8(W69_SIDE_TABLE + side) as i8) as f32;
    let first = platform::call2(
        0x8007_2CB0,
        (this + 0x1EC) as u32,
        probe.as_mut_ptr() as u32,
    );
    side ^= 1;
    probe[0] = (read_u8(W69_SIDE_TABLE + side) as i8) as f32;
    let mut second = platform::call2(
        0x8007_2CB0,
        (this + 0x1EC) as u32,
        probe.as_mut_ptr() as u32,
    );
    if DActor::at(this as usize).unk_34a() & 3 != 0 {
        // observed: the third call re-uses the same `local_28` argument, so it
        // repeats the second side's probe.
        second |= platform::call2(
            0x8007_2CB0,
            (this + 0x1EC) as u32,
            probe.as_mut_ptr() as u32,
        );
    }
    DActor::at(this).bc().set_unk_88(DActor::at(this).bc().unk_88() | first | second);
    first
}

// ---------------------------------------------------------------------------
// 0x800971F0
// ---------------------------------------------------------------------------

/// Decides whether an event should be handled from the height and status flags.
///
/// # Original
/// - Ghidra: `FUN_800971f0` at `0x800971F0` (92 bytes)
/// - Symbol: `dEn_c::LineBoundaryCheck(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/800971f0_FUN_800971f0.c`
/// - observed: `(*(float *)(param_2 + 0xb4) <= 0.0f) ||
///   (*(char *)(param_1 + 0x391) != '\x01')`, then the two `return 0` re-tests,
///   then the `+0x10D8` mask test for `0x80000`/`0x100000`.
///
/// # Arguments
/// - `this`: `Wm` actor; its `+0x391` mode byte gates the height test.
/// - `other`: event source; `+0xB4` is a float and `+0x10D8` a flag word.
///
/// # Returns
/// `1` when the event is accepted, `0` otherwise.
///
/// # Side effects
/// None - four loads and three comparisons.
///
/// # Safety
/// `other` must be readable through `+0x10D8`; `this` through `+0x391`.
///
/// # Confidence
/// high - the guard order and both masks are literal; only the field roles are
/// inferred from the surrounding update.
pub unsafe fn d_en_line_boundary_check(this: usize, other: usize) -> u32 {
    let zero = read_f32(W69_F_ZERO);
    let height = DBaseActor::at(other).pos().z();
    let mode = ActUnk800971f0ThisArr::at(this).unk_391();
    if height <= zero || mode != 1 {
        if zero <= height {
            return 0;
        }
        if mode != 0 {
            return 0;
        }
    }
    let flags = DaPlBase::at(other).flags_10d8();
    if flags & 0x0008_0000 == 0 && flags & 0x0010_0000 == 0 {
        return 0;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80097DF0
// ---------------------------------------------------------------------------

/// Refreshes the position cache and clears `+0x478`.
///
/// # Original
/// - Ghidra: `FUN_80097df0` at `0x80097DF0` (52 bytes)
/// - Symbol: `dEn_c::calcEatInScale(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80097df0_FUN_80097df0.c`
/// - observed: `FUN_80065a40();` then `*(undefined4 *)(param_1 + 0x478) = 0;`
///
/// # Arguments
/// - `this`: `Wm` actor.
///
/// # Side effects
/// Runs `0x80065A40` (which copies `+0x370..+0x378` into `+0xDC..+0xE4`) and
/// clears `+0x478`.
///
/// # Safety
/// `this` must be a live actor of at least `0x47C` bytes.
///
/// # Confidence
/// high - the tail store is literal; the callee's argument is restored because
/// its own export declares `(int param_1)`.
pub unsafe fn d_en_calc_eat_in_scale(this: usize) {
    platform::call1(0x8006_5A40, this as u32);
    DEn::at(this as usize).set_boyo_unk_14(0);
}

// ---------------------------------------------------------------------------
// 0x80097E30
// ---------------------------------------------------------------------------

/// Publishes the actor's slot byte to the player-stat record.
///
/// # Original
/// - Ghidra: `FUN_80097e30` at `0x80097E30` (24 bytes)
/// - Symbol: `dEn_c::setNicePoint_Death()`
/// - Evidence: `work/ghidra/main-gb/export/80097e30_FUN_80097e30.c`
/// - observed: `if (3 < *(byte *)(param_1 + 0x431)) { return; }` then
///   `FUN_800cea20(*(undefined4 *)(unaff_r13 + -0x56d0),
///   (int)(char)*(byte *)(param_1 + 0x431));`
///
/// # Arguments
/// - `this`: `Wm` actor; `+0x431` is a slot index in `0..=3`.
///
/// # Side effects
/// One call to `0x800CEA20` with the record behind
/// [`W48_G_PLAYER_STATS`] and the sign-extended slot byte.
///
/// # Safety
/// `this` must be readable at `+0x431` and `r13-0x56D0` must hold a live record.
///
/// # Confidence
/// high - the bound check, the sign extension and the manager load are literal.
pub unsafe fn d_en_set_nice_point_death(this: usize) {
    let slot = DEn::at(this as usize).death_killer_slot();
    if slot > 3 {
        return;
    }
    let record = read_u32(W48_G_PLAYER_STATS);
    platform::call2(0x800C_EA20, record, (slot as i8 as i32) as u32);
}

// ---------------------------------------------------------------------------
// 0x80097E50
// ---------------------------------------------------------------------------

/// Submits effect `0x266` at the event source's position.
///
/// # Original
/// - Ghidra: `FUN_80097e50` at `0x80097E50` (76 bytes)
/// - Symbol: `dEn_c::fireballInvalid(dCc_c*, dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80097e50_FUN_80097e50.c`
/// - observed: `uVar1 = *(undefined4 *)(unaff_r13 + -0x5920);`,
///   `FUN_8006a4b0(auStack_18,*(int *)(param_3 + 4) + 0xac);` and
///   `FUN_80198c30(uVar1,0x266,auStack_18,0);`
///
/// # Arguments
/// - `_a`, `_b`: not read by the body.
/// - `event`: record whose second word points at the object to sample.
///
/// # Side effects
/// One record build through `0x8006A4B0` and one effect submission through
/// `0x80198C30` with the manager behind [`W23_G_EFFECT_MANAGER`].
///
/// # Safety
/// `event..event+8` must be readable and its second word must point at an
/// object readable through `+0xAC`.
///
/// # Confidence
/// high - the manager load, the effect id `0x266` and the four call arguments
/// are literal; the 0x14-byte stack record size is taken from the frame slot.
pub unsafe fn d_en_fireball_invalid(_a: u32, _b: u32, event: usize) {
    let mut point = crate::platform::GuestLocal::new( [0u32;
 5]);
    let source = (DCc::at(event).owner() as usize) + 0xAC;
    // 0x80097E68: the manager is loaded before the call.
    let manager = read_u32(W23_G_EFFECT_MANAGER);
    platform::call2(0x8006_A4B0, point.as_mut_ptr() as u32, source as u32);
    platform::call4(0x8019_8C30, manager, 0x266, point.as_mut_ptr() as u32, 0);
}

// ---------------------------------------------------------------------------
// 0x80097F40
// ---------------------------------------------------------------------------

/// Copies the owner's `+0xDC..+0xE4` triple into the actor's `+0x464..+0x46C`.
///
/// # Original
/// - Ghidra: `FUN_80097f40` at `0x80097F40` (32 bytes)
/// - Symbol: `dEn_c::boyonInit()`
/// - Evidence: `work/ghidra/main-gb/export/80097f40_FUN_80097f40.c`
/// - observed: `iVar1 = *(int *)(param_1 + 0x47c);` followed by the three
///   copies `param_1 + 0x464/0x468/0x46C = iVar1 + 0xdc/0xe0/0xe4`.
///
/// # Arguments
/// - `this`: `Wm` actor.
///
/// # Side effects
/// Three word copies out of the `+0x47C` owner.
///
/// # Safety
/// `this` must be readable at `+0x47C` and the owner readable at `+0xE4`.
///
/// # Confidence
/// high - the offset pair list is literal.
pub unsafe fn d_en_boyon_init(this: usize) {
    let owner = DEn::at(this as usize).ice_mng_owner() as usize;
    DEn::at(this as usize).boyo_scale().set_x(DBaseActor::at(owner).scale().x());
    DEn::at(this as usize).boyo_scale().set_y(DBaseActor::at(owner).scale().y());
    DEn::at(this as usize).boyo_scale().set_z(DBaseActor::at(owner).scale().z());
}

// ---------------------------------------------------------------------------
// 0x80097700
// ---------------------------------------------------------------------------

/// Runs one ground query and tells the caller whether the actor is grounded.
///
/// # Original
/// - Ghidra: `FUN_80097700` at `0x80097700` (104 bytes)
/// - Symbol: `dEn_c::EnWaterFlagCheck(const mVec3_c&)`
/// - Evidence: `work/ghidra/main-gb/export/80097700_FUN_80097700.c`
/// - observed: `FUN_80075270((double)*param_2,(double)param_2[1],
///   *(undefined1 *)(param_1 + 0x38f),0)`; then
///   `bVar1 = iVar2 - 1U < 2;` and, when true, the virtual call at
///   `*(param_1 + 0x60) + 0x21c`; the function returns `bVar1`.
///
/// # Arguments
/// - `this`: actor; `+0x38F` is the probe's flag byte and `+0x60` its vtable.
/// - `point`: two `f32` values (x, y) handed to the ground probe.
///
/// # Returns
/// `true` when the probe reported status `1` or `2`.
///
/// # Side effects
/// One ground probe on `0x80075270` (`&point` is not written); a status in
/// `1..=2` triggers the `+0x21C` virtual callback with `this`.
///
/// # Safety
/// `point` must be readable for eight bytes; `this + 0x60` must hold a live
/// vtable whose `+0x21C` slot takes the object in `r3`.
///
/// # Confidence
/// high - the probe arguments, the `1..=2` window and the callback slot are
/// literal; the export's `double` casts are the usual `f32` load artefact,
/// which [`call_f32x2_u32x2`] reproduces.
pub unsafe fn d_en_en_water_flag_check(this: usize, point: usize) -> bool {
    let status = call_f32x2_u32x2(
        0x8007_5270,
        DEnCPoint::at(point).unk_0(),
        DEnCPoint::at(point).unk_4(),
        DActor::at(this as usize).layer() as u32,
        0,
    );
    let grounded = status.wrapping_sub(1) < 2;
    if grounded {
        let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
        platform::call1(ActUnk80097700VtableView::at(vtable).unk_21c() as usize, this as u32);
    }
    grounded
}

// ---------------------------------------------------------------------------
// 0x800979B0
// ---------------------------------------------------------------------------

/// Finds which of the four players owns an actor.
///
/// # Original
/// - Ghidra: `FUN_800979b0` at `0x800979B0` (108 bytes)
/// - Symbol: `dEn_c::PlayerCarryCheck(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/800979b0_FUN_800979b0.c`
/// - observed: `iVar2 = 0;` then a `while` over `FUN_8005f900(iVar2)` /
///   `FUN_80162d00(*(undefined4 *)(iVar1 + 0x2a78)) != param_1`, the
///   `if (3 < iVar2) return 0;` bound and the final `return 1;`.
///
/// # Arguments
/// - `owner`: actor pointer to look for in each player's `+0x2A78` field.
///
/// # Returns
/// `1` when some player slot reports `owner`, `0` after slot `3` fails.
///
/// # Side effects
/// Up to four calls to `0x8005F900` and one to `0x80162D00` per non-null
/// player.
///
/// # Safety
/// `0x8005F900` must return a player object or null; the returned object's
/// `+0x2A78` must be a readable word.
///
/// # Confidence
/// high - the loop bound, both calls and the comparison are literal; the
/// export prints `FUN_8005f900` as `void`, but the same call site stores its
/// `r3`, so the body uses the returned word.
pub unsafe fn d_en_player_carry_check(owner: usize) -> u32 {
    for index in 0..4u32 {
        let player = platform::call1(0x8005_F900, index);
        if player != 0
            && platform::call1(0x8016_2D00, DAcPy::at(player as usize).unk_2a78()) == owner as u32
        {
            return 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x80097C40
// ---------------------------------------------------------------------------

/// Re-seeds the cached position from the object's transform.
///
/// # Original
/// - Ghidra: `FUN_80097c40` at `0x80097C40` (108 bytes)
/// - Symbol: `dEn_c::setEatTongue(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80097c40_FUN_80097c40.c`
/// - observed: the virtual call at `*(param_1 + 0x60) + 0x98`, the three copies
///   `+0xDC/+0xE0/+0xE4` → `+0x370/+0x374/+0x378`, then the virtual call at
///   `+0xD4` with `(param_1,&DAT_80358084)`.
///
/// # Arguments
/// - `this`: actor; `+0x60` is its vtable.
///
/// # Side effects
/// Runs the `+0x98` callback, copies the three cached coordinates and runs the
/// `+0xD4` callback with the `0x80358084` descriptor.
///
/// # Safety
/// `this + 0x60` must hold a live vtable with both slots; `+0xDC..+0xE4` must
/// be readable.
///
/// # Confidence
/// high - both slots, the argument of the second call and the three copies are
/// literal; the export prints the first call with no arguments, so the body
/// restores the `r3 = this` receiver the register still holds.
pub unsafe fn d_en_set_eat_tongue(this: usize) {
    let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
    platform::call1(ActUnk80097c40VtableView::at(vtable).unk_98() as usize, this as u32);
    DActor::at(this as usize).unk_370().set_x(f32::from_bits(DBaseActor::at(this as usize).scale().x().to_bits()));
    DActor::at(this as usize).unk_370().set_y(f32::from_bits(DBaseActor::at(this as usize).scale().y().to_bits()));
    DActor::at(this as usize).unk_370().set_z(f32::from_bits(DBaseActor::at(this as usize).scale().z().to_bits()));
    platform::call2(ActUnk80097c40VtableView::at(vtable).unk_d4() as usize, this as u32, W84_DESC_80358084 as u32);
}

// ---------------------------------------------------------------------------
// 0x80097EA0
// ---------------------------------------------------------------------------

/// Submits the `0x269` effect at an event source and forwards the point.
///
/// # Original
/// - Ghidra: `FUN_80097ea0` at `0x80097EA0` (116 bytes)
/// - Symbol: `dEn_c::iceballInvalid(dCc_c*, dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80097ea0_FUN_80097ea0.c`
/// - observed: `iVar1 = *(int *)(param_3 + 4);` (the actor), the manager load
///   from `r13 - 0x5920`, `FUN_8006a4b0(auStack_28,iVar1 + 0xac);`,
///   `FUN_80198c30(uVar2,0x269,auStack_28,0);`, then the three-word point
///   `(+0xAC, +0xB0, r2-0x6EA8)` handed to `FUN_800943b0`.
///
/// # Arguments
/// - `_first`, `_second`: unused words the original never reads.
/// - `event`: event record; its `+0x04` word is the actor pointer.
///
/// # Side effects
/// One two-word copy through `0x8006A4B0`, one effect submission on
/// `0x80198C30` with id `0x269`, and one `0x800943B0` call with the point.
///
/// # Safety
/// `event + 4` must hold a live actor readable through `+0xB0`.
///
/// # Confidence
/// high - every load, store and call is literal; the two unused parameters are
/// kept to preserve the original register layout.
pub unsafe fn d_en_iceball_invalid(_first: u32, _second: u32, event: usize) {
    let actor = DCc::at(event).owner() as usize;
    let manager = read_u32(W84_G_EFFECT_OWNER);
    let mut position = crate::platform::GuestLocal::new( [0u32;
 2]);
    platform::call2(
        0x8006_A4B0,
        position.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    platform::call4(0x8019_8C30, manager, 0x269, position.as_mut_ptr() as u32, 0);
    let mut point = crate::platform::GuestLocal::new( [0u32;
 3]);
    point[0] = DBaseActor::at(actor).pos().x().to_bits();
    point[1] = DBaseActor::at(actor).pos().y().to_bits();
    point[2] = read_u32(W69_W_POINT_Z);
    platform::call1(0x8009_43B0, point.as_mut_ptr() as u32);
}

// ---------------------------------------------------------------------------
// 0x80097F70
// ---------------------------------------------------------------------------

/// Publishes the actor's variant record after submitting effect `0x17B`.
///
/// # Original
/// - Ghidra: `FUN_80097f70` at `0x80097F70` (320 bytes)
/// - Symbol: `dEn_c::block_hit_init()`
/// - Evidence: `work/ghidra/main-gb/export/80097f70_FUN_80097f70.c`
/// - observed: the variant byte `+0x458`, the `+0x6C` virtual call whose result
///   is dereferenced for `+0x431`, the three-word point `(+0xAC, +0xB0,
///   r2-0x6EA8)` passed to `FUN_800954d0`, the `r13-0x5924` manager with
///   `FUN_80197f00(...,0x17b,...)`, the `r2-0x6ED0 + variant*4` word stored at
///   `+0x414`, the six `.rodata` words `0x802F04A4..0x802F04B8` stored at
///   `+0x418..+0x42C`, and the `+0x432`/`+0x430`/`+0x431` byte stores.
///
/// # Arguments
/// - `this`: actor; `+0x60` is its vtable and `+0x458` its variant.
///
/// # Side effects
/// Writes the seven-word record at `+0x414..+0x42C` and three bytes, submits
/// `0x17B` and runs `0x800954D0`.
///
/// # Safety
/// `this` must be readable at `+0x458` and `+0x60`; the `+0x6C` callback must
/// return a readable string pointer.
///
/// # Confidence
/// medium - every offset and call is literal, but `+0x431` is the first byte of
/// the string the `+0x6C` callback returns, a role inferred from the store
/// alone, and the record's meaning is `// unknown:`.
pub unsafe fn d_en_block_hit_init(this: usize) {
    let variant = DEn::at(this as usize).unk_458();
    let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
    let name = platform::call1(ActUnk80097f70VtableView::at(vtable).unk_6c() as usize, this as u32) as usize;
    let slot = read_u8(name);
    let mut point = crate::platform::GuestLocal::new( [0u32;
 3]);
    point[0] = DBaseActor::at(this as usize).pos().x().to_bits();
    point[1] = DBaseActor::at(this as usize).pos().y().to_bits();
    point[2] = read_u32(W69_W_POINT_Z);
    platform::call2(0x8009_54D0, this as u32, point.as_mut_ptr() as u32);
    let event_manager = read_u32(W69_G_EVENT_MANAGER);
    let mut position = crate::platform::GuestLocal::new( [0u32;
 2]);
    platform::call2(
        0x8006_A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    platform::call4(0x8019_7F00, event_manager, 0x17B, position.as_mut_ptr() as u32, 0);
    DEn::at(this as usize).set_death_pending(1);
    DEn::at(this as usize).set_death_speed_x(f32::from_bits(read_u32(W84_VARIANT_TABLE + variant as usize * 4)));
    DEn::at(this as usize).set_death_speed_y(f32::from_bits(read_u32(W84_RECORD_TAIL)));
    DEn::at(this as usize).set_death_fall_limit(f32::from_bits(RecW84RecordTail::at(W84_RECORD_TAIL).unk_4()));
    DEn::at(this as usize).set_death_accel(f32::from_bits(RecW84RecordTail::at(W84_RECORD_TAIL).unk_8()));
    DEn::at(this as usize).set_death_state(RecW84RecordTail::at(W84_RECORD_TAIL).unk_c());
    DEn::at(this as usize).set_death_unk_428(RecW84RecordTail::at(W84_RECORD_TAIL).unk_10());
    DEn::at(this as usize).set_death_unk_42c(RecW84RecordTail::at(W84_RECORD_TAIL).unk_14());
    DEn::at(this as usize).set_death_variant(variant);
    DEn::at(this as usize).set_death_killer_slot(slot);
}

// ---------------------------------------------------------------------------
// 0x800964A0
// ---------------------------------------------------------------------------

/// Stomp test: asks the query at `+0x514` how the player meets this enemy and
/// calls the matching virtual slot of `+0x60` for the result.
///
/// The three-word query block `{0x80311E6C, request, target}` is handed to
/// `0x800A29C0` together with the object's `+0x514` sub-object. The answer
/// (`1`, `2` or `3`) selects one of three slot runs on the object's state
/// vtable; inside answer `1` the `+0x38C` flag of the candidate
/// (`[target+4]`) chooses between two further slot runs, and `mode == 1`
/// replaces the pair with the event helpers `0x80096CA0`/`0x80096D00`.
/// Answer `3` finishes with [`d_en_spin_fumi_jump_set`]/[`d_en_spin_fumi_score_set`], which are the same
/// two `+0x24C`/`+0x250` slots reached directly in the answer-`1` path.
///
/// # Original
/// - Ghidra: `FUN_800964a0` at `0x800964A0` (604 bytes)
/// - Symbol: `dEn_c::Enfumi_check(dCc_c*, dCc_c*, int)`
/// - Evidence: `work/ghidra/main-gb/export/800964a0_FUN_800964a0.c`
/// - observed: `iVar1 = FUN_800a29c0(param_1 + 0x514,&local_28,1);`,
///   `iVar2 = *(int *)(param_3 + 4);`, `if (iVar1 == 1)` /
///   `else if (iVar1 == 2)` / `else if (iVar1 == 3)`, and the
///   `(**(code **)(*(int *)(param_1 + 0x60) + <slot>))(param_1,iVar2)` calls at
///   slots `0x24C`, `0x250`, `0x254`, `0x258`, `0x25C`, `0x260`, `0x264`,
///   `0x268`, `0x26C`, `0x270`, `0x274`, `0x278` and `0x27C`.
///
/// # Arguments
/// - `this`: state-machine owner; `+0x514` is the query sub-object and `+0x60`
///   the state vtable.
/// - `request`: second word of the query block (an event/kind word).
/// - `target`: record whose `+0x04` word is the candidate object.
/// - `mode`: `0` (default pair), `1` (event helper) or anything else (pair
///   only); the export compares it with `0` and `1`.
///
/// # Returns
/// The value `0x800A29C0` returned (`1`, `2`, `3`, or `0` when the query
/// failed); every branch returns it unchanged.
///
/// # Side effects
/// Up to six virtual calls plus one or two event submissions.
///
/// # Safety
/// `this+0x60` and `this+0x514` must be live, `target` readable through
/// `+0x04`, and the candidate readable at `+0x38C`.
///
/// # Confidence
/// high - every slot number, both mode comparisons and all three answers are
/// literal; the two event helpers are passed `this` in `r3` because their own
/// exports drop the second argument.
pub unsafe fn d_en_enfumi_check(this: usize, request: u32, target: usize, mode: i32) -> i32 {
    let mut query = crate::platform::GuestLocal::new( [W99_DESC_80311E6C as u32, request, target as u32]);
    let answer = platform::call3(
        W99_STATE_QUERY,
        (this + 0x514) as u32,
        query.as_mut_ptr() as u32,
        1,
    ) as i32;
    let candidate = FBase::at(target).params();
    if answer == 1 {
        if DActor::at(candidate as usize).kind() == 1 {
            if mode == 0 {
                w99_state_slot(this, 0x260, candidate);
                w99_state_slot(this, 0x264, candidate);
            } else if mode == 1 {
                d_en_fumistep_se(this as u32);
            }
            w99_state_slot(this, 0x24C, candidate);
            w99_state_slot(this, 0x250, candidate);
        } else {
            if mode == 0 {
                w99_state_slot(this, 0x278, candidate);
                w99_state_slot(this, 0x27C, candidate);
            } else if mode == 1 {
                d_en_yoshifumistep_se(this as u32);
            }
            // observed: slot `600` decimal, i.e. `0x258`.
            w99_state_slot(this, 0x258, candidate);
            w99_state_slot(this, 0x25C, candidate);
        }
    } else if answer == 2 {
        w99_state_slot(this, 0x254, candidate);
        w99_state_slot(this, 0x270, candidate);
        w99_state_slot(this, 0x274, candidate);
    } else if answer == 3 {
        if mode == 0 {
            w99_state_slot(this, 0x268, candidate);
            w99_state_slot(this, 0x26C, candidate);
        } else if mode == 1 {
            d_en_fumistep_se(this as u32);
        }
        d_en_spin_fumi_jump_set(this, candidate);
        d_en_spin_fumi_score_set(this, candidate);
    }
    answer
}

// ---------------------------------------------------------------------------
// 0x80096780
// ---------------------------------------------------------------------------

/// Tail-calls state-vtable slot `+0x24C` with the object and a second argument.
///
/// # Original
/// - Ghidra: `FUN_80096780` at `0x80096780` (16 bytes)
/// - Symbol: `dEn_c::SpinFumiJumpSet(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80096780_FUN_80096780.c`
/// - observed: `(**(code **)(*(int *)(param_1 + 0x60) + 0x24c))();` with the
///   decompiler note "Treating indirect jump as call".
///
/// # Arguments
/// - `this`: object whose `+0x60` word is the state vtable.
/// - `other`: candidate handed to the slot in `r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever slot `+0x24C` does.
///
/// # Safety
/// `this+0x60` must be a readable vtable and its `+0x24C` entry a function
/// taking `(this, other)`.
///
/// # Confidence
/// medium - the export prints the jump with no arguments; the two-argument call
/// is proven by [`d_en_enfumi_check`] (`FUN_80096780(param_1,iVar2)`), which reaches
/// the identical slot `+0x24C` directly in its answer-1 path.
pub unsafe fn d_en_spin_fumi_jump_set(this: usize, other: u32) {
    let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
    platform::call2(ActUnk80096780VtableView::at(vtable).unk_24c() as usize, this as u32, other);
}

// ---------------------------------------------------------------------------
// 0x80096790
// ---------------------------------------------------------------------------

/// Tail-calls state-vtable slot `+0x250` with the object and a second argument.
///
/// # Original
/// - Ghidra: `FUN_80096790` at `0x80096790` (16 bytes)
/// - Symbol: `dEn_c::SpinFumiScoreSet(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80096790_FUN_80096790.c`
/// - observed: `(**(code **)(*(int *)(param_1 + 0x60) + 0x250))();` with the
///   "Treating indirect jump as call" note.
///
/// # Arguments
/// - `this`: object whose `+0x60` word is the state vtable.
/// - `other`: candidate handed to the slot in `r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever slot `+0x250` does.
///
/// # Safety
/// `this+0x60` must be a readable vtable whose `+0x250` entry takes
/// `(this, other)`.
///
/// # Confidence
/// medium - the arity is proven by [`d_en_enfumi_check`] and `0x80039B40`, both of
/// which call `FUN_80096790(param_1,iVar2)`; the export itself shows the jump
/// without arguments.
pub unsafe fn d_en_spin_fumi_score_set(this: usize, other: u32) {
    let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
    platform::call2(ActUnk80096790VtableView::at(vtable).unk_250() as usize, this as u32, other);
}

// ---------------------------------------------------------------------------
// 0x800955F0
// ---------------------------------------------------------------------------

/// Applies the actor's orbit step and adds it to the world position.
///
/// `0x80070920` turns the collision sub-object at `+0x1EC` plus the sign of the
/// `+0xE8` value into an `s16` angle. Scaled by `r2-0x6EA0` and evaluated
/// through `0x80237C40`/`0x80237BD0`, the angle drives a two-axis offset whose
/// magnitude is `|+0xE8|`; the offset is stored at `+0xEC`/`+0xF0`. Unless the
/// `+0x45D` freeze flag is set, the `+0x44C` accumulator is added to the x step
/// when the actor is not exploding (`+0x432`/`+0x390`) and its `+0xEC` is at or
/// below zero. The three velocity words `+0xAC`/`+0xB0`/`+0xB4` then receive the
/// step plus the `+0x440`/`+0x444`/`+0x448` biases.
///
/// # Original
/// - Ghidra: `FUN_800955f0` at `0x800955F0` (444 bytes)
/// - Symbol: `dEn_c::posMove()`
/// - Evidence: `work/ghidra/main-gb/export/800955f0_FUN_800955f0.c`
/// - observed: `FUN_80070920(param_1 + 0x1ec, ...)`, the `+0x45C` guard, the two
///   `ABS`/trig pairs, the `+0x45D` freeze block with the three `+0x44C..+0x454`
///   clears, and the three `+=` statements at `+0xAC`/`+0xB0`/`+0xB4`.
/// - observed: the `unaff_GQR0`/`ldexpf` prologues only scale the saved
///   `in_f30`/`in_f31`; they never reach a store in the recovered body.
///
/// # Arguments
/// - `this`: `Wm` stage actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xEC`, `+0xF0`, `+0xAC`, `+0xB0`, `+0xB4` and, while frozen, the
/// three accumulators `+0x44C..+0x454`.
///
/// # Safety
/// `this + 0xAC .. this + 0x45E` must be readable/writable and `+0x1EC` must be
/// a live collision sub-object.
///
/// # Confidence
/// medium - every offset, guard and call is literal; the field roles
/// ("velocity", "orbit") are inferred from the arithmetic, not from a symbol.
pub unsafe fn d_en_pos_move(this: usize) {
    let enemy = DEn { addr: this as u32 };
    let actor = enemy.as_d_actor_multi_state().as_d_actor();
    let base = actor.as_d_base_actor();
    let (pos, speed, offset) = (base.pos(), base.speed(), enemy.move_offset());
    let zero = read_f32(W69_F_ZERO);
    // dBc_c::getSakaMoveAngle(bc, moving left): the slope under the actor.
    let angle = platform::call2(0x8007_0920, actor.bc().addr, u32::from(speed.x() < zero)) as i16;
    if !enemy.unk_45c() {
        let magnitude = (speed.x() as f64).abs();
        let index = (read_f32(W105_F_ANGLE_SCALE) as f64 * angle as u16 as f64) as f32 as f64;
        let cos = call1_f64(0x8023_7C40, index); // nw4r::math::CosFIdx
        let sin = call1_f64(0x8023_7BD0, index); // nw4r::math::SinFIdx
        // The speed runs along the slope: x by its cosine, y gains its sine.
        let mut x_step = (magnitude * cos) as f32;
        let z_step = speed.z();
        let y_step = speed.y() + (magnitude * sin) as f32;
        let push = enemy.unk_44c();
        if enemy.in_water() {
            // In water the x step is scaled down and the push is dropped.
            x_step *= read_f32(W105_F_FREEZE_SCALE);
            push.set_x(zero);
            push.set_y(zero);
            push.set_z(zero);
        } else {
            // `death_info`'s byte at +0x1E (0x432), and `dActor_c`'s +0x390.
            let busy = enemy.death_pending() != 0 || actor.unk_390();
            if !busy && speed.y() <= zero {
                x_step += push.x();
            }
        }
        pos.set_x(pos.x() + (x_step + offset.x()));
        pos.set_y(pos.y() + (y_step + offset.y()));
        pos.set_z(pos.z() + (z_step + offset.z()));
    } else {
        pos.set_x(pos.x() + zero + offset.x());
        pos.set_y(pos.y() + zero + offset.y());
        pos.set_z(pos.z() + zero + offset.z());
    }
}

// ---------------------------------------------------------------------------
// 0x800957B0
// ---------------------------------------------------------------------------

/// Damps the orbit speed and the `+0xEC` offset of a moving stage actor.
///
/// When the collision probe `0x80070CB0` reports contact, `+0xE8` is multiplied
/// by `speed_scale` if that product's factor is below `r2-0x6EB4`; a result
/// smaller than `r2-0x6E98` snaps to zero. When `+0xEC` is already negative it
/// is multiplied by `-offset_scale` and, if that lands below `min_offset`, snaps
/// to zero.
///
/// # Original
/// - Ghidra: `FUN_800957b0` at `0x800957B0` (212 bytes)
/// - Symbol: `dEn_c::Bound(float, float, float)`
/// - Evidence: `work/ghidra/main-gb/export/800957b0_FUN_800957b0.c`
/// - observed: `iVar4 = FUN_80070cb0(param_4 + 0x1ec);`, the
///   `param_2 < *(float *)(r2 - 0x6eb4)` and `ABS(fVar1) < *(float *)(r2 - 0x6e98)`
///   pair, the `*(float *)(param_4 + 0xec) < 0` guard with the `-x * param_3`
///   store, and the `(double)fVar2 < param_1` test.
///
/// # Arguments
/// - `min_offset`: lower bound for `+0xEC`.
/// - `speed_scale`: factor applied to `+0xE8`.
/// - `offset_scale`: factor applied to `-+0xEC`.
/// - `this`: `Wm` stage actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0xE8` and/or `+0xEC`.
///
/// # Safety
/// `this + 0xE8`/`+0xEC` must be writable and `+0x1EC` must be a live collision
/// sub-object.
///
/// # Confidence
/// medium - the whole body is literal; the three `f64` arguments are named after
/// their arithmetic role only.
pub unsafe fn d_en_bound(min_offset: f64, speed_scale: f64, offset_scale: f64, this: usize) {
    if platform::call1(0x8007_0CB0, (this + 0x1EC) as u32) != 0 {
        if speed_scale < read_f32(W69_F_SCALE) as f64 {
            let damped = (DBaseActor::at(this as usize).speed().x() as f64 * speed_scale) as f32;
            DBaseActor::at(this as usize).speed().set_x(damped);
            if (damped as f64).abs() < read_f32(W105_F_SPEED_EPSILON) as f64 {
                DBaseActor::at(this as usize).speed().set_x(read_f32(W69_F_ZERO));
            }
        }
        if DBaseActor::at(this as usize).speed().y() < read_f32(W69_F_ZERO) {
            let scaled = ((-DBaseActor::at(this as usize).speed().y()) as f64 * offset_scale) as f32;
            DBaseActor::at(this as usize).speed().set_y(scaled);
            if (scaled as f64) < min_offset {
                DBaseActor::at(this as usize).speed().set_y(read_f32(W69_F_ZERO));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800976B0
// ---------------------------------------------------------------------------

/// Clears the actor's two rest words while it is airborne.
///
/// `0x80097700` runs the ground query and, when it reports "not grounded", the
/// `r2-0x6EAC` word is copied into `+0xF8` and `+0x118`. The query's answer is
/// returned unchanged.
///
/// # Original
/// - Ghidra: `FUN_800976b0` at `0x800976B0` (76 bytes)
/// - Symbol: `dEn_c::EnWaterCheck(const mVec3_c&)`
/// - Evidence: `work/ghidra/main-gb/export/800976b0_FUN_800976b0.c`
/// - observed: `iVar2 = FUN_80097700();`, the `iVar2 == 0` guard and the two
///   `*(undefined4 *)(param_1 + 0xf8)` / `+0x118` stores of the `r2-0x6eac`
///   word, then `return iVar2 != 0;`.
/// - inferred: the export prints `FUN_80097700()` without arguments. The
///   reconstructed [`d_en_en_water_flag_check`] needs the two-float probe point, which the
///   export never materialises in this frame, so it must arrive in `r4` from the
///   caller and is taken as the `point` parameter here.
///
/// # Arguments
/// - `this`: `Wm` stage actor; `+0x38F` is the probe flag read by
///   [`d_en_en_water_flag_check`].
/// - `point`: the two-float probe point forwarded to [`d_en_en_water_flag_check`].
///
/// # Returns
/// `true` when the ground query reports status `1` or `2`.
///
/// # Side effects
/// Two word stores when the query fails.
///
/// # Safety
/// `this + 0xF8`/`+0x118` must be writable and `point` readable for eight
/// bytes.
///
/// # Confidence
/// low - the guard and both stores are literal, but the probe point is an
/// argument the Ghidra export drops.
pub unsafe fn d_en_en_water_check(this: usize, point: usize) -> bool {
    let grounded = d_en_en_water_flag_check(this, point);
    if !grounded {
        let rest = read_u32(W105_W_REST_WORD);
        DBaseActor::at(this as usize).speed_target().set_y(f32::from_bits(rest));
        DBaseActor::at(this as usize).set_fall_speed_limit(f32::from_bits(rest));
    }
    grounded
}

// ---------------------------------------------------------------------------
// 0x800978C0
// ---------------------------------------------------------------------------

/// Tests whether any active player stands inside a two-axis box.
///
/// For every slot `0..3`, `0x8005F900` resolves the player object; the slot must
/// also be set in the `r13-0x59D8` bit set. The slot counts when the x distance
/// is strictly below `range_x` and the y distance strictly below `range_y`.
///
/// # Original
/// - Ghidra: `FUN_800978c0` at `0x800978C0` (236 bytes)
/// - Symbol: `dEn_c::Area_XY_check(float, float)`
/// - Evidence: `work/ghidra/main-gb/export/800978c0_FUN_800978c0.c`
/// - observed: the `while` over `FUN_8005f900(uVar4)`, the
///   `(*(uint *)(r13 + -23000) & 1 << (uVar4 & 0xff)) == 0` test, the
///   `param_1 <= ABS(*(float *)(iVar2 + 0xac) - *(float *)(param_3 + 0xac))`
///   and y counterpart, the `3 < (int)uVar4` bound and `return 1;`.
///
/// # Arguments
/// - `range_x`: half extent compared against the x distance (an `f64`).
/// - `range_y`: half extent compared against the y distance (an `f64`).
/// - `this`: the object whose `+0xAC`/`+0xB0` are the box centre.
///
/// # Returns
/// `1` when a player slot matches, `0` after slot `3`.
///
/// # Side effects
/// Only the four `0x8005F900` lookups.
///
/// # Safety
/// `this + 0xAC .. this + 0xB4` must be readable.
///
/// # Confidence
/// high - every comparison, the slot bit test and the bound are literal.
pub unsafe fn d_en_area_xy_check(range_x: f64, range_y: f64, this: usize) -> u32 {
    let mut slot = 0u32;
    loop {
        let player = platform::call1(0x8005_F900, slot) as usize;
        let active = read_u8(W105_G_ACTIVE_PLAYERS) & (1u8 << (slot & 0xFF)) != 0;
        if player != 0
            && active
            && range_x > (DBaseActor::at(player).pos().x() - DBaseActor::at(this as usize).pos().x()).abs() as f64
            && range_y > (DBaseActor::at(player).pos().y() - DBaseActor::at(this as usize).pos().y()).abs() as f64
        {
            return 1;
        }
        slot += 1;
        if slot > 3 {
            return 0;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80097A20
// ---------------------------------------------------------------------------

/// Computes the actor's target point, either from a player bone or from `+0xAC`.
///
/// The `+0x38D` byte selects the player, `0x80056CF0` asks whether that player
/// has animation state `4`, and while it has not, `0x8012DE80` fetches the
/// player's three floats, `0x80056E30` adds the bone base `+0x108`, and the two
/// 48-byte matrices are combined before `0x8016F130` extracts the point. When
/// the player is in state `4`, the actor's own `+0xAC` triple is copied out.
///
/// # Original
/// - Ghidra: `FUN_80097a20` at `0x80097A20` (264 bytes)
/// - Symbol: `dEn_c::calcCarryPos(const mVec3_c&)`
/// - Evidence: `work/ghidra/main-gb/export/80097a20_FUN_80097a20.c`
/// - observed: `FUN_8005f900((int)*(char *)(param_2 + 0x38d))`,
///   `FUN_80056cf0(uVar2,4)`, `FUN_8012de80(&local_88,uVar2)`,
///   `FUN_801c0bd0(...)`, `FUN_80056e30(uVar2) + 0x108`, the two
///   `FUN_801c0540` products, `FUN_8016f130(auStack_40,&local_7c)` and the else
///   branch's three `+0xAC` copies.
///
/// # Arguments
/// - `out`: three `f32` slots that receive the point.
/// - `this`: `Wm` stage actor.
/// - `point`: the three-float offset added to the bone transform.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes twelve bytes at `out`.
///
/// # Safety
/// `out` must be writable for twelve bytes; `point` must be readable for
/// twelve; `this + 0x38D` must be readable.
///
/// # Confidence
/// medium - every call and offset is literal; the three matrices are only
/// inferred to be 48-byte transforms from their use with `0x801C0BD0`.
pub unsafe fn d_en_calc_carry_pos(out: usize, this: usize, point: usize) {
    let slot = (DActor::at(this as usize).owner_player() as u8) as i8 as i32;
    let player = platform::call1(0x8005_F900, slot as u32) as usize;
    if platform::call2(0x8005_6CF0, player as u32, 4) == 0 {
        let mut origin = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call2(0x8012_DE80, origin.as_mut_ptr() as u32, player as u32);
        let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
        call3_f32_ptr(
            0x801C_0BD0,
            origin[0],
            origin[1],
            origin[2],
            matrix.as_mut_ptr() as u32,
        );
        let bone = platform::call1(0x8005_6E30, player as u32) as usize;
        platform::call3(
            0x801C_0540,
            matrix.as_ptr() as u32,
            (bone + 0x108) as u32,
            matrix.as_mut_ptr() as u32,
        );
        let mut offset = crate::platform::GuestLocal::new( [0u32; 12]);
        call3_f32_ptr(
            0x801C_0BD0,
            DEnCPoint::at(point).unk_0(),
            DEnCPoint::at(point).unk_4(),
            DEnCPoint::at(point).unk_8(),
            offset.as_mut_ptr() as u32,
        );
        platform::call3(
            0x801C_0540,
            matrix.as_ptr() as u32,
            offset.as_ptr() as u32,
            matrix.as_mut_ptr() as u32,
        );
        let mut result = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call2(
            0x8016_F130,
            matrix.as_ptr() as u32,
            result.as_mut_ptr() as u32,
        );
        write_u32(out, result[0].to_bits());
        write_u32(out + 4, result[1].to_bits());
        write_u32(out + 8, result[2].to_bits());
    } else {
        let x = DBaseActor::at(this as usize).pos().x().to_bits();
        let y = DBaseActor::at(this as usize).pos().y().to_bits();
        let z = DBaseActor::at(this as usize).pos().z().to_bits();
        write_u32(out, x);
        write_u32(out + 4, y);
        write_u32(out + 8, z);
    }
}

// ---------------------------------------------------------------------------
// 0x80097250
// ---------------------------------------------------------------------------

/// Ground-probes the actor's position and runs the matching contact transition.
///
/// The probe [`d_bc_check_water`] is fed the two floats of `point`, the actor's
/// `+0x38F` layer byte and a stack slot seeded from `r2-0x6EB8`. The resulting
/// code then selects one of four groups through the actor's vtable at `+0x60`:
///
/// * `1`, `2`: latch `+0x45D`, save `+0x114`/`+0xF8`/`+0x118` into
///   `+0x4F0`/`+0x4F4`/`+0x4F8`, then slot `+0x21C` and slot `+0xC8`;
/// * `3`: latch `+0x45D` and slot `+0xCC`;
/// * `4`: latch `+0x45D` and slot `+0xD0`;
/// * `0`: restore the three saved words and clear `+0x45D`.
///
/// Every slot except `+0x21C` receives `(f1 = scale, r3 = this, r4 = &record)`
/// where `record` is `{ this+0xAC, probed height, r2-0x6E7C }`.
///
/// # Original
/// - Ghidra: `FUN_80097250` at `0x80097250` (404 bytes)
/// - Symbol: `dEn_c::WaterLineProc(const mVec3_c&, float)`
/// - Evidence: `work/ghidra/main-gb/export/80097250_FUN_80097250.c`
/// - observed: `local_28 = *(undefined4 *)(r2-0x6eb8);`,
///   `iVar1 = FUN_80075270((double)*param_3,(double)param_3[1],
///   *(undefined1 *)(param_2+0x38f),&local_28);`, `local_24 =
///   *(param_2+0xac); local_1c = *(r2-0x6e7c); local_20 = local_28;`, the
///   `iVar1 - 1U < 2` / `== 3` / `== 4` ladder with the `+0x45D` latches and
///   the three `+0x4F0..+0x4F8` saves, the `+0x114`/`+0xF8`/`+0x118` restore,
///   and the four vtable slots `+0x21C`, `+0xC8`, `+0xCC`, `+0xD0`.
/// - observed: the two `ldexpf` blocks only pre-scale the saved quad in the
///   prologue/epilogue and never reach a store; they are the `psq_l`/`psq_st`
///   artefact and are not reproduced.
/// - inferred: `param_1` of the export is the `f1` argument (both call sites
///   pass it in `f1` and only `r3`/`r4` are live for the actor and the point),
///   which is why it is named `scale` here.
///
/// # Arguments
/// - `scale`: `f1`, forwarded to the transition slots.
/// - `this`: `r3`, the `Wm` actor (vtable at `+0x60`).
/// - `point`: `r4`, two floats read as the probe `(x, y)`.
///
/// # Returns
/// The probe code `0..4` (`0` = no surface).
///
/// # Side effects
/// Writes the probe output slot, `+0x45D`, `+0x4F0..+0x4F8` and, in the reset
/// arm, `+0x114`/`+0xF8`/`+0x118`; calls one or two vtable slots.
///
/// # Safety
/// `this` must carry a readable vtable and `point` two readable floats; the
/// probe and the vtable slots must be callable.
///
/// # Confidence
/// medium - the probe call, every guard and all four slot offsets are literal;
/// only the `f1`/`param_1` correspondence is inferred from the call sites.
pub unsafe fn d_en_water_line_proc(scale: f64, this: usize, point: usize) -> i32 {
    let mut height = crate::platform::GuestLocal::at_frame(8, read_f32(W113_F_6EB8));
    let water = crate::platform::guest_fn!(0x8007_5270usize, fn(f64, f64, u32, *mut f32) -> u32);
    let code = water(
        DEnCPoint::at(point).unk_0() as f64,
        DEnCPoint::at(point).unk_4() as f64,
        DActor::at(this as usize).layer() as u32,
        height.as_mut_ptr(),
    ) as i32;
    let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
    let mut target = crate::platform::GuestLocal::at_frame(
        0xC,
        [DBaseActor::at(this as usize).pos().x(), *height, read_f32(W113_F_6E7C)],
    );
    let record = target.as_mut_ptr() as usize;

    let enemy = DEn { addr: this as u32 };
    if (code as u32).wrapping_sub(1) < 2 {
        if !enemy.in_water() {
            enemy.set_in_water(true);
            DEn::at(this as usize).set_saved_gravity(f32::from_bits(DBaseActor::at(this as usize).gravity().to_bits()));
            DEn::at(this as usize).set_saved_speed_target_y(f32::from_bits(DBaseActor::at(this as usize).speed_target().y().to_bits()));
            DEn::at(this as usize).set_saved_fall_speed_limit(f32::from_bits(DBaseActor::at(this as usize).fall_speed_limit().to_bits()));
            platform::call1(ActUnk80097250VtableView::at(vtable).unk_21c() as usize, this as u32);
            // observed: 0x8009730C loads the vtable again.
            let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
            w113_vcall_f64_ptr2(ActUnk80097250VtableView::at(vtable).unk_c8() as usize, scale, this, record);
        }
    } else if code == 3 {
        if !enemy.in_water() {
            enemy.set_in_water(true);
            w113_vcall_f64_ptr2(ActUnk80097250VtableView::at(vtable).unk_cc() as usize, scale, this, record);
        }
    } else if code == 4 {
        if !enemy.in_water() {
            enemy.set_in_water(true);
            w113_vcall_f64_ptr2(ActUnk80097250VtableView::at(vtable).unk_d0() as usize, scale, this, record);
        }
    } else {
        if enemy.in_water() {
            DBaseActor::at(this as usize).set_gravity(f32::from_bits(DEn::at(this as usize).saved_gravity().to_bits()));
            DBaseActor::at(this as usize).speed_target().set_y(f32::from_bits(DEn::at(this as usize).saved_speed_target_y().to_bits()));
            DBaseActor::at(this as usize).set_fall_speed_limit(f32::from_bits(DEn::at(this as usize).saved_fall_speed_limit().to_bits()));
        }
        enemy.set_in_water(false);
    }
    code
}

// ---------------------------------------------------------------------------
// 0x800A1190
// ---------------------------------------------------------------------------

/// Selects a `Wm` variant record from the relative position of two actors and
/// installs it at `this + 0x414`.
///
/// `0x80064A30` is asked to compare `this.+0xAC + this.+0xD0` with the same
/// sum on `other`; its byte result indexes [`W84_VARIANT_TABLE`] (the table the
/// wave-84 body `d_en_block_hit_init` uses for the identical record layout). The
/// record's remaining seven words come verbatim from [`W223_A_RECORD`], the
/// variant is stored at `+0x430`, the first byte of the `other` actor's name
/// (virtual `+0x6C`) at `+0x431`, and `+0x432` is set to `1` - the "record is
/// valid" latch `d_en_block_hit_init` also writes.
///
/// # Original
/// - Ghidra: `FUN_800a1190` at `0x800A1190` (272 bytes)
/// - Symbol: `dEn_c::setDeathInfo_SpinFumi(dActor_c*, int)`
/// - Evidence: `work/ghidra/main-gb/export/800a1190_FUN_800a1190.c`
/// - observed: `bVar10 = FUN_80064a30((double)(*(float *)(param_1 + 0xac) +
///   *(float *)(param_1 + 0xd0)), (double)(*(float *)(param_2 + 0xac) +
///   *(float *)(param_2 + 0xd0)));` then
///   `puVar9 = (**(code **)(*(int *)(param_2 + 0x60) + 0x6c))(param_2);`
///   and the ten stores at `+0x414..+0x432`.
/// - observed: `lfsx f2` / `stfs` around `(&DAT_8042c1b0)[bVar10]`, so the
///   `+0x414` slot is the `f32` table entry, not a word.
///
/// # Arguments
/// - `this`: `Wm` actor receiving the record.
/// - `other`: the actor the variant is chosen against.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One dispatcher call, one virtual `+0x6C` call on `other`, ten stores.
///
/// # Safety
/// `this + 0x414 .. this + 0x432` must be writable and `other + 0x60` must
/// hold a vtable whose `+0x6C` slot returns a readable string pointer.
///
/// # Confidence
/// medium - every offset, call and store is literal; the table entry is a
/// `f32` because the original uses `lfsx`/`stfs`, and the meaning of `+0x414`
/// onwards is taken from the byte-identical record in `d_en_block_hit_init`.
pub unsafe fn d_en_set_death_info_spin_fumi(this: usize, other: usize) {
    let variant = call2_f32_u8_A223(
        FN_80064A30_A223,
        DBaseActor::at(this as usize).pos().x() + DBaseActor::at(this as usize).center_offset().x(),
        DBaseActor::at(other).pos().x() + DBaseActor::at(other).center_offset().x(),
    ) as usize;
    let vtable = read_u32(other + DActor::OFFSET_VPTR) as usize;
    let name = platform::call1(ActUnk800a1190VtableView::at(vtable).unk_6c() as usize, other as u32) as usize;
    let slot = read_u8(name);
    DEn::at(this as usize).set_death_pending(1);
    DEn::at(this as usize).set_death_speed_x(read_f32(W84_VARIANT_TABLE + variant * 4));
    DEn::at(this as usize).set_death_speed_y(RecW223ARecord::at(W223_A_RECORD).unk_4());
    DEn::at(this as usize).set_death_fall_limit(RecW223ARecord::at(W223_A_RECORD).unk_8());
    DEn::at(this as usize).set_death_accel(RecW223ARecord::at(W223_A_RECORD).unk_c());
    DEn::at(this as usize).set_death_state(RecW223ARecord::at(W223_A_RECORD).unk_10());
    DEn::at(this as usize).set_death_unk_428(RecW223ARecord::at(W223_A_RECORD).unk_14());
    DEn::at(this as usize).set_death_unk_42c(RecW223ARecord::at(W223_A_RECORD).unk_18());
    DEn::at(this as usize).set_death_variant(variant as u8);
    DEn::at(this as usize).set_death_killer_slot(slot);
}

// ---------------------------------------------------------------------------
// 0x800A1830
// ---------------------------------------------------------------------------

/// Advances the actor's two 16-bit step counters and runs the per-frame
/// notice/ground update.
///
/// The step direction depends on whether the actor's `+0x459` variant matches
/// the `+0x348` byte: a match gives `+0xC00` and the negated
/// [`W223_A_REPEAT_TABLE`] entry, a mismatch gives `-0xC00` and the entry
/// itself. When the `+0x45D` freeze flag is set the vertical step is scaled by
/// [`F_HALF_A223`] (`0.5`) through the `0x43300000` signed-int conversion and
/// truncated. Both counters are then updated as 16-bit additions, the actor is
/// ticked with [`FN_8006CDE0_A223`] and [`d_en_pos_move`], and
/// [`do_stuff_and_mark_dead`] is called with `1.0f`, `this` and `this + 0xAC`.
///
/// # Original
/// - Ghidra: `FUN_800a1830` at `0x800A1830` (216 bytes)
/// - Symbol: `dEn_c::executeState_DieFall()`
/// - Evidence: `work/ghidra/main-gb/export/800a1830_FUN_800a1830.c`
/// - observed: `uVar2 = (uint)*(byte *)(param_1 + 0x459); if (*(byte *)
///   (param_1 + 0x348) == uVar2) { uVar3 = 0xc00; sVar1 = -*(short *)
///   (unaff_r2 + -28000 + uVar2 * 2); } else { sVar1 = *(short *)(...); uVar3
///   = 0xfffff400; }`
/// - observed: the `0x43300000` / `xoris` pair converts the signed step to
///   `double`, subtracts `2^52 + 2^31`, multiplies by `*(float *)(r2-0x6ebc)`
///   (`0.5f`) and `fctiwz`-truncates it.
/// - observed: `sth` at `+0x100`/`+0x102`, then the three calls.
///
/// # Arguments
/// - `this`: the `Wm` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two 16-bit counters, one clamped float tick and the notice latch path
/// inside [`do_stuff_and_mark_dead`].
///
/// # Safety
/// `this + 0x100`, `+0x102`, `+0x348`, `+0x459` and `+0x45D` must be
/// readable/writable and `this + 0xAC` must hold two readable floats.
///
/// # Confidence
/// high - the branch, both constants, the conversion sequence and the three
/// calls are all literal; only the table's unit (tiles?) is unknown.
pub unsafe fn d_en_execute_state_die_fall(this: usize) {
    let variant = DEn::at(this as usize).unk_459() as usize;
    let entry = read_u16(W223_A_REPEAT_TABLE + variant * 2) as i16 as i32;
    let (mut step, target) = if DActor::at(this as usize).facing() == variant as u8 {
        (0xC00i32, -entry)
    } else {
        (-0xC00i32, entry)
    };
    if ActUnk800a1830ThisArr::at(this).unk_45d() != 0 {
        step = (step as f64 * read_f32(F_HALF_A223) as f64) as i32;
    }
    DBaseActor::at(this as usize).angle().set_x(((DBaseActor::at(this as usize).angle().x() as u16).wrapping_add(step as i16 as u16)) as i16);
    DBaseActor::at(this as usize).angle().set_y(((DBaseActor::at(this as usize).angle().y() as u16).wrapping_add(target as i16 as u16)) as i16);
    platform::call1(FN_8006CDE0_A223, this as u32);
    platform::call1(0x8009_55F0, this as u32);
    let finish = crate::platform::guest_fn!(0x8009_7170usize, fn(f64, usize, usize));
    finish(read_f32(F_ONE_A223) as f64, this, this + 0xAC);
}

// ---------------------------------------------------------------------------
// 0x800A1980
// ---------------------------------------------------------------------------

/// Emits the `"Wm_en_burst_m"` burst effect at the actor's feet.
///
/// [`W33_CAMERA_SUM`] (`0x8006CED0`) sums `+0xAC/+0xD0`, `+0xB0/+0xD4` and
/// `+0xB4/+0xD8` into a three-float stack vector; that vector is handed to
/// [`DDYL_LOAD_PATH`] with the effect name and two zero words, and the actor
/// then runs the virtual `+0x98` update with itself.
///
/// # Original
/// - Ghidra: `FUN_800a1980` at `0x800A1980` (100 bytes)
/// - Symbol: `dEn_c::initializeState_DieSmoke()`
/// - Evidence: `work/ghidra/main-gb/export/800a1980_FUN_800a1980.c`
/// - observed: `FUN_8006ced0(auStack_18,param_1);
///   FUN_8016c890(s_Wm_en_burst_m_80313488,0,auStack_18,0,0);
///   (**(code **)(*(int *)(param_1 + 0x60) + 0x98))(param_1);`
/// - observed: the frame is `0x20` bytes and the vector sits at `r1+8`; only
///   the first three words are written.
///
/// # Arguments
/// - `this`: the `Wm` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One effect request and one virtual `+0x98` call.
///
/// # Safety
/// `this + 0x60` must hold a vtable with a callable `+0x98` slot and the three
/// position pairs at `+0xAC..+0xD8` must be readable.
///
/// # Confidence
/// high - the buffer, the five arguments and the virtual slot are literal; the
/// name is read verbatim from `0x80313488`.
pub unsafe fn d_en_initialize_state_die_smoke(this: usize) {
    let mut burst = crate::platform::GuestLocal::new( [0u32; 3]);
    platform::call2(W33_CAMERA_SUM, burst.as_mut_ptr() as u32, this as u32);
    platform::call5(
        DDYL_LOAD_PATH,
        S_WM_EN_BURST_M_A223 as u32,
        0,
        burst.as_ptr() as u32,
        0,
        0,
    );
    let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
    platform::call1(ActUnk800a1980VtableView::at(vtable).unk_98() as usize, this as u32);
}

// ---------------------------------------------------------------------------
// 0x800A0EA0
// ---------------------------------------------------------------------------

/// Initialises one actor's variant record from a source actor.
///
/// The block written at `+0x414..+0x432` is the same variant record the
/// wave-84 course actor owns (see [`d_en_block_hit_init`]): two position floats, two
/// padding floats, one argument word, two `0xFFFFFFFF` sentinels and two flag
/// bytes. The positions come from the caller's `(x, z)` pair, the first flag
/// from the height comparison `0x80064A30` over the two actors' `+0xAC` and
/// `+0xD0` fields, and the second from the byte the *source* actor's vtable
/// slot `+0x6C` returns.
///
/// # Original
/// - Ghidra: `FUN_800a0ea0` at `0x800A0EA0` (260 bytes)
/// - Symbol: `dEn_c::setDeathInfo_Fumi(dActor_c*, mVec2_c, const sStateIDIf_c&, int)`
/// - Evidence: `work/ghidra/main-gb/export/800a0ea0_FUN_800a0ea0.c`
/// - observed: the prologue `bl 0x802dcd74` is `__savegprlr_27`, so the
///   export's `iVar8` (the `u64` high half) is the incoming `r3` and `iVar11`
///   is `r4`: every store lands in `param_1`, and the `0x80064A30` pair and
///   the `+0x6C` call both use `param_2`.
/// - observed: `fadds f2,f3,f2` over `lfs 0xAC(r4)`/`lfs 0xD0(r4)` and
///   `fadds f1,f1,f0` over `lfs 0xAC(r3)`/`lfs 0xD0(r3)` at
///   `0x800A0EB4..0x800A0ED8`, so `f1` is the record owner's sum.
/// - observed: `lwz r12,0x60(r28)`/`mr r3,r28` at `0x800A0EE0`/`0x800A0EE8`
///   then `lwz r12,0x6C(r12)` and `bcctr`, and `lbz r9,0x0(r3)` at
///   `0x800A0EFC` for the second flag.
/// - observed: the store block `0x800A0F4C..0x800A0F70` writes `1`,
///   `pos[0]`, `pos[1]`, `-4.0f`, `-0.24374999f`, the fourth argument,
///   `0xFFFFFFFF`, `0xFFFFFFFF`, the height flag and the recorder byte.
/// - observed: `stw` of the same eight words into `r1+0x8..0x25` at
///   `0x800A0F10..0x800A0F8C` builds an unused stack copy of the record; those
///   stores are dead and are not reproduced.
///
/// # Arguments
/// - `this`: actor whose variant record is written.
/// - `source`: actor whose `+0xAC`/`+0xD0` extents and `+0x6C` recorder feed
///   the initialiser.
/// - `position`: address of the two-float `(x, z)` pair.
/// - `arg4`: word stored raw at `+0x424`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x414..+0x432` and calls `0x80064A30` plus one virtual method.
///
/// # Safety
/// `this` must be a writable actor with that record, `source` must have a live
/// `+0x60` vtable whose `+0x6C` slot returns a readable byte, and `position`
/// must be readable for eight bytes.
///
/// # Confidence
/// high - every load, store and call is literal in the disassembly; only the
/// field *names* (variant record, height flag) are inferred from the wave-84
/// layout.
pub unsafe fn d_en_set_death_info_fumi(this: usize, source: usize, position: usize, arg4: u32) {
    // observed: f1 = this.ac + this.d0, f2 = source.ac + source.d0.
    let height_flag = w223b_call_f32x2(
        0x8006_4A30,
        DBaseActor::at(this as usize).pos().x() + DBaseActor::at(this as usize).center_offset().x(),
        DBaseActor::at(source).pos().x() + DBaseActor::at(source).center_offset().x(),
    ) as u8;

    let vtable = read_u32(source + DActor::OFFSET_VPTR) as usize;
    let recorder = platform::call1(ActUnk800a0ea0VtableView::at(vtable).unk_6c() as usize, source as u32) as usize;
    let recorder_byte = DEnCRecorder::at(recorder).unk_0();

    DEn::at(this as usize).set_death_pending(1);
    DEn::at(this as usize).set_death_speed_x(read_f32(position));
    DEn::at(this as usize).set_death_speed_y(ActUnk800a0ea0PositionView::at(position).unk_4());
    DEn::at(this as usize).set_death_fall_limit(read_f32(W223B_F_MINUS_4));
    DEn::at(this as usize).set_death_accel(read_f32(W223B_F_420));
    DEn::at(this as usize).set_death_state(arg4);
    DEn::at(this as usize).set_death_unk_428(read_u32(W223B_W_428));
    DEn::at(this as usize).set_death_unk_42c(read_u32(W223B_W_42C));
    DEn::at(this as usize).set_death_variant(height_flag);
    DEn::at(this as usize).set_death_killer_slot(recorder_byte);
}

// ---------------------------------------------------------------------------
// 0x800A2670
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` parent links and returns the first node whose
/// child answers a non-zero word to vtable slot `+0xC`.
///
/// Each step tests the node's `+0x30` child through the child's own vtable
/// slot `+0xC`; a non-zero answer stops the walk at the *parent*. Five failed
/// tests fall through to a recursive call with the fifth child, so the whole
/// chain is walked without a loop in the original.
///
/// # Original
/// - Ghidra: `FUN_800a2670` at `0x800A2670` (224 bytes)
/// - Symbol: `sFStateVirtualID_c<dEn_c>::superID() const`
/// - Evidence: `work/ghidra/main-gb/export/800a2670_FUN_800a2670.c`
/// - observed: five identical
///   `lwz r3,0x30(rX) / lwz r12,0x0(r3) / lwz r12,0xC(r12) / bcctr` groups at
///   `0x800A2684`, `0x800A26A4`, `0x800A26C4`, `0x800A26E4` and `0x800A2704`,
///   each followed by `cmpi cr0,3,r3,0` and a branch to the `mr r3,r31`
///   epilogue.
/// - observed: the last step is `lwz r3,0x30(r31)` and `bl 0x800a2670` at
///   `0x800A2724`/`0x800A2728`, with `mr r31,r3` taking the result.
///
/// # Arguments
/// - `this`: root actor of the parent chain.
///
/// # Returns
/// The last node reached before a child test succeeded, or the recursion's
/// result once five links were consumed.
///
/// # Side effects
/// One virtual call per link; recursion until a test succeeds.
///
/// # Safety
/// Every node in the chain must be readable at `+0x30` and carry a live
/// `+0x0` vtable whose `+0xC` slot accepts the node as `r3`.
///
/// # Confidence
/// high - the five straight-line tests and the recursive tail are literal.
pub unsafe fn s_f_state_virtual_id_d_en_super_id(this: usize) -> usize {
    let mut current = this;
    for _ in 0..5usize {
        let child = SFStateVirtualID::at(current as usize).unk_30() as usize;
        let vtable = read_u32(child) as usize;
        if platform::call1(ActUnk800a2670VtableView::at(vtable).unk_c() as usize, child as u32) != 0 {
            return current;
        }
        current = SFStateVirtualID::at(current as usize).unk_30() as usize;
    }
    s_f_state_virtual_id_d_en_super_id(current)
}

// ---------------------------------------------------------------------------
// 0x800A2840
// ---------------------------------------------------------------------------

/// Forwards to the shared descriptor dispatcher `0x802DCBFC`, duplicating the
/// second argument into the first two callee slots.
///
/// The original also places `param_1 + 0x24` in `r12`, the register the
/// dispatcher reads its three-word method record from; that is the reason the
/// wrapper exists (the descriptor belongs to the object in the third slot).
///
/// # Original
/// - Ghidra: `FUN_800a2840` at `0x800A2840` (48 bytes)
/// - Symbol: `sFStateID_c<dEn_c>::finalizeState(dEn_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/800a2840_FUN_800a2840.c`
/// - observed: `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` /
///   `bl 0x802dcbfc` at `0x800A2848..0x800A2858`, matching
///   `FUN_802dcbfc(param_2,param_2,param_1);`.
///
/// # Arguments
/// - `first`: value placed in the third callee slot (`r5`) and the base of the
///   `+0x24` method record the original keeps in `r12`.
/// - `second`: duplicated into the callee's `r3`/`r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does.
///
/// # Safety
/// `first + 0x24` must hold the three-word dispatch descriptor and the
/// dispatched slot must be callable with `(second, second, first)`.
///
/// # Confidence
/// high - the three register moves are literal, and [`interface_call3`]
/// resolves the `first + 0x24` descriptor.
pub unsafe fn s_f_state_id_d_en_finalize_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// ---------------------------------------------------------------------------
// 0x800A0700
// ---------------------------------------------------------------------------

/// Publishes the `+0x414..+0x432` variant record from a sector index.
///
/// The sector comes from the two forward positions (`+0xAC + +0xD0` of `this`
/// and of the object behind `source+4`) through `0x80064A30`. The object's
/// `+0x60` vtable `+0x6C` slot supplies the second kind byte, and the two-word
/// point `(+0x90, +0x94)` of `target` is submitted to `0x800954D0`.
///
/// When the kind byte is `0..3` the sibling's spin counter `+0x134` is stepped
/// (`min(+0x134 + 1, 8)`) after `0x80065B80` is told whether this actor's
/// `+0x510` mode equals `2`, and `0x8009F710(this+0x510, counter)` supplies the
/// `+0x428` word. Otherwise the `r13-0x5924` event manager receives message
/// `0x17B` carrying the formatted `+0xAC` position and `+0x428` stays `-1`.
///
/// # Original
/// - Ghidra: `FUN_800a0700` at `0x800A0700` (452 bytes)
/// - Symbol: `dEn_c::hitCallback_Shell(dCc_c*, dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/800a0700_FUN_800a0700.c`
/// - observed: `lwz r28,0x4(r5)`, the two `fadds` on `+0xAC`/`+0xD0`, the
///   `rlwinm r31,r3,0,24,31` byte mask, `bcctr` through `vtable+0x6C`, the
///   `(0x90, 0x94, r2-0x6DA0)` stack triple and the `0x800954D0` call.
/// - observed: `cmplwi cr0,r30,3 / bt cr0.gt` selects the counter arm when the
///   kind byte is `<= 3`; that arm reads `+0x510 == 2`, calls `0x80065B80`,
///   clamps `+0x134` to `8` and calls `0x8009F710(this+0x510, +0x134)`.
/// - observed: the other arm loads `r13-0x5924`, formats with `0x8006A4B0`
///   and calls `0x80197F00(manager, 0x17B, text, 0)`.
/// - observed: `stfs` from `0x8042C1B0 + 4*sector`, the `0x802F0684..0x802F0698`
///   words at `+0x418..+0x42C`, and the `+0x430`/`+0x431`/`+0x432` byte stores.
/// - prose: the original also mirrors the nine record words into a dead stack
///   slot at `r1+0x28..r1+0x45` after the real stores; those copies are never
///   read and are not reproduced.
///
/// # Arguments
/// - `this`: actor; `+0x60` is its vtable and `+0x510` its spin mode.
/// - `target`: object supplying the `(+0x90, +0x94)` submission point.
/// - `source`: record whose `+0x4` word is the sibling object.
///
/// # Returns
/// `1`, the value the original returns in `r3`.
///
/// # Side effects
/// Nine record stores, one virtual query, one `0x800954D0` effect submit, the
/// `0x80065B80`/`0x8009F710` counter pair (or the `0x17B` message), and the
/// sibling's `+0x134` counter bump.
///
/// # Safety
/// `this`, `target`, `source` and `*(source+4)` must be live; `+0x60` must be a
/// real vtable whose `+0x6C` slot returns a readable byte pointer.
///
/// # Confidence
/// high - every load, store, branch and constant is literal; only the role of
/// the two floats (`// inferred:` forward positions) is named.
pub unsafe fn d_en_hit_callback_shell(this: usize, target: usize, source: usize) -> u32 {
    let other = FBase::at(source).params() as usize;
    let forward_this = DBaseActor::at(this as usize).pos().x() + DBaseActor::at(this as usize).center_offset().x();
    let forward_other = DBaseActor::at(other).pos().x() + DBaseActor::at(other).center_offset().x();
    let sector_of = crate::platform::guest_fn!(W223C_SECTOR_INDEX, fn(f32, f32) -> u32);
    let sector = sector_of(forward_this, forward_other) as u8;

    let vtable = read_u32(other + DActor::OFFSET_VPTR) as usize;
    let kind_ptr = platform::call1(ActUnk800a0700VtableView::at(vtable).unk_6c() as usize, other as u32) as usize;
    let kind = DEnCKindPtr::at(kind_ptr).unk_0();

    let mut point = crate::platform::GuestLocal::at_frame(0x18, [0u32; 3]);
    point[0] = ActUnk800a0700TargetArr::at(target).unk_90();
    point[1] = ActUnk800a0700TargetArr::at(target).unk_94();
    point[2] = read_u32(F_POINT_Z_6DA0_D);
    platform::call2(0x8009_54D0, this as u32, point.as_mut_ptr() as u32);

    let mut pending = 0xFFFF_FFFFu32;
    if kind <= 3 {
        let bump = if DEn::at(this).unk_510() == 2 { 1 } else { 0 };
        let counter = DActor::at(other).unk_134();
        platform::call3(W223C_UPDATE_SPIN_COUNTER, other as u32, counter, bump);
        let mut next = DActor::at(other).unk_134().wrapping_add(1);
        if next as i32 >= 8 {
            next = 8;
        }
        DActor::at(other).set_unk_134(next);
        pending = platform::call2(W223C_RESOLVE_VARIANT_WORD, (this + 0x510) as u32, next);
    } else {
        let manager = read_u32(W69_G_EVENT_MANAGER);
        let mut text = crate::platform::GuestLocal::at_frame(8, [0u32; 2]);
        platform::call2(0x8006_A4B0, text.as_mut_ptr() as u32, (this + 0xac) as u32);
        platform::call4(0x8019_7F00, manager, 0x17B, text.as_mut_ptr() as u32, 0);
    }

    DEn::at(this as usize).set_death_pending(1);
    DEn::at(this as usize).set_death_speed_x(RecW84VariantTable::at(W84_VARIANT_TABLE).arr_0_x4(sector as usize));
    DEn::at(this as usize).set_death_speed_y(RecW223cRecordA::at(W223C_RECORD_A).unk_4());
    DEn::at(this as usize).set_death_fall_limit(RecW223cRecordA::at(W223C_RECORD_A).unk_8());
    DEn::at(this as usize).set_death_accel(RecW223cRecordA::at(W223C_RECORD_A).unk_c());
    DEn::at(this as usize).set_death_state(RecW223cRecordA::at(W223C_RECORD_A).unk_10());
    DEn::at(this as usize).set_death_unk_428(pending);
    DEn::at(this as usize).set_death_unk_42c(RecW223cRecordA::at(W223C_RECORD_A).unk_18());
    DEn::at(this as usize).set_death_variant(sector);
    DEn::at(this as usize).set_death_killer_slot(kind);
    1
}

// ---------------------------------------------------------------------------
// 0x800A0DC0
// ---------------------------------------------------------------------------

/// Publishes the `+0x414..+0x432` variant record from the actor's own
/// `+0x38D` byte, or from the other object's `+0x6C` kind byte.
///
/// # Original
/// - Ghidra: `FUN_800a0dc0` at `0x800A0DC0` (212 bytes)
/// - Symbol: `dEn_c::setDeathInfo_Smoke(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/800a0dc0_FUN_800a0dc0.c`
/// - observed: `lbz r11,0x38d(r3)`, the `if (param_2 != 0)` guard around
///   `(**(code **)(*(int *)(param_2 + 0x60) + 0x6c))(param_2)` and the
///   `lbz r11,0x0(r3)` of its result.
/// - observed: `stb r0,0x432` with `r0 = 1`, the `0x802F06E0..0x802F06F8`
///   word loads stored at `+0x414..+0x42C`, `lsb 0x24(r1)` (the top byte of
///   `0x802F06FC`) stored at `+0x430` and `stb r11,0x431`.
/// - prose: the original additionally copies the tail words into a dead stack
///   slot at `r1+0x18..r1+0x25`; those copies are never read.
///
/// # Arguments
/// - `this`: actor receiving the record.
/// - `other`: object whose kind byte wins, or `0` to keep `+0x38D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Nine stores at `+0x414..+0x432` and, for a non-null `other`, one virtual
/// query.
///
/// # Safety
/// `this + 0x38D` and `this + 0x414 .. this + 0x433` must be writable;
/// `other + 0x60` must be a live vtable when `other` is non-zero.
///
/// # Confidence
/// high - the null guard, the four `0x802F06E0` words, the three tail words and
/// the two bytes are all literal.
pub unsafe fn d_en_set_death_info_smoke(this: usize, other: usize) {
    let mut variant = (DActor::at(this as usize).owner_player() as u8);
    if other != 0 {
        let vtable = read_u32(other + DActor::OFFSET_VPTR) as usize;
        let kind_ptr = platform::call1(ActUnk800a0dc0VtableView::at(vtable).unk_6c() as usize, other as u32) as usize;
        variant = DEnCKindPtr::at(kind_ptr).unk_0();
    }
    DEn::at(this as usize).set_death_pending(1);
    DEn::at(this as usize).set_death_speed_x(read_f32(W223C_RECORD_B));
    DEn::at(this as usize).set_death_speed_y(RecW223cRecordB::at(W223C_RECORD_B).unk_4());
    DEn::at(this as usize).set_death_fall_limit(RecW223cRecordB::at(W223C_RECORD_B).unk_8());
    DEn::at(this as usize).set_death_accel(RecW223cRecordB::at(W223C_RECORD_B).unk_c());
    DEn::at(this as usize).set_death_state(RecW223cRecordB::at(W223C_RECORD_B).unk_10());
    DEn::at(this as usize).set_death_unk_428(RecW223cRecordB::at(W223C_RECORD_B).unk_14());
    DEn::at(this as usize).set_death_unk_42c(RecW223cRecordB::at(W223C_RECORD_B).unk_18());
    DEn::at(this as usize).set_death_variant((RecW223cRecordB::at(W223C_RECORD_B).unk_1c() >> 24) as u8);
    DEn::at(this as usize).set_death_killer_slot(variant);
}

// ---------------------------------------------------------------------------
// 0x800A1C80
// ---------------------------------------------------------------------------

/// Seeds the nine-entry label table and prints one label for the other
/// object's `+0x1082` byte.
///
/// The first call lazily fills `0x80357DA8..0x80357DC8` with
/// `0x17C..0x182, 0x182, 0x182` and sets the `r13-0x5778` seed byte. The index
/// is the signed byte at `other+0x1082` clamped to `8` by an unsigned compare,
/// so a negative byte also clamps. `this`'s `+0x60` vtable `+0x248` slot then
/// selects a player record; a non-zero answer forwards the `r13-0x56D0`
/// player-stat pointer to `0x800CE8C0`. The remaining calls build the
/// `+0xAC..+0xB4` position, convert it with `0x8006A4B0` and print the table
/// entry for the index through the `r13-0x5924` event manager.
///
/// # Original
/// - Ghidra: `FUN_800a1c80` at `0x800A1C80` (260 bytes)
/// - Symbol: `dEn_c::setDeathSound_Slip(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/800a1c80_FUN_800a1c80.c`
/// - observed: `if (*(char *)(unaff_r13 + -0x5778) == '\0')` and the nine
///   `DAT_80357da8..DAT_80357dc8 = 0x17c..0x182` stores plus the seed byte.
/// - observed: `uVar2 = (uint)*(char *)(param_2 + 0x1082); if (8 < uVar2)
///   uVar2 = 8;`, the `+0x248` virtual call, `if (iVar1 != 0)
///   FUN_800ce8c0(*(undefined4 *)(unaff_r13 + -0x56d0));`,
///   `FUN_8006ced0(auStack_20,param_1)`, `FUN_8006a4b0(auStack_28,auStack_20)`
///   and `FUN_80197f00(uVar3,(&DAT_80357da8)[uVar2],auStack_28,0)`.
/// - prose: `0x8006CED0` writes the three floats it builds at `+0xAC..+0xB4`,
///   and `0x8006A4B0` converts them into two floats, so both locals are small
///   tuples, not strings.
///
/// # Arguments
/// - `this`: actor; `+0x60` is its vtable and `+0xAC..+0xB4` its position.
/// - `other`: object whose `+0x1082` byte selects the label.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On first use seeds nine words and one byte; may select a player record and
/// notify `0x800CE8C0`; always prints one label.
///
/// # Safety
/// `this` must have a live `+0x60` vtable and a readable position; `other`
/// `+0x1082` must be readable; the label table and the `r13` globals must be
/// writable/readable.
///
/// # Confidence
/// high - the nine constants, the unsigned clamp, the guarded notify and the
/// three call sequences are literal.
pub unsafe fn d_en_set_death_sound_slip(this: usize, other: usize) {
    if read_u8(W223C_LABEL_SEEDED) == 0 {
        write_u32(W223C_LABEL_TABLE, 0x17C);
        RecW223cLabelTable::at(W223C_LABEL_TABLE).set_unk_4(0x17D);
        RecW223cLabelTable::at(W223C_LABEL_TABLE).set_unk_8(0x17E);
        RecW223cLabelTable::at(W223C_LABEL_TABLE).set_unk_c(0x17F);
        RecW223cLabelTable::at(W223C_LABEL_TABLE).set_unk_10(0x180);
        RecW223cLabelTable::at(W223C_LABEL_TABLE).set_unk_14(0x181);
        RecW223cLabelTable::at(W223C_LABEL_TABLE).set_unk_18(0x182);
        RecW223cLabelTable::at(W223C_LABEL_TABLE).set_unk_1c(0x182);
        RecW223cLabelTable::at(W223C_LABEL_TABLE).set_unk_20(0x182);
        write_u8(W223C_LABEL_SEEDED, 1);
    }

    let raw = DaPlBase::at(other).unk_1082() as i8 as i32 as u32;
    let index = if raw > 8 { 8 } else { raw };
    let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
    let selected = platform::call2(ActUnk800a1c80VtableView::at(vtable).unk_248() as usize, this as u32, index);
    if selected != 0 {
        platform::call1(W223C_PLAYER_NOTIFY, read_u32(W48_G_PLAYER_STATS));
    }

    let mut world = crate::platform::GuestLocal::new( [0u32; 3]);
    platform::call2(W33_CAMERA_SUM, world.as_mut_ptr() as u32, this as u32);
    let mut screen = crate::platform::GuestLocal::new( [0u32; 2]);
    platform::call2(
        0x8006_A4B0,
        screen.as_mut_ptr() as u32,
        world.as_mut_ptr() as u32,
    );
    let manager = read_u32(W69_G_EVENT_MANAGER);
    platform::call4(
        0x8019_7F00,
        manager,
        read_u32(W223C_LABEL_TABLE + index as usize * 4),
        screen.as_mut_ptr() as u32,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x800A2530
// ---------------------------------------------------------------------------

/// Releases a node and frees it when the size is positive.
///
/// # Original
/// - Ghidra: `FUN_800a2530` at `0x800A2530` (92 bytes)
/// - Symbol: `sFStateVirtualID_c<dEn_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/800a2530_FUN_800a2530.c`
/// - observed: `if ((param_1 != 0) && (FUN_8015f800(param_1,0), 0 < param_2))`
///   then `FUN_802b9280(param_1);` and `return param_1;`.
/// - prose: the instruction stream (`cmpi cr0,3,r3,0` twice, `bc 4,1`) is
///   byte-identical to [`s_f_state_virtual_id_d_enemy_carry_destruct`], which is the same body.
///
/// # Arguments
/// - `this`: node to release, or `0`.
/// - `size`: allocation size; the free only runs when it is positive.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// One `0x8015F800` release and, for a positive size, one `0x802B9280` free.
///
/// # Safety
/// `this` must be a live object whose destructor is `0x8015F800`.
///
/// # Confidence
/// high - the export and the disassembly agree with the translated sibling.
pub unsafe fn s_f_state_virtual_id_d_en_dtor(this: usize, size: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if size > 0 {
            platform::call2(DELETE_ONE, this as u32, size as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800A2810
// ---------------------------------------------------------------------------

/// Forwards to the `0x802DCBFC` dispatcher with `r12 = first + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_800a2810` at `0x800A2810` (48 bytes)
/// - Symbol: `sFStateID_c<dEn_c>::executeState(dEn_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/800a2810_FUN_800a2810.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`.
/// - observed: `mr r5,r3; mr r3,r4; addi r12,r5,0x18; bl 0x802dcbfc`, so the
///   dispatcher also receives `first + 0x18` in `r12`.
///
/// # Arguments
/// - `first`: object whose `+0x18` address is handed over in `r12`.
/// - `second`: object passed in both `r3` and `r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the dispatched method does.
///
/// # Safety
/// `first + 0x18` must be a valid target for the dispatcher and `second` must
/// be whatever that target expects.
///
/// # Confidence
/// high - the three register arguments are literal, and
/// [`interface_call3`] now resolves the `first + 0x18` descriptor and forwards
/// `second` in both `r4` and `r5`.
pub unsafe fn s_f_state_id_d_en_execute_state(first: usize, second: usize) {
    let _ = interface_call3::<u32>(first, second as u32, 0x18, second as u32, first as u32);
}

// ---------------------------------------------------------------------------
// 0x800A02D0
// ---------------------------------------------------------------------------

/// Runs the actor-versus-player proximity pass and submits effect `0x194`.
///
/// # Original
/// - Ghidra: `FUN_800a02d0` at `0x800A02D0` (228 bytes)
/// - Symbol: `dEn_c::hitCallback_YoshiHipAttk(dCc_c*, dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/800a02d0_FUN_800a02d0.c`
/// - observed: the two `fadds` pairs `(+0xAC + +0xD0)` for `this` and the event
///   actor, the `0x80064A30` dispatch, the `+0x6C` virtual call whose result is
///   dereferenced for the slot byte, `0x8009F5F0`/`0x8009F710` for the frame
///   index, the `-1 < index && slot < 4` guard around `0x800E20A0`, then
///   `0x8006A4B0`/`0x80197F00(...,0x194,...)` with the `r13-0x5924` manager and
///   `FUN_800a0fb0(this, actor)`; the constant return `1`.
///
/// # Arguments
/// - `this`: actor that publishes the state; `+0x510` is its frame table.
/// - `_arg`: never read by the body (Ghidra's `param_2`).
/// - `event`: event record; its `+0x04` word is the actor pointer.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// One dispatch, one virtual query, one two-float notice call, one three-word
/// position build and one effect submission; plus `0x800A0FB0`.
///
/// # Safety
/// `event + 4` must hold a live actor with a `+0x60` vtable whose `+0x6C` slot
/// returns a readable pointer; `this + 0x510` must be a frame table.
///
/// # Confidence
/// medium - every load, store, call and the `1` return are literal; the two
/// `r2` floats are re-read rather than baked in and the effect ids are opaque.
pub unsafe fn d_en_hit_callback_yoshi_hip_attk(this: usize, _arg: u32, event: usize) -> u32 {
    let actor = DCc::at(event).owner() as usize;
    call_f32x2_D(
        0x8006_4A30,
        DBaseActor::at(this as usize).pos().x() + DBaseActor::at(this as usize).center_offset().x(),
        DBaseActor::at(actor).pos().x() + DBaseActor::at(actor).center_offset().x(),
    );
    let vtable = read_u32(actor + DActor::OFFSET_VPTR) as usize;
    let name = platform::call1(ActUnk800a02d0VtableView::at(vtable).unk_6c() as usize, actor as u32) as usize;
    let slot = read_u8(name);
    let frame = platform::call1(0x8009_F5F0, actor as u32);
    let index = platform::call2(0x8009_F710, (this + 0x510) as u32, frame) as i32;
    if index >= 0 && slot < 4 {
        call2_f64_ptr4(
            0x800E_20A0,
            read_f32(W92_F_SAMPLE_X) as f64,
            read_f32(W69_F_SAMPLE_Y) as f64,
            read_u32(W69_G_NOTICE_OWNER),
            this as u32,
            index as u32,
            slot as u32,
        );
    }
    let manager = read_u32(W69_G_EVENT_MANAGER);
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    platform::call2(
        0x8006_A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    platform::call4(0x8019_7F00, manager, 0x194, position.as_mut_ptr() as u32, 0);
    platform::call2(0x800A_0FB0, this as u32, actor as u32);
    1
}

// ---------------------------------------------------------------------------
// 0x800A0550
// ---------------------------------------------------------------------------

/// Publishes the variant record selected by the actor's height mode.
///
/// # Original
/// - Ghidra: `FUN_800a0550` at `0x800A0550` (432 bytes)
/// - Symbol: `dEn_c::hitCallback_YoshiFire(dCc_c*, dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/800a0550_FUN_800a0550.c`
/// - observed: `countLeadingZeros((uint)(X <= *(float *)(actor + 0xe8)))`
///   folded to the two-valued selection, the `0x8006CED0` position build,
///   `0x80066630(manager, point, mode, 1, 0)`, the `+0x6C` virtual slot byte,
///   the `+0x90/+0x94` pair handed to `0x800954D0`, the
///   `([param_2+0x510] == 2)` flag passed to `0x80065B80`, the `+0x134`
///   counter clamped at `8`, `0x8009F710` for the frame id, and the
///   eight-word `0x802F0660` copy into `+0x414..+0x42C`.
/// - observed: Ghidra's `FUN_802dcd74()` `undefined8` return is the
///   compiler's `stw r27..r31` save thunk (`0x802DCD74` is five `stw` plus
///   `blr`), so `r3`/`r4` are still `param_1`/`param_2`; the body therefore
///   uses `this` and `other` directly.
/// - observed: the selection is `r31 = 1` when `CR0[EQ]` is clear, and
///   `cror cr0[EQ],cr0[GT],cr0[EQ]` sets it for `height >= X`; the flag is
///   therefore `height < X` **or `height` is unordered**, the value Ghidra
///   prints for `uVar11`.  `fcmpo` leaves both `GT` and `EQ` clear for a NaN
///   operand, so the console answers `1` there; the Rust form is
///   `!(height >= X)` rather than `height < X` (wave 227).
///
/// # Arguments
/// - `this`: actor whose frame table at `+0x510` is queried.
/// - `other`: object whose `+0x90/+0x94` pair positions the effect and whose
///   `+0x510` kind selects the `0x80065B80` mode.
/// - `event`: event record; its `+0x04` word is the actor pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two effect submissions, one `+0x6C` virtual query, one counter increment and
/// ten stores at `this + 0x414..+0x432`.
///
/// # Safety
/// `event + 4` must hold a live actor; `this + 0x510` must be a frame table;
/// `other` must be readable through `+0x510`.
///
/// # Confidence
/// medium - all offsets, calls and guards are literal; the record semantics are
/// `// unknown:`, the two `r2` floats are re-read, and the frame id is stored
/// verbatim even when `0x8009F710` returns `-1`.
pub unsafe fn d_en_hit_callback_yoshi_fire(this: usize, other: usize, event: usize) -> u32 {
    let actor = DCc::at(event).owner() as usize;
    let flag = (!(DBaseActor::at(actor).speed().x() >= read_f32(F_HEIGHT_6D88_D))) as u32;
    let mut position = crate::platform::GuestLocal::at_frame(0x1C, [0u32; 3]);
    platform::call2(
        0x8006_CED0,
        position.as_mut_ptr() as u32,
        this as u32,
    );
    call5(
        0x8006_6630,
        read_u32(G_EMITTER_5940_D),
        position.as_mut_ptr() as u32,
        flag,
        1,
        0,
    );
    let vtable = read_u32(actor + DActor::OFFSET_VPTR) as usize;
    let name = platform::call1(ActUnk800a0550VtableView::at(vtable).unk_6c() as usize, actor as u32) as usize;
    let slot = read_u8(name);
    let mut point = crate::platform::GuestLocal::at_frame(0x10, [0u32; 3]);
    point[0] = ActUnk800a0550OtherArr::at(other).unk_90();
    point[1] = ActUnk800a0550OtherArr::at(other).unk_94();
    point[2] = read_u32(F_POINT_Z_6DA0_D);
    platform::call2(0x8009_54D0, this as u32, point.as_mut_ptr() as u32);
    let mode = (DEn::at(this).unk_510() == 2) as u32;
    platform::call3(
        0x8006_5B80,
        actor as u32,
        DActor::at(actor).unk_134(),
        mode,
    );
    let mut counter = DActor::at(actor).unk_134().wrapping_add(1);
    if counter as i32 >= 8 {
        counter = 8;
    }
    DActor::at(actor).set_unk_134(counter);
    let frame = platform::call2(0x8009_F710, (this + 0x510) as u32, counter);
    DEn::at(this as usize).set_death_pending(1);
    DEn::at(this as usize).set_death_speed_x(RecW84VariantTable::at(W84_VARIANT_TABLE).arr_0_x4(flag as usize));
    DEn::at(this as usize).set_death_speed_y(RecRecA802f0660D::at(REC_A_802F0660_D).unk_4());
    DEn::at(this as usize).set_death_fall_limit(RecRecA802f0660D::at(REC_A_802F0660_D).unk_8());
    DEn::at(this as usize).set_death_accel(RecRecA802f0660D::at(REC_A_802F0660_D).unk_c());
    DEn::at(this as usize).set_death_state(RecRecA802f0660D::at(REC_A_802F0660_D).unk_10());
    DEn::at(this as usize).set_death_unk_428(frame);
    DEn::at(this as usize).set_death_unk_42c(RecRecA802f0660D::at(REC_A_802F0660_D).unk_18());
    DEn::at(this as usize).set_death_variant(flag as u8);
    DEn::at(this as usize).set_death_killer_slot(slot);
    1
}

// ---------------------------------------------------------------------------
// 0x800A0A30
// ---------------------------------------------------------------------------

/// Re-binds the actor to its owning player and refreshes the `+0x394` slot.
///
/// # Original
/// - Ghidra: `FUN_800a0a30` at `0x800A0A30` (252 bytes)
/// - Symbol: `dEn_c::hitCallback_Ice(dCc_c*, dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/800a0a30_FUN_800a0a30.c`
/// - observed: the `+0x490` guard, the height test stored at `+0x480` (see
///   [`F_HEIGHT_6D88_D`]), the four-slot `0x8005F900` walk matching
///   `0x80162D00([player+0x2A78]) == this` and calling `0x8012E510`, the
///   `+0x6C` virtual slot byte sign-extended into `+0x4B4`, and the virtual
///   call at `[this+0x394] + 0x30` with `&DAT_80358004`; the constant `1`.
/// - observed: the raw words are `extsb r0,r0` after `lbz r0,0(r3)`, so
///   `+0x4B4` holds the sign-extended byte.
///
/// # Arguments
/// - `this`: actor; `+0x490` gates the whole body.
/// - `_arg`: never read (Ghidra's `param_2`).
/// - `event`: event record; its `+0x04` word is the actor pointer.
///
/// # Returns
/// `1`, always, even when the guard skips the body.
///
/// # Side effects
/// Up to four player lookups, one `0x8012E510` rebind, two virtual calls and
/// three direct stores.
///
/// # Safety
/// `this` must be readable at `+0x490`; when it is zero, `event + 4` must hold
/// a live actor and its vtable must be live at `+0x6C`.
///
/// # Confidence
/// high - the guard, the loop bound, the three calls and the `1` return are
/// literal; only the meaning of the `+0x480`/`+0x4B4` fields is inferred.
pub unsafe fn d_en_hit_callback_ice(this: usize, _arg: u32, event: usize) -> u32 {
    if DEn::at(this).unk_490() == 0 {
        let actor = DCc::at(event).owner() as usize;
        // observed: `cror 2,1,2` / `bc 4,2`: 1 unless `speed.x >= limit` (NaN gives 1).
        let high = !(DBaseActor::at(actor).speed().x() >= read_f32(F_HEIGHT_6D88_D));
        DEn::at(this).set_unk_480(high as u8);
        for slot in 0..4u32 {
            let player = platform::call1(0x8005_F900, slot) as usize;
            if player != 0
                && platform::call1(0x8016_2D00, DAcPy::at(player).unk_2a78()) == this as u32
            {
                platform::call2(0x8012_E510, player as u32, this as u32);
                break;
            }
        }
        let vtable = read_u32(actor + DActor::OFFSET_VPTR) as usize;
        let name = platform::call1(ActUnk800a0a30VtableView::at(vtable).unk_6c() as usize, actor as u32) as usize;
        DEn::at(this).set_unk_4b4((read_u8(name) as i8 as i32) as u32);
        let slot_vtable = ActUnk800a0a30ThisArr::at(this).unk_394() as usize;
        platform::call2(
            DEnCSlotVtable::at(slot_vtable).unk_30() as usize,
            (this + 0x394) as u32,
            DESC_80358004_D as u32,
        );
    }
    1
}

// ---------------------------------------------------------------------------
// 0x800A0C70
// ---------------------------------------------------------------------------

/// Publishes one of the two mode-specific effect records after sampling the
/// actor position.
///
/// # Original
/// - Ghidra: `FUN_800a0c70` at `0x800A0C70` (328 bytes)
/// - Symbol: `dEn_c::setDeathInfo_Quake(int)`
/// - Evidence: `work/ghidra/main-gb/export/800a0c70_FUN_800a0c70.c`
/// - observed: the two `fadds` pairs `(+0xAC + +0xD0)` / `(+0xB0 + +0xD4)`, the
///   mode-`0`/`1` branches around `0x800943D0` that pick `r2-0x6D78` or
///   `r2-0x6D74`, the `r13-0x5770` owner with `0x800A7C60`/`0x800A7C00`,
///   `0x8009F6F0` for the frame id, and the eight-word `0x802F06C0` copy into
///   `+0x414..+0x432`.
/// - observed: `0x800A7C00` takes one argument (`0x802F...` export shows
///   `FUN_800a7c00(int param_1)`); the `li r4,0` before the call is dead.
/// - observed: Ghidra's `unaff_GQR0`/`ldexpf` guards and the `dVar7` double are
///   artefacts of the `stfd f31`/`psq_st f31` save pair; the raw words load
///   plain `lfs`/`frsp` single-precision values.
///
/// # Arguments
/// - `this`: actor; `+0xAC..+0xB4` is the position, `+0xD0..+0xD8` the offset,
///   `+0x510` the frame table and `+0x348` the byte copied to `+0x430`.
/// - `mode`: `0` or `1` select a scale and resample the point; anything else
///   keeps the default scale.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One optional `0x800943D0`, two owner calls, one frame clamp and ten stores
/// at `this + 0x414..+0x432`.
///
/// # Safety
/// `this` must be readable through `+0xD8` and writable through `+0x432`; the
/// `r13-0x5770` owner must be initialised.
///
/// # Confidence
/// medium - every call, offset and the mode split are literal; the record's
/// field roles are `// unknown:` and the two `r2` scales are re-read.
pub unsafe fn d_en_set_death_info_quake(this: usize, mode: u32) {
    let mut point = crate::platform::GuestLocal::new( [
        DBaseActor::at(this as usize).pos().x() + DBaseActor::at(this as usize).center_offset().x(),
        DBaseActor::at(this as usize).pos().y() + DBaseActor::at(this as usize).center_offset().y(),
        read_f32(F_POINT_Z_6DA0_D),
    ]);
    let mut scale = read_f32(F_CAM_Z_6D78_D);
    if mode == 0 {
        platform::call1(0x8009_43D0, point.as_mut_ptr() as u32);
        scale = read_f32(F_CAM_Z_6D78_D);
    } else if mode == 1 {
        platform::call1(0x8009_43D0, point.as_mut_ptr() as u32);
        scale = read_f32(F_CAM_Z_6D74_D);
    }
    let owner = read_u32(G_CTRL_5770_D) as usize;
    platform::call3(
        0x800A_7C60,
        owner as u32,
        DActor::at(owner).cc().unk_c(),
        (this + 0xAC) as u32,
    );
    platform::call2(0x800A_7C00, owner as u32, 0);
    let frame = platform::call2(0x8009_F6F0, (this + 0x510) as u32, DActor::at(owner).cc().unk_c());
    DEn::at(this as usize).set_death_pending(1);
    DEn::at(this as usize).set_death_speed_x(read_f32(REC_B_802F06C0_D));
    DEn::at(this as usize).set_death_speed_y(scale);
    DEn::at(this as usize).set_death_fall_limit(RecRecB802f06c0D::at(REC_B_802F06C0_D).unk_8());
    DEn::at(this as usize).set_death_accel(RecRecB802f06c0D::at(REC_B_802F06C0_D).unk_c());
    DEn::at(this as usize).set_death_state(RecRecB802f06c0D::at(REC_B_802F06C0_D).unk_10());
    DEn::at(this as usize).set_death_unk_428(frame);
    DEn::at(this as usize).set_death_unk_42c(RecRecB802f06c0D::at(REC_B_802F06C0_D).unk_18());
    DEn::at(this as usize).set_death_variant(DActor::at(this as usize).facing());
    DEn::at(this as usize).set_death_killer_slot(RecRecB802f06c0D::at(REC_B_802F06C0_D).unk_1d());
}

// ---------------------------------------------------------------------------
// 0x800A12A0
// ---------------------------------------------------------------------------

/// Republishes the actor's variant record after a `0x484` sub-object update.
///
/// # Original
/// - Ghidra: `FUN_800a12a0` at `0x800A12A0` (208 bytes)
/// - Symbol: `dEn_c::setDeathInfo_IceBreak()`
/// - Evidence: `work/ghidra/main-gb/export/800a12a0_FUN_800a12a0.c`
/// - observed: `FUN_800a8170(param_1)` (whose body is
///   `0x800B8850(param_1 + 0x484)`), the `+0x459` variant byte, the
///   `r2-0x6ED0 + variant*4` table word stored at `+0x414`, the six `.rodata`
///   words `0x802F0784..0x802F0798` at `+0x418..+0x42C`, and the
///   `+0x432`/`+0x430`/`+0x431` bytes where `+0x431` is `+0x38D`.
///
/// # Arguments
/// - `this`: actor; `+0x459` is its variant, `+0x38D` its class byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x800A8170` call and ten stores at `this + 0x414..+0x432`.
///
/// # Safety
/// `this` must be readable at `+0x459`/`+0x38D` and writable through `+0x432`.
///
/// # Confidence
/// high - the eight loads, the table index and the ten stores are literal; only
/// the record's meaning is `// unknown:`.
pub unsafe fn d_en_set_death_info_ice_break(this: usize) {
    platform::call1(0x800A_8170, this as u32);
    let variant = DEn::at(this as usize).unk_459();
    DEn::at(this as usize).set_death_pending(1);
    DEn::at(this as usize).set_death_speed_x(read_f32(W84_VARIANT_TABLE + variant as usize * 4));
    DEn::at(this as usize).set_death_speed_y(RecRecC802f0780D::at(REC_C_802F0780_D).unk_4());
    DEn::at(this as usize).set_death_fall_limit(RecRecC802f0780D::at(REC_C_802F0780_D).unk_8());
    DEn::at(this as usize).set_death_accel(RecRecC802f0780D::at(REC_C_802F0780_D).unk_c());
    DEn::at(this as usize).set_death_state(RecRecC802f0780D::at(REC_C_802F0780_D).unk_10());
    DEn::at(this as usize).set_death_unk_428(RecRecC802f0780D::at(REC_C_802F0780_D).unk_14());
    DEn::at(this as usize).set_death_unk_42c(RecRecC802f0780D::at(REC_C_802F0780_D).unk_18());
    DEn::at(this as usize).set_death_variant(variant);
    DEn::at(this as usize).set_death_killer_slot((DActor::at(this as usize).owner_player() as u8));
}

// ---------------------------------------------------------------------------
// 0x800A0FB0
// ---------------------------------------------------------------------------

/// Republishes the variant record of `this` from the second actor `other`.
///
/// The record is the `+0x414..+0x432` block that [`d_en_block_hit_init`] also fills:
/// seven words at `+0x414..+0x42C` from the `.data` record [`W223_RECORD_E`],
/// then three bytes. `+0x432` is the "record valid" latch (`1`), `+0x430` is the
/// direction bit `(this->+0xAC + this->+0xD0) < (other->+0xAC + other->+0xD0)`
/// computed by `0x80064A30`, and `+0x431` is the first byte of the name the
/// `other` object's `+0x6C` slot returns.
///
/// # Original
/// - Ghidra: `FUN_800a0fb0` at `0x800A0FB0` (252 bytes)
/// - Symbol: `dEn_c::setDeathInfo_YoshiFumi(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/800a0fb0_FUN_800a0fb0.c`
/// - observed: `FUN_80064a30(this.ac + this.d0, other.ac + other.d0)`, the
///   `(**(code **)(*(int *)(param_2 + 0x60) + 0x6c))(param_2)` call whose
///   result is dereferenced for `+0x431`, the eight `0x802F0720` word stores
///   and `*(undefined1 *)(param_1 + 0x432) = 1;`.
///
/// # Arguments
/// - `this`: actor receiving the record; `+0x60` is not used, `+0xAC`/`+0xD0`
///   are the compared floats and `+0x104` is not read.
/// - `other`: actor supplying the name byte; `+0x60` is its vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x414..+0x432` of `this` and calls two virtual getters.
///
/// # Safety
/// Both objects must be readable at the offsets used and `other`'s `+0x6C`
/// slot must return a readable pointer.
///
/// # Confidence
/// high - every store, the compare and the two calls are literal; the bytes are
/// named after the identical `+0x432`/`+0x430`/`+0x431` triple of
/// [`d_en_block_hit_init`].
pub unsafe fn d_en_set_death_info_yoshi_fumi(this: usize, other: usize) {
    let nearer = fcmp_less_e(
        DBaseActor::at(this as usize).pos().x() + DBaseActor::at(this as usize).center_offset().x(),
        DBaseActor::at(other).pos().x() + DBaseActor::at(other).center_offset().x(),
    ) as u8;
    let vtable = read_u32(other + DActor::OFFSET_VPTR) as usize;
    let name = platform::call1(ActUnk800a0fb0VtableView::at(vtable).unk_6c() as usize, other as u32) as usize;
    let slot = read_u8(name);
    DEn::at(this as usize).set_death_pending(1);
    DEn::at(this as usize).set_death_speed_x(read_f32(W223_RECORD_E));
    DEn::at(this as usize).set_death_speed_y(RecW223RecordE::at(W223_RECORD_E).unk_4());
    DEn::at(this as usize).set_death_fall_limit(RecW223RecordE::at(W223_RECORD_E).unk_8());
    DEn::at(this as usize).set_death_accel(RecW223RecordE::at(W223_RECORD_E).unk_c());
    DEn::at(this as usize).set_death_state(RecW223RecordE::at(W223_RECORD_E).unk_10());
    DEn::at(this as usize).set_death_unk_428(RecW223RecordE::at(W223_RECORD_E).unk_14());
    DEn::at(this as usize).set_death_unk_42c(RecW223RecordE::at(W223_RECORD_E).unk_18());
    DEn::at(this as usize).set_death_variant(nearer);
    DEn::at(this as usize).set_death_killer_slot(slot);
}

// ---------------------------------------------------------------------------
// 0x800A1370
// ---------------------------------------------------------------------------

/// Initialises one actor of this family: installs the shared sub-object, then
/// seeds the seven-word parameter block.
///
/// The order is fixed by the original: the `+0x484` sub-object is rebuilt
/// first, a random variant byte is drawn from the PRNG, the actor's summed
/// translation is pushed to the notice manager as a `kind = 1`, `slot = 0`
/// notice, and only then are `+0x414..+0x42C` overwritten with the constant
/// block. The block is the class default: four zero floats (`+0x414`,
/// `+0x418`, `+0x41C`, `+0x420` - the four values the per-frame step consumes),
/// a data pointer at `+0x424` and two `-1` words at `+0x428`/`+0x42C`. The
/// final two bytes snapshot the spawn parameters `+0x459`/`+0x38D` into
/// `+0x430`/`+0x431`, which the step function restores from on reset.
///
/// # Original
/// - Ghidra: `FUN_800a1370` at `0x800A1370` (244 bytes)
/// - Symbol: `dEn_c::setDeathInfo_IceVanish()`
/// - Evidence: `work/ghidra/main-gb/export/800a1370_FUN_800a1370.c`
/// - observed: `FUN_800a8170();`, `uVar8 = FUN_800b2ee0(2);`,
///   `FUN_8006ced0(auStack_38,param_1);`,
///   `FUN_80066630(*(undefined4 *)(unaff_r13 + -0x5940),auStack_38,uVar8,1,0);`,
///   `*(undefined1 *)(param_1 + 0x432) = 1;`, the seven `+0x414..+0x42C`
///   stores, `*(undefined1 *)(param_1 + 0x430) = *(undefined1 *)(param_1 + 0x459);`
///   and `*(undefined1 *)(param_1 + 0x431) = *(undefined1 *)(param_1 + 0x38d);`.
/// - extent: prologue `stwu r1,-0x40` at `0x800A1370` through `bclr` at
///   `0x800A1460` = 244 bytes, exactly the `functions.tsv` size. The frame
///   also holds four dead stores at `+0x28..+0x35` (`0x800A1440..0x800A1454`)
///   that are never read; they are compiler spill residue and are not modelled.
///
/// # Arguments
/// - `this`: actor object; the write window is `+0x38D..+0x459`.
///
/// # Side effects
/// One virtual-free call chain into the notice manager plus nine field writes.
///
/// # Safety
/// `this` must be a live actor of this class (at least `0x45A` bytes) and the
/// `r13-0x5940` notice manager must be initialised.
///
/// # Confidence
/// high - the seven-word block, the byte swaps and the notice arguments are all
/// literal; only the dead spill stores are omitted.
pub unsafe fn d_en_set_death_info_ice_vanish(this: usize) {
    platform::call1(FN_800A8170_F, this as u32);
    let variant = platform::call1(FN_800B2EE0_F, 2) as u8;
    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
    platform::call2(
        FN_8006CED0_F,
        position.as_mut_ptr() as u32,
        this as u32,
    );
    platform::call5(
        FN_80066630_F,
        read_u32(W223_G_NOTICE_MANAGER),
        position.as_mut_ptr() as u32,
        variant as u32,
        1,
        0,
    );
    DEn::at(this as usize).set_death_pending(1);
    for index in 0..7usize {
        ActUnk800a1370ThisArr::at(this).set_arr_414_x4(index, RecW223Block802f07a0::at(W223_BLOCK_802F07A0).arr_0_x4(index));
    }
    DEn::at(this as usize).set_death_variant(DEn::at(this as usize).unk_459());
    DEn::at(this as usize).set_death_killer_slot((DActor::at(this as usize).owner_player() as u8));
}

// ---------------------------------------------------------------------------
// 0x800A16A0
// ---------------------------------------------------------------------------

/// The shared per-frame step: bind the actor to its player slot, run the state
/// slot, then reset the derived motion fields from the parameter block.
///
/// The first loop tries the four player slots through `0x8005F900`; a slot
/// matches when the owner returned by `0x80162D00` for `[player+0x2A78]` is
/// this actor, in which case `0x8012E510` re-parents the actor before the loop
/// is left. Whether or not a slot matched, control joins at the same label and
/// calls virtual slot `0x98` of the `+0x60` vtable with `this`.
///
/// The tail is a fixed reset: `+0x274` and `+0x45C` are zeroed, `+0xE8`/`+0xEC`
/// take the two `+0x414`/`+0x418` floats, `+0xF0`/`+0xF4`/`+0xFC`/`+0x11C`
/// take the zero constant, `+0xF8` takes `+0x41C` and `+0x114` takes `+0x420`.
/// `+0x459` is restored from `+0x430` (the spawn snapshot written by
/// [`d_en_set_death_info_ice_vanish`]). The `+0x102` halfword is then re-seeded from the two-entry
/// table at `W223_ANGLE_SEEDS`, selected by the flag computed from the *old*
/// `+0x102` sign (negative → `+0x348 = 1` → seed `0xE000`, else `0` → `0x2000`).
/// Finally a negative `+0x428` (the block's `-1`) suppresses both effect
/// spawns; otherwise parameter `+0x431` below `4` spawns the
/// `W92_F_SAMPLE_X`/`W69_F_SAMPLE_Y` effect and parameter `0x32` spawns the
/// zero/`24.0` one. `+0xB4` ends at `-384.0` when `+0x391 == 1`, else `4500.0`.
///
/// # Original
/// - Ghidra: `FUN_800a16a0` at `0x800A16A0` (380 bytes)
/// - Symbol: `dEn_c::initializeState_DieFall()`
/// - Evidence: `work/ghidra/main-gb/export/800a16a0_FUN_800a16a0.c`
/// - observed: `iVar2 = FUN_8005f900(iVar4)`,
///   `iVar3 = FUN_80162d00(*(undefined4 *)(iVar2 + 0x2a78))`, `iVar3 != param_1`,
///   `(**(code **)(*(int *)(param_1 + 0x60) + 0x98))(param_1)`, the
///   `+0x274/+0xE8../+0x11C` store run, `if (*(short *)(param_1 + 0x102) < 0)`,
///   `*(undefined2 *)(param_1 + 0x102) = *(undefined2 *)(&DAT_8042c1a4 + (uint)*(byte *)(param_1 + 0x348) * 2);`,
///   `if (-1 < *(int *)(param_1 + 0x428))` and the two spawner calls.
/// - extent: `stwu r1,-0x20` at `0x800A16A0` through `bclr` at `0x800A1818` =
///   380 bytes, exactly the `functions.tsv` size.
/// - correction: the export prints `*(undefined4 *)(param_1 + 0x274) = 0;`
///   and `*(undefined1 *)(param_1 + 0x45c) = 0;`, which the listing confirms
///   (`li r3,0` at `0x800A1718` is never overwritten in the GPR file; the
///   `lfs` at `0x800A172C` writes `f3`, not `r3`).
///
/// # Arguments
/// - `this`: actor object; `+0x60` is its state vtable.
///
/// # Side effects
/// At most one re-parent call, one virtual call, two effect spawns and
/// seventeen field writes.
///
/// # Safety
/// `this` must be a live actor of this class and the four player objects, if
/// present, readable at `+0x2A78`.
///
/// # Confidence
/// high - every constant, slot number and store offset is literal; the two
/// effect calls are the documented `(f1,f2,r3,r4)` shape of `0x800E20A0`.
pub unsafe fn d_en_initialize_state_die_fall(this: usize) {
    for slot in 0..4u32 {
        let player = platform::call1(W101_PLAYER_AT, slot);
        if player != 0 {
            let owner = platform::call1(FN_80162D00_F, DAcPy::at(player as usize).unk_2a78());
            if owner == this as u32 {
                platform::call2(FN_8012E510_F, player, this as u32);
                break;
            }
        }
    }
    let vtable = read_u32(this + crate::game::layouts::FBase::OFFSET_VPTR) as usize;
    platform::call1(ActUnk800a16a0VtableView::at(vtable).unk_98() as usize, this as u32);
    DActor::at(this).bc().set_unk_88(0);
    DBaseActor::at(this as usize).speed().set_x(DEn::at(this as usize).death_speed_x());
    DBaseActor::at(this as usize).speed().set_y(DEn::at(this as usize).death_speed_y());
    let zero = read_f32(W223_F_ZERO_B);
    DBaseActor::at(this as usize).speed().set_z(zero);
    DBaseActor::at(this as usize).speed_target().set_x(zero);
    DBaseActor::at(this as usize).speed_target().set_y(DEn::at(this as usize).death_fall_limit());
    DBaseActor::at(this as usize).speed_target().set_z(zero);
    DEn::at(this as usize).set_unk_45c(false);
    DEn::at(this as usize).set_unk_459(DEn::at(this as usize).death_variant());
    DBaseActor::at(this as usize).set_accel(zero);
    DBaseActor::at(this as usize).set_gravity(DEn::at(this as usize).death_accel());
    if ((DBaseActor::at(this as usize).angle().y() as u16) as i16) < 0 {
        DActor::at(this as usize).set_facing(1);
    } else {
        DActor::at(this as usize).set_facing(0);
    }
    let seed_index = DActor::at(this as usize).facing() as usize;
    DBaseActor::at(this as usize).angle().set_y((read_u16(W223_ANGLE_SEEDS + seed_index * 2)) as i16);
    let score = DEn::at(this as usize).death_unk_428();
    if (score as i32) >= 0 {
        let kind = DEn::at(this as usize).death_killer_slot();
        // observed 0x800A1780/0x800A179C: `r5` keeps `+0x428` and `r6` the `extsb` of
        // `+0x431` into both calls; `0x800E20A0` indexes with `r5` and keeps `r6`,
        // `0x800E2340` (under `0x800E23C0`) tests `r5`.
        let killer = (kind as i8) as i32 as u32;
        if kind < 4 {
            let f = crate::platform::guest_fn!(FN_800E20A0_F, fn(f64, f64, u32, u32, u32, u32));
            f(
                read_f32(W92_F_SAMPLE_X) as f64,
                read_f32(W69_F_SAMPLE_Y) as f64,
                read_u32(W69_G_NOTICE_OWNER),
                this as u32,
                score,
                killer,
            );
        } else if kind == 0x32 {
            let f = crate::platform::guest_fn!(FN_800E23C0_F, fn(f64, f64, u32, u32, u32, u32));
            f(
                read_f32(W223_F_ZERO_B) as f64,
                read_f32(W223_F_24) as f64,
                read_u32(W69_G_NOTICE_OWNER),
                this as u32,
                score,
                killer,
            );
        }
    }
    if ActUnk800a16a0ThisArr::at(this).unk_391() == 1 {
        DBaseActor::at(this as usize).pos().set_z(read_f32(W223_F_M384));
    } else {
        DBaseActor::at(this as usize).pos().set_z(read_f32(W223_F_4500));
    }
}

// ---------------------------------------------------------------------------
// 0x800A2750
// ---------------------------------------------------------------------------

/// Compares the last `:` component of two names.
///
/// `param_2` is cut back to the character after its last `:`, the object's
/// virtual slot `0x20` (through the vtable at `+0x00`, not `+0x60`) supplies
/// the object's own name, and that name is cut the same way before the two
/// tails are handed to `strcmp`. A `NULL` from `strrchr` is *not* guarded: the
/// original adds one to it unconditionally (`0x800A27A4`), so a name without a
/// colon compares the literal address `1`. The result is the `strcmp` verdict
/// inverted: `true` means "same suffix".
///
/// # Original
/// - Ghidra: `FUN_800a2750` at `0x800A2750` (136 bytes)
/// - Symbol: `sFStateID_c<dEn_c>::isSameName(const char*) const`
/// - Evidence: `work/ghidra/main-gb/export/800a2750_FUN_800a2750.c`
/// - observed: `iVar1 = FUN_802e1c40(param_2,0x3a);` / `param_2 = iVar1 + 1;`,
///   `uVar2 = (**(code **)(*param_1 + 0x20))(param_1);`,
///   `iVar1 = FUN_802e1c40(uVar2,0x3a);`,
///   `iVar1 = FUN_802e1ab4(iVar1 + 1,param_2);` and `return iVar1 == 0;`.
/// - extent: `stwu r1,-0x10` at `0x800A2750` through `bclr` at `0x800A27D4` =
///   136 bytes, exactly the `functions.tsv` size.
///
/// # Arguments
/// - `this`: object whose vtable is at `+0x00`.
/// - `name`: NUL-terminated name string.
///
/// # Returns
/// `true` when the two `:`-separated tails are equal.
///
/// # Safety
/// Both strings must be NUL-terminated and `this` must have a live vtable with
/// a name getter in slot `0x20`.
///
/// # Confidence
/// high - the two `strrchr` calls, the unguarded `+1` and the `strcmp` are all
/// literal.
pub unsafe fn s_f_state_id_d_en_is_same_name(this: usize, name: usize) -> bool {
    let colon = platform::call2(FN_802E1C40_F, name as u32, 0x3A);
    let mut tail = name as u32;
    if colon != 0 {
        tail = colon + 1;
    }
    let vtable = read_u32(this) as usize;
    let own_name = platform::call1(ActUnk800a2750VtableView::at(vtable).unk_20() as usize, this as u32);
    let own_colon = platform::call2(FN_802E1C40_F, own_name, 0x3A);
    platform::call2(FN_802E1AB4_F, own_colon.wrapping_add(1), tail) == 0
}

// ---------------------------------------------------------------------------
// 0x800A8170
// ---------------------------------------------------------------------------

/// Tail-forwards `this + 0x484` into `0x800B8850`.
///
/// The original has no frame at all: `addi r3,r3,0x484` followed by
/// `b 0x800B8850`, so whatever the callee leaves in `r3` is this function's
/// result.
///
/// # Original
/// - Ghidra: `FUN_800a8170` at `0x800A8170` (8 bytes)
/// - Symbol: `dEn_c::killIce()`
/// - Evidence: `work/ghidra/main-gb/export/800a8170_FUN_800a8170.c`
/// - observed: `addi r3,r3,1156; b 0x800b8850` (`1156` = `0x484`)
///
/// # Arguments
/// - `this`: the actor whose `+0x484` sub-object is destroyed.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this + 0x484` must be a live sub-object of the shape `0x800B8850`
/// expects.
///
/// # Confidence
/// high - the whole body is the address adjustment and the tail branch.
pub unsafe fn d_en_kill_ice(this: usize) -> u32 {
    platform::call1(FN_800B8850_A224, (this + 0x484) as u32)
}
