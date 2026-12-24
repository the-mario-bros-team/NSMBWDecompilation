//! `daEnGreenCoin_c`: 10 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a6ba60TypePtr};
use crate::game::layouts::{DBgParameter};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor, DEn};
use crate::game::layouts::{DaEnGreenCoin};
use crate::game::layouts::{DaEnGreenCoinDestination, Unk80429D40, Unk80429F10};
use crate::game::layouts::{FBase};
use crate::game::layouts::{DaEnGreenCoinOwner, DaEnGreenCoinTarget};


/// Spawns the balloon's burst effect.
///
/// When `+0x628` is non-zero, builds a position eight units above the actor,
/// spawns `Wm_en_burst_ss`, emits effect `0x244`, sets `+0x124` to `1` and
/// switches the actor to the state record `0x80B727B0` through vtable slot
/// `+0xD4`.
///
/// # Original
/// - Ghidra: `FUN_80a6c2f0` at `0x80A6C2F0` (204 bytes)
/// - Symbol: `daEnGreenCoin_c::executeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6c2f0_FUN_80a6c2f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - balloon actor that is bursting.
///
/// # Side effects
/// Spawns effect objects, sets `+0x124`, and changes the actor state.
///
/// # Safety
/// `actor` must be live and its vtable slot `+0xD4` valid.
///
/// # Confidence
/// high - the guard, vector, effect ids and state record are explicit.
pub unsafe fn execute_state_wait_80a6c2f0(actor: usize) {
    if DaEnGreenCoin::at(actor).unk_628() != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let base = position.as_mut_ptr() as usize;
        platform::write_u32(base, crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits());
        write_f32(base + 4, crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + read_f32(crate::platform::rel(DAT_80B2D880)));
        platform::write_u32(base + 8, platform::read_u32(crate::platform::rel(DAT_80B2D8A8)));
        call5(
            FN_8016C890,
            crate::platform::rel(DAT_80B4A100) as u32,
            0,
            position.as_ptr() as usize as u32,
            0,
            0,
        );
        let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            FN_8006A4B0,
            out.as_mut_ptr() as usize as u32,
            position.as_ptr() as usize as u32,
        );
        call4(
            FN_80198C30,
            platform::read_u32(DAT_80429D60),
            0x244,
            out.as_ptr() as usize as u32,
            0,
        );
        crate::game::layouts::DBaseActor::at(actor as usize).set_draw_enabled(true);
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            crate::platform::rel(DAT_80B727B0) as u32,
        );
    }
}

/// Advances the balloon after the green-coin handler.
///
/// Calls [`collect_green_coin_80a6be90`] and, when global byte flag `0x80429CFA` bit 3 is
/// clear, advances the three holders at `+0x544`, `+0x5BC` and `+0x5E8`
/// through their vtable slots `+0x1C` and `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_80a6c3e0` at `0x80A6C3E0` (120 bytes)
/// - Symbol: `daEnGreenCoin_c::executeState_Move()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6c3e0_FUN_80a6c3e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - balloon actor.
///
/// # Side effects
/// Runs the coin handler and up to three holder advances.
///
/// # Safety
/// `actor` must be live and all three holder vtables valid.
///
/// # Confidence
/// high - the flag test and all three vtable slots are explicit.
pub unsafe fn execute_state_move_80a6c3e0(actor: usize) {
    call1(crate::platform::rel(DAT_80A6BE90), actor as u32);
    if platform::read_u8(DAT_80429CFA) & 8 == 0 {
        let vtable = DaEnGreenCoin::at(actor).unk_544() as usize;
        call1(
            platform::read_u32(vtable + 0x1C) as usize,
            (actor + DaEnGreenCoin::OFFSET_UNK_544) as u32,
        );
        let vtable = DaEnGreenCoin::at(actor).unk_5bc() as usize;
        call1(
            platform::read_u32(vtable + 0x14) as usize,
            (actor + DaEnGreenCoin::OFFSET_UNK_5BC) as u32,
        );
        let vtable = DaEnGreenCoin::at(actor).unk_5e8() as usize;
        call1(
            platform::read_u32(vtable + 0x14) as usize,
            (actor + DaEnGreenCoin::OFFSET_UNK_5E8) as u32,
        );
    }
}


// ===========================================================================
// 15. Wave 13: the `daEnGuraRock_c` / `daEnGuraYuka_c` lift block
// ===========================================================================
//
// Address range: `0x80A6C810..0x80A6E680` (4,236 bytes across 27 functions).
//
// The two `StateID` tables registered by wave 3 bracket this run:
//
// * `0x80A6D180` - `daEnGuraRock_c` with `Wait`, `Fall` and `Still`, all
//   sharing callback `0x80A6D400`;
// * `0x80A6E240` - `daEnGuraYuka_c` with a single `Wait` state and callback
//   `0x80A6E350`.
//
// The asset strings make the owners explicit:
//
// * `g3d/lift_guraIwa.brres` + `lift_guraIwa` / `lift_guraIwa_ziku` for the
//   `0x488`-byte actor built at `0x80A6C840`;
// * `g3d/lift_guraYuka.brres` + `lift_guraYuka` / `lift_guraYuka_A` /
//   `lift_guraYuka_B` for the `0x4A0`-byte actor built at `0x80A6D580`;
// * `g3d/guru.brres` + `guru` / `rotate` for the `0x5D8`-byte actor built at
//   `0x80A6E4D0`. That last actor shares the `+0x524/+0x540/+0x544/+0x584`
//   holder layout used by the `bakubaku` block, but has no `StateID` table in
//   this export, so its role is only inferred from the model name.
//
// Layout shared by the two lift actors (offsets confirmed by both
// constructors and both update handlers):
//
// | Offset | Meaning |
// |---|---|
// | `+0x060` | class vtable |
// | `+0x0AC/+0x0B0/+0x0B4` | world position |
// | `+0x100/+0x102/+0x104` | yaw / pitch / roll (signed 16-bit angles) |
// | `+0x3D4` | embedded model holder (0x20-byte stride) |
// | `+0x3F0` | loaded model handle |
// | `+0x3F4/+0x400` | two animation holders |
// | `+0x40C` | auxiliary sub-object released by the destructor |
// | `+0x41C` | head of the neighbour list sampled by `gura_yuka_accumulate_listed_actors_into_roll_and_spring_80a6d950` |
// | `+0x46C/+0x46E` | detected-lift latch / yaw reference |
// | `+0x480` | rest height (world Y) |
// | `+0x484/+0x488/+0x48C` | spring offset / speed / acceleration |
// | `+0x490/+0x492/+0x494/+0x496` | tilt angle / limit / roll feedback / wobble |
// | `+0x485/+0x486` | contact latch / accumulated turn bias |
// | `+0x498` | bitmask snapshot returned by `gura_yuka_accumulate_listed_actors_into_roll_and_spring_80a6d950` |
//
// The "lift" reading is inferred from the archive names and from the height
// sampling calls `0x80075270` / `0x801C0BD0`; the gameplay meaning of each
// numeric field is not named by the export.

/// Forwards one state object's destructor through the unresolved indirect
/// jump stub `0x802DCBFC`.
///
/// The same 48-byte pattern appears five times in this block
/// (`0x80A6C810`, `0x80A6D520`, `0x80A6D550`, `0x80A6E470`, `0x80A6E4A0`).
/// `interface_call` models the hidden-`r12` this-adjustment from the
/// `addi r12,r5,K` offset in the body.
///
/// # Original
/// - Ghidra: `FUN_80a6c810` at `0x80A6C810` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6c810_FUN_80a6c810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_24_80a6c810(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Allocates and constructs the `kinopio_balloon` actor.
///
/// Allocates `0x630` bytes, installs the class table `0x80B4A110`, then
/// initialises the model holder at `+0x524`, the single holder at `+0x544`,
/// the animation holder at `+0x584`, and the two animation holders at
/// `+0x5C8`/`+0x5F4`. The class label comes from the model bound by
/// [`bind_balloon_model_80a6c0e0`].
///
/// # Original
/// - Ghidra: `FUN_80a6ba60` at `0x80A6BA60` (228 bytes)
/// - Symbol: `daEnGreenCoin_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6ba60_FUN_80a6ba60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or zero when allocation fails.
///
/// # Side effects
/// Allocates heap memory and initialises every embedded holder in place.
///
/// # Safety
/// The allocator, base constructor and holder constructors must be live.
///
/// # Confidence
/// high - the allocation size, every store and the class table are explicit.
pub unsafe fn class_init_80a6ba60() -> usize {
    let actor = call1(FN_801628C0, 0x630) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(DAT_80B4A110) as u32);
        call1(FN_80069020, (actor + 0x524) as u32);
        DaEnGreenCoin::at(actor).set_unk_540(0);
        call1(FN_80169CD0, (actor + DaEnGreenCoin::OFFSET_UNK_544) as u32);
        call1(FN_80168D10, (actor + DaEnGreenCoin::OFFSET_UNK_584) as u32);
        DaEnGreenCoin::at(actor).set_unk_584(crate::platform::rel(DAT_80B330E0) as u32);
        DaEnGreenCoin::at(actor).set_unk_5bc(DAT_803295D8 as u32);
        DaEnGreenCoin::at(actor).set_unk_5c0(0);
        DaEnGreenCoin::at(actor).set_unk_5c4(0);
        call1(FN_8016A5E0, (actor + 0x5C8) as u32);
        DaEnGreenCoin::at(actor).set_unk_5bc(DAT_80329548 as u32);
        DaEnGreenCoin::at(actor).set_unk_5e4(0);
        DaEnGreenCoin::at(actor).set_unk_5e8(DAT_803295D8 as u32);
        DaEnGreenCoin::at(actor).set_unk_5ec(0);
        DaEnGreenCoin::at(actor).set_unk_5f0(0);
        call1(FN_8016A5E0, (actor + 0x5F4) as u32);
        DaEnGreenCoin::at(actor).set_unk_5e8(DAT_80329518 as u32);
        DaEnGreenCoin::at(actor).set_unk_610(0);
    }
    actor
}

/// Places the balloon model from the actor position and Euler angles.
///
/// Copies the position at `+0xAC..+0xB4` and the three `s16` angles at
/// `+0x100..+0x104`, rotates the position by those angles through
/// `0x80064AF0`, projects it with `0x801C0BD0` (adding `8.0` to y), and writes
/// the three angles into the matrix at `+0x7C`. It then copies the position
/// block at `+0x464..+0x46C` into the holder at `+0x544`.
///
/// # Original
/// - Ghidra: `FUN_80a6bd30` at `0x80A6BD30` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6bd30_FUN_80a6bd30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - balloon actor whose model is placed.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and the holder at `+0x544`.
///
/// # Safety
/// `actor` must be a live balloon actor.
///
/// # Confidence
/// medium - the offsets and call order are explicit; the three-double ABI of
/// `0x801C0BD0` is inferred from the cast shape in the export.
pub unsafe fn place_balloon_model_80a6bd30(actor: usize) {
    let mut vector = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = vector.as_mut_ptr() as usize;
    write_f32(base, DBaseActor::at(actor).pos().x());
    write_f32(base + 4, DBaseActor::at(actor).pos().y());
    write_f32(base + 8, DBaseActor::at(actor).pos().z());

    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    angles[0] = DBaseActor::at(actor).angle().x() as u16;
    angles[1] = DBaseActor::at(actor).angle().y() as u16;
    angles[2] = DBaseActor::at(actor).angle().z() as u16;
    call3(
        FN_80064AF0,
        base as u32,
        angles.as_ptr() as usize as u32,
        1,
    );
    call4_f64_f64_f64(
        FN_801C0BD0,
        read_f32(base) as f64,
        (read_f32(crate::platform::rel(DAT_80B2D880)) + read_f32(base + 4)) as f64,
        read_f32(base + 8) as f64,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle = crate::platform::GuestLocal::new( [0u16; 1]);
    angle[0] = angles[1];
    call2(
        FN_8016EDD0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        angle.as_ptr() as usize as u32,
    );
    angle[0] = angles[0];
    call2(
        FN_8016ECB0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        angle.as_ptr() as usize as u32,
    );
    angle[0] = angles[2];
    call2(
        FN_8016EEF0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        angle.as_ptr() as usize as u32,
    );
    call2(FN_8016A170, (actor + DaEnGreenCoin::OFFSET_UNK_544) as u32, (actor + DBaseActor::OFFSET_MATRIX) as u32);

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let position_base = position.as_mut_ptr() as usize;
    platform::write_u32(position_base, DEn::at(actor).boyo_scale().x().to_bits());
    platform::write_u32(position_base + 4, DEn::at(actor).boyo_scale().y().to_bits());
    platform::write_u32(position_base + 8, DEn::at(actor).boyo_scale().z().to_bits());
    call2(
        FN_8016A150,
        (actor + DaEnGreenCoin::OFFSET_UNK_544) as u32,
        position.as_ptr() as usize as u32,
    );
    call2(FN_8016A1A0, (actor + DaEnGreenCoin::OFFSET_UNK_544) as u32, 0);
}

/// Copies the player type byte into the balloon's `+0x622` field.
///
/// The contact callback reads the second word of `target`, checks its
/// `+0x38C` state byte for `1` or `2`, and then copies the first byte returned
/// by that object's vtable slot `+0x6C` into the object at `owner + 4`,
/// offset `+0x622`.
///
/// # Original
/// - Ghidra: `FUN_80a6be30` at `0x80A6BE30` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6be30_FUN_80a6be30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - balloon actor wrapper; its `+4` word is the destination actor.
/// * `target` - contact event; its `+4` word is the player actor.
///
/// # Side effects
/// Writes one type byte at destination `+0x622`.
///
/// # Safety
/// Both wrapper words and the player vtable must be live.
///
/// # Confidence
/// medium - the copy is explicit; the wrapper/event roles are inferred from
/// the two indirections.
pub unsafe fn copy_balloon_player_type_80a6be30(owner: usize, target: usize) {
    let other = DaEnGreenCoinTarget::at(target).unk_4() as usize;
    let state = DActor::at(other).kind();
    if state == 1 || state == 2 {
        let destination = DaEnGreenCoinOwner::at(owner).unk_4() as usize;
        let vtable = platform::read_u32(other + DBase::OFFSET_VPTR) as usize;
        let type_ptr = call1(
            platform::read_u32(vtable + 0x6C) as usize,
            other as u32,
        ) as usize;
        DaEnGreenCoinDestination::at(destination).set_unk_622(ActUnk80a6ba60TypePtr::at(type_ptr).unk_0());
    }
}

/// Green-coin sparkle and collection handler for the balloon.
///
/// When `+0x622` is `-1` the handler returns `0`. Otherwise it advances the
/// global counter at `0x80429F10 + 0x134`, derives the 1-based sparkle slot
/// `1..8`, offsets the position by `24.0` in y, applies the frame/facing pair
/// through `0x800B34D0`, retires the actor with `0x80162510`, then:
///
/// * slot `8` spawns effect `0x24C` and, when the event manager accepts it,
///   effect `0x1A5` at the scene position;
/// * slots `1..7` spawn one of the lazily-initialised sounds `0x245..0x24B`
///   through `0x80198C30`.
///
/// # Original
/// - Ghidra: `FUN_80a6be90` at `0x80A6BE90` (588 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6be90_FUN_80a6be90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - balloon actor holding the collected coin.
///
/// # Returns
/// `1` when the effect ran, `0` when `+0x622` is `-1`.
///
/// # Side effects
/// Advances the global counter, spawns effects, retires the actor and
/// lazily fills the `0x80B727E0` sound table.
///
/// # Safety
/// The actor, scene, event and effect managers must be live.
///
/// # Confidence
/// high - every branch, table entry and call is explicit; the counter's role
/// as a slot index is inferred from the clamp to `8`.
pub unsafe fn collect_green_coin_80a6be90(actor: usize) -> u32 {
    if DaEnGreenCoin::at(actor).unk_622() == -1 {
        return 0;
    }

    let counter_manager = platform::read_u32(DAT_80429F10) as usize;
    let counter = Unk80429F10::at(counter_manager).unk_134().wrapping_add(1);
    Unk80429F10::at(counter_manager).set_unk_134(counter);
    let mut sparkle = crate::platform::GuestLocal::new( [0u32; 3]);
    write_f32(sparkle.as_mut_ptr() as usize, DBaseActor::at(actor).pos().x());
    write_f32(sparkle.as_mut_ptr() as usize + 4, DBaseActor::at(actor).pos().y());
    platform::write_u32(
        sparkle.as_mut_ptr() as usize + 8,
        platform::read_u32(crate::platform::rel(DAT_80B2D8A8)),
    );
    call5(
        FN_8016C890,
        crate::platform::rel(DAT_80B4A0B4) as u32,
        0,
        sparkle.as_ptr() as usize as u32,
        0,
        0,
    );
    // Read again after the call, then stored and clamped (0x80A6BF0C).
    let mut slot = Unk80429F10::at(counter_manager).unk_134() as u16;
    DaEnGreenCoin::at(actor).set_unk_620(slot);
    if slot > 7 {
        slot = 8;
        DaEnGreenCoin::at(actor).set_unk_620(slot);
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    platform::write_u32(base, DBaseActor::at(actor).pos().x().to_bits());
    write_f32(base + 4, DBaseActor::at(actor).pos().y() + read_f32(crate::platform::rel(DAT_80B2D8AC)));
    platform::write_u32(base + 8, DBaseActor::at(actor).pos().z().to_bits());
    call3(
        FN_800B34D0,
        base as u32,
        platform::read_u32(crate::platform::rel(DAT_80B2D888) + (slot.wrapping_sub(1) as usize) * 4),
        DaEnGreenCoin::at(actor).unk_622() as i32 as u32,
    );
    call1(FN_80162510, actor as u32);

    // observed: the export re-reads +0x620 after the retire call.
    let slot = DaEnGreenCoin::at(actor).unk_620();
    let effect_manager = platform::read_u32(DAT_80429D60);
    if slot == 8 {
        let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            FN_8006A4B0,
            out.as_mut_ptr() as usize as u32,
            (actor + DBaseActor::OFFSET_POS) as u32,
        );
        call4(
            FN_80198C30,
            effect_manager,
            0x24C,
            out.as_ptr() as usize as u32,
            0,
        );
        let event_manager = platform::read_u32(DAT_80429D40) as usize;
        Unk80429D40::at(event_manager).set_unk_24(1);
        if call2(FN_80066A40, event_manager as u32, 2) != 0 {
            let scene = platform::read_u32(DAT_80429E00) as usize;
            let mut burst = crate::platform::GuestLocal::new( [0u32; 3]);
            burst[0] = DBgParameter::at(scene).unk_48().to_bits();
            burst[1] = DBgParameter::at(scene).unk_4c();
            burst[2] = platform::read_u32(crate::platform::rel(DAT_80B2D87C));
            let mut burst_out = crate::platform::GuestLocal::new( [0u32; 2]);
            call2(
                FN_8006A4B0,
                burst_out.as_mut_ptr() as usize as u32,
                burst.as_ptr() as usize as u32,
            );
            call4(
                FN_80197F00,
                platform::read_u32(DAT_80429D5C),
                0x1A5,
                burst_out.as_ptr() as usize as u32,
                0,
            );
        }
    } else {
        if platform::read_u8(crate::platform::rel(DAT_80B727FC)) == 0 {
            platform::write_u32(crate::platform::rel(DAT_80B727E0), 0x245);
            platform::write_u32(crate::platform::rel(DAT_80B727E0) + 4, 0x246);
            platform::write_u32(crate::platform::rel(DAT_80B727E0) + 8, 0x247);
            platform::write_u32(crate::platform::rel(DAT_80B727E0) + 0xC, 0x248);
            platform::write_u32(crate::platform::rel(DAT_80B727E0) + 0x10, 0x249);
            platform::write_u32(crate::platform::rel(DAT_80B727E0) + 0x14, 0x24A);
            platform::write_u32(crate::platform::rel(DAT_80B727E0) + 0x18, 0x24B);
            platform::write_u8(crate::platform::rel(DAT_80B727FC), 1);
        }
        let sound = platform::read_u32(crate::platform::rel(DAT_80B727E0) + (slot.wrapping_sub(1) as usize) * 4);
        let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            FN_8006A4B0,
            out.as_mut_ptr() as usize as u32,
            (actor + DBaseActor::OFFSET_POS) as u32,
        );
        call4(
            FN_80198C30,
            effect_manager,
            sound,
            out.as_ptr() as usize as u32,
            0,
        );
    }
    1
}

/// Binds the `kinopio_balloon` model and its `wait` clip.
///
/// Loads `g3d/kinopio_balloon.brres`, attaches the `kinopio_balloon` model,
/// looks up the `wait` animation and installs it in three holders. The export
/// shows this body as `void` because the actor pointer arrives through the
/// preceding compiler save fragment `0x802DCD74`; here it is an explicit
/// parameter.
///
/// # Original
/// - Ghidra: `FUN_80a6c0e0` at `0x80A6C0E0` (492 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6c0e0_FUN_80a6c0e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - balloon actor from [`class_init_80a6ba60`].
///
/// # Side effects
/// Loads a BRRES archive and initialises the model, matrix and animation
/// holders at `+0x524`, `+0x544`, `+0x584`, `+0x5BC` and `+0x5E8`.
///
/// # Safety
/// `actor` must be the live actor created by [`class_init_80a6ba60`].
///
/// # Confidence
/// medium - every call is explicit; the actor parameter is recovered from the
/// prologue save and the holder roles are inferred from their call shape.
pub unsafe fn bind_balloon_model_80a6c0e0(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        FN_800DF180,
        (platform::read_u32(DAT_8042A038) + 4) as u32,
        crate::platform::rel(DAT_80B4A0E8) as u32,
        crate::platform::rel(DAT_80B4A0C8) as u32,
    );
    DaEnGreenCoin::at(actor).set_unk_540(model);
    let model_root = crate::platform::GuestLocal::new( call2(FN_80239E30, (actor + DaEnGreenCoin::OFFSET_UNK_540) as u32, crate::platform::rel(DAT_80B4A0E8) as u32));
    call6(
        FN_80169D90,
        (actor + DaEnGreenCoin::OFFSET_UNK_544) as u32,
        (model_root.as_ptr() as *const u32) as usize as u32,
        (actor + 0x524) as u32,
        299,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + DaEnGreenCoin::OFFSET_UNK_544) as u32);

    let wait = crate::platform::GuestLocal::new( call2(FN_8023A0B0, (actor + DaEnGreenCoin::OFFSET_UNK_540) as u32, crate::platform::rel(DAT_80B4A0F8) as u32));
    call5(
        FN_801650D0,
        (actor + 0x584) as u32,
        (model_root.as_ptr() as *const u32) as usize as u32,
        (wait.as_ptr() as *const u32) as usize as u32,
        (actor + 0x524) as u32,
        0,
    );
    let mut wait_handle = crate::platform::GuestLocal::new( [*wait]);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + DaEnGreenCoin::OFFSET_UNK_544) as u32,
        wait_handle.as_mut_ptr() as usize as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2D878)) as f64,
        (actor + DaEnGreenCoin::OFFSET_UNK_544) as u32,
        (actor + 0x584) as u32,
    );

    let wait_model = crate::platform::GuestLocal::new( call2(FN_8023A200, (actor + DaEnGreenCoin::OFFSET_UNK_540) as u32, crate::platform::rel(DAT_80B4A0F8) as u32));
    call6(
        FN_80166830,
        (actor + DaEnGreenCoin::OFFSET_UNK_5BC) as u32,
        (model_root.as_ptr() as *const u32) as usize as u32,
        (wait_model.as_ptr() as *const u32) as usize as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );
    let mut wait_model_handle = crate::platform::GuestLocal::new( [*wait_model]);
    call5(
        FN_80166BD0,
        (actor + DaEnGreenCoin::OFFSET_UNK_5BC) as u32,
        (actor + DaEnGreenCoin::OFFSET_UNK_544) as u32,
        wait_model_handle.as_mut_ptr() as usize as u32,
        0,
        0,
    );
    let vtable = DaEnGreenCoin::at(actor).unk_544() as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        (actor + DaEnGreenCoin::OFFSET_UNK_544) as u32,
        (actor + DaEnGreenCoin::OFFSET_UNK_5BC) as u32,
    );
    call3_f64(
        FN_80166F10,
        read_f32(crate::platform::rel(DAT_80B2D878)) as f64,
        (actor + DaEnGreenCoin::OFFSET_UNK_5BC) as u32,
        0,
    );

    let wait_damage = crate::platform::GuestLocal::new( call2(FN_8023A190, (actor + DaEnGreenCoin::OFFSET_UNK_540) as u32, crate::platform::rel(DAT_80B4A0F8) as u32));
    call6(
        FN_80165C30,
        (actor + DaEnGreenCoin::OFFSET_UNK_5E8) as u32,
        (model_root.as_ptr() as *const u32) as usize as u32,
        (wait_damage.as_ptr() as *const u32) as usize as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );
    let vtable = DaEnGreenCoin::at(actor).unk_544() as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        (actor + DaEnGreenCoin::OFFSET_UNK_544) as u32,
        (actor + DaEnGreenCoin::OFFSET_UNK_5E8) as u32,
    );
    call3(FN_80166340, (actor + DaEnGreenCoin::OFFSET_UNK_5E8) as u32, 0, 0);
    call3_f64(
        FN_80166310,
        read_f32(crate::platform::rel(DAT_80B2D878)) as f64,
        (actor + DaEnGreenCoin::OFFSET_UNK_5E8) as u32,
        0,
    );
    call1(FN_800690E0, (actor + 0x524) as u32);
}

/// Disposes a `kinopio_balloon` state record.
///
/// The balloon registration callback: clear the record through `0x8015F800`
/// and, when `mode` is positive, run `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80a6c6c0` at `0x80A6C6C0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6c6c0_FUN_80a6c6c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered state record; zero is returned without a call.
/// * `mode` - positive values run the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Up to two engine callbacks.
///
/// # Safety
/// `state` must be null or a live state record.
///
/// # Confidence
/// high - the guard and both calls are explicit in the export.
pub unsafe fn delete_balloon_state_80a6c6c0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a6c7e0` at `0x80A6C7E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6c7e0_FUN_80a6c7e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`; also the first two call arguments.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_18_80a6c7e0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}
