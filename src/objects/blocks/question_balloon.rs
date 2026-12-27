//! `daEnHatenaBalloon_c`: 46 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DaEnHatenaBalloonC};
use crate::game::worldmap::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DaEnHatenaBalloon};
use crate::game::layouts::{DaEnHatenaBalloonA, DaEnHatenaBalloonActor, DaEnHatenaBalloonB, DaEnHatenaBalloonCamera, DaEnHatenaBalloonCourse, DaEnHatenaBalloonHolder, DaEnHatenaBalloonManager, DaEnHatenaBalloonOther, DaEnHatenaBalloonScene, DaPlBase, FBase};
use crate::game::layouts::{DaEnHatenaBalloonEvent, DaEnHatenaBalloonFirst, DaEnHatenaBalloonOut, DaEnHatenaBalloonPosition, DaEnHatenaBalloonSecond, DaEnHatenaBalloonSource};


/// Plays the balloon-burst effect and marks the object as finished.
///
/// When `+0x7EC` is zero, `0x800B3750(+0x810, 0x14, 0)` runs first. The body
/// then spawns `Wm_mr_balloonburst` at `+0x78C` and calls `0x80064D10(actor, 1)`.
///
/// # Original
/// - Ghidra: `FUN_80113490` at `0x80113490` (108 bytes)
/// - Symbol: `daEnHatenaBalloon_c::break_effect( void )`
/// - Evidence: `work/ghidra/main-gb/export/80113490_FUN_80113490.c`
///
/// # Arguments
/// * `actor` - WorldMap actor playing the effect.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May start a sound/state, spawns one effect, and marks the actor finished.
///
/// # Safety
/// `actor` must be live and its `+0x810` handle valid for `0x800B3750`.
///
/// # Confidence
/// high - the guard, effect name, position, and final call are explicit.
pub unsafe fn wm_balloon_burst_effect(actor: usize) {
    if DaEnHatenaBalloon::at(actor).entry_class() as u32 == 0 {
        platform::call3(FUN_800B3750, DaEnHatenaBalloon::at(actor).player_index(), 0x14, 0);
    }
    platform::call5(
        FUN_8016C890,
        WM_NAME_BALLOON_BURST as u32,
        0,
        (actor + DaEnHatenaBalloon::OFFSET_BURST_POSITION) as u32,
        0,
        0,
    );
    platform::call2(FUN_80064D10, actor as u32, 1);
}
/// Releases `object` through `0x8015F800` and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80114940` at `0x80114940` (88 bytes)
/// - Symbol: `sFStateID_c<daEnHatenaBalloon_c>::__dt( void )`
/// - Evidence: `work/ghidra/main-gb/export/80114940_FUN_80114940.c`
///
/// # Arguments
/// * `object` - record to release; `0` is allowed.
/// * `free` - when positive, `0x802B9280(object)` runs after the release.
///
/// # Returns
/// `object`, unchanged (release convention).
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and, for a positive `free`, `0x802B9280`.
///
/// # Safety
/// `object` must be null or a live record accepted by `0x8015F800`.
///
/// # Confidence
/// high - the null guard, the comma expression and the free call are literal.
pub unsafe fn state_id_destroy_80114940(object: usize, free: i32) -> usize {
    if object != 0 {
        platform::call2(FUN_8015F800, object as u32, 0);
        if free > 0 {
            platform::call1(FUN_802B9280, object as u32);
        }
    }
    object
}

/// Forwards two words to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80114A60` at `0x80114A60` (48 bytes)
/// - Symbol: `sFStateID_c<daEnHatenaBalloon_c>::executeState( daEnHatenaBalloon_c& ) const`
/// - Evidence: `work/ghidra/main-gb/export/80114a60_FUN_80114a60.c`
///
/// # Arguments
/// * `a` - second argument in `r3` of the callee, first argument here.
/// * `b` - first argument in `r4` of the callee and duplicated in `r5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call to `0x802DCBFC(b, b, a)`, exactly as Ghidra prints it.
///
/// # Safety
/// `0x802DCBFC` must accept these three integer words.
///
/// # Confidence
/// high - the body is a single tail call.
pub unsafe fn state_id_execute_state_80114a60(a: u32, b: u32) {
    interface_call3::<u32>(a as usize, b, 0x18, b, a);
}

/// Second entry point identical to [`state_id_execute_state_80114a60`].
///
/// # Original
/// - Ghidra: `FUN_80114A90` at `0x80114A90` (48 bytes)
/// - Symbol: `sFStateID_c<daEnHatenaBalloon_c>::finalizeState( daEnHatenaBalloon_c& ) const`
/// - Evidence: `work/ghidra/main-gb/export/80114a90_FUN_80114a90.c`
///
/// # Arguments
/// * `a` - first argument stored by the callee.
/// * `b` - second argument, duplicated.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x802DCBFC(b, b, a)`.
///
/// # Safety
/// `0x802DCBFC` must accept these three integer words.
///
/// # Confidence
/// high - byte-identical wrapper to [`state_id_execute_state_80114a60`].
pub unsafe fn state_id_finalize_state_80114a90(a: u32, b: u32) {
    interface_call3::<u32>(a as usize, b, 0x24, b, a);
}

/// Applies the packed entry word and seeds the whole `+0x7xx` state.
///
/// Splits the word at `+0x04` into the three 4-bit indices `+0x810`
/// (player/variant), `+0x814` (kind) and `+0x7EC` (entry class), copies nine
/// words from `0x80375278` and keeps the triple selected by the entry class as
/// `+0x7D4..+0x7DC`, then writes the speed words, the four-word float
/// rectangle from `0x802F4B70`, the three collision boxes at `+0x75C..+0x788`
/// and the remaining state bytes.
///
/// # Original
/// - Ghidra: `FUN_801102D0` at `0x801102D0` (776 bytes)
/// - Symbol: `daEnHatenaBalloon_c::create( void )`
/// - Evidence: `work/ghidra/main-gb/export/801102d0_FUN_801102d0.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`) built by [`da_en_hatena_balloon_c_class_init`].
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// About fifty field writes plus `0x80111850`, the `+0x850` layout refresh,
/// `0x8006D090` (three boxes), `0x8008C3E0` (2-D record) and one virtual
/// notification through slot `+0xD4`.
///
/// # Safety
/// `object` must be live and the player objects returned by `0x8005F900` must
/// exist, because the entry-class-0 path reads `+0x60`/`+0xE8` of that object.
///
/// # Confidence
/// medium - the stores are literal, but the entry-class-0 branch calls a
/// vtable slot of an object whose identity is only inferred from
/// `0x8005F900(+0x810)`, and one table triple's role is inferred.
pub unsafe fn create_801102d0(object: usize) -> u32 {
    let word = FBase::at(object).params();
    crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_exit_armed(1);
    let entry_class = (word >> 8) & 0xF;
    crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_player_index(word & 0xF);
    crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_entry_kind((word >> 4) & 0xF);
    crate::game::layouts::DaEnHatenaBalloon::at(object as usize)
        .set_entry_class((entry_class) as i32);
    // observed: nine words at 0x80375278 are copied into a stack array and the
    // three-word slice chosen below is stored at +0x7D4.
    let mut table = [0u32; 9];
    for (index, slot) in table.iter_mut().enumerate() {
        *slot = platform::read_u32(DATA_80375278 + index * 4);
    }
    let table = crate::platform::GuestLocal::at_frame(8, table);
    let base = table.as_ptr();
    let variant = if entry_class == 0 {
        let player = platform::call1(FUN_8005F900, word & 0xF) as usize;
        // observed: the vtable pointer lives at +0x60, so this is not a plain
        // first-word dispatch.
        let vtable = platform::read_u32(player + DBase::OFFSET_VPTR) as usize;
        let entry = platform::read_u32(vtable + 0xE8) as usize;
        platform::call2(entry, player as u32, 0xFFFF_FFFF)
    } else {
        1
    };
    let variant = (variant & 0xFF) as usize;
    #[cfg(feature = "guest-memory")]
    let probe =
        |index: usize| platform::read_f32((base as u32).wrapping_add((index * 4) as u32) as usize);
    #[cfg(not(feature = "guest-memory"))]
    let probe = |index: usize| f32::from_bits(table.get(index).copied().unwrap_or(0));
    crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_probe_dx(probe(variant * 3));
    crate::game::layouts::DaEnHatenaBalloon::at(object as usize)
        .set_probe_dz(probe(variant * 3 + 1));
    crate::game::layouts::DaEnHatenaBalloon::at(object as usize)
        .set_probe_height(probe(variant * 3 + 2));
    platform::call1(FUN_80111850, object as u32);
    vcall2(object + 0x850, 8, (object + 0x834) as u32, 2);
    if (crate::game::layouts::DaEnHatenaBalloon::at(object as usize).entry_class() as u32) == 1 {
        // observed 0x801103F8/0x80110400: `lfs f0,-0x5D0C(r2)` (1.0) is stored to the
        // three offsets (the GPR `ori` below is the +0x120 flag, not these floats).
        let one = platform::read_u32(R2_5D0C_ONE);
        DaEnHatenaBalloon::at(object as usize)
            .layout_offset()
            .set_x(f32::from_bits(one));
        DaEnHatenaBalloon::at(object as usize)
            .layout_offset()
            .set_y(f32::from_bits(one));
        DaEnHatenaBalloon::at(object as usize)
            .layout_offset()
            .set_z(f32::from_bits(one));
        crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_unk_80c(0);
        crate::game::layouts::DBaseActor::at(object as usize).set_flags_120(
            crate::game::layouts::DBaseActor::at(object as usize).flags_120() | 0x20,
        );
    }
    let one = platform::read_u32(R2_5D0C_ONE);
    crate::game::layouts::DBaseActor::at(object as usize)
        .scale()
        .set_x(f32::from_bits(one));
    crate::game::layouts::DBaseActor::at(object as usize)
        .scale()
        .set_y(f32::from_bits(one));
    crate::game::layouts::DBaseActor::at(object as usize)
        .scale()
        .set_z(f32::from_bits(one));
    let four = platform::read_u32(R2_5D08_FOUR);
    let neg_four = platform::read_u32(R2_5D04_NEG4);
    let zero = platform::read_u32(R2_5D10_ZERO);
    crate::game::layouts::DBaseActor::at(object as usize)
        .set_gravity(f32::from_bits(platform::read_u32(SDA_6408_RATE)));
    crate::game::layouts::DBaseActor::at(object as usize)
        .speed_target()
        .set_x(f32::from_bits(four));
    crate::game::layouts::DBaseActor::at(object as usize)
        .speed_target()
        .set_y(f32::from_bits(neg_four));
    crate::game::layouts::DBaseActor::at(object as usize)
        .speed_target()
        .set_z(f32::from_bits(zero));
    crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_player_byte(0xFF);
    // observed 0x80110470: `stfs f7,0x320(r30)` - the four words start at +0x320;
    // +0x800 is only zeroed later at 0x8011057C.
    crate::game::layouts::DActor::at(object as usize)
        .visible_offset()
        .set_x(f32::from_bits(platform::read_u32(DATA_802F4B70)));
    crate::game::layouts::DActor::at(object as usize)
        .visible_offset()
        .set_y(f32::from_bits(
            crate::game::layouts::Data802f4b70Record::at(DATA_802F4B70).unk_4(),
        ));
    crate::game::layouts::DActor::at(object as usize)
        .visible_size()
        .set_x(f32::from_bits(
            crate::game::layouts::Data802f4b70Record::at(DATA_802F4B70).unk_8(),
        ));
    crate::game::layouts::DActor::at(object as usize)
        .visible_size()
        .set_y(f32::from_bits(
            crate::game::layouts::Data802f4b70Record::at(DATA_802F4B70).unk_c(),
        ));
    crate::game::layouts::DActor::at(object as usize).set_unk_36d(0);
    if (crate::game::layouts::DaEnHatenaBalloon::at(object as usize).entry_class() as u32) == 0 {
        let player = platform::call1(
            FUN_8005F900,
            crate::game::layouts::DaEnHatenaBalloon::at(object as usize).player_index(),
        ) as usize;
        crate::game::layouts::DBaseActor::at(object as usize)
            .pos()
            .set_z(f32::from_bits(platform::read_u32(R2_5D00_8000)));
        crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_contact_side(1);
        if DActor::at(player).layer() == 0
            && DBaseActor::at(player).pos().z() < read_f32(R2_5D10_ZERO)
        {
            crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_contact_side(2);
        }
    } else {
        crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_contact_side(1);
    }
    // observed: three 4-word collision boxes, each opened by 0x80000001.
    platform::write_u32(
        object as usize + DaEnHatenaBalloon::OFFSET_COLLISION_BOXES,
        0x8000_0001,
    );
    DaEnHatenaBalloonC::at(object).set_unk_760(0xFFFF_9000);
    DaEnHatenaBalloonC::at(object).set_unk_764(0x0000_7000);
    DaEnHatenaBalloonC::at(object).set_unk_768(0x0000_3000);
    DaEnHatenaBalloonC::at(object).set_unk_76c(0x8000_0001);
    DaEnHatenaBalloonC::at(object).set_unk_770(0xFFFF_9000);
    DaEnHatenaBalloonC::at(object).set_unk_774(0x0000_7000);
    DaEnHatenaBalloonC::at(object).set_unk_778(0x0001_D000);
    DaEnHatenaBalloonC::at(object).set_unk_77c(0x8000_0001);
    DaEnHatenaBalloonC::at(object).set_unk_780(0x0000_5000);
    DaEnHatenaBalloonC::at(object).set_unk_784(0x0001_8000);
    DaEnHatenaBalloonC::at(object).set_unk_788(0x0000_7000);
    platform::call5(
        FUN_8006D090,
        (object + DActor::OFFSET_BC) as u32,
        object as u32,
        (object + DaEnHatenaBalloon::OFFSET_COLLISION_BOXES) as u32,
        (object + DaEnHatenaBalloon::OFFSET_COLLISION_BOXES + 16) as u32,
        (object + DaEnHatenaBalloon::OFFSET_COLLISION_BOXES + 32) as u32,
    );
    platform::call3(
        FUN_8008C3E0,
        (object + DActor::OFFSET_CC) as u32,
        object as u32,
        DATA_802F4B80 as u32,
    );
    crate::game::layouts::DActor::at(object as usize)
        .cc()
        .set_unk_a0(0);
    crate::game::layouts::DActor::at(object as usize)
        .cc()
        .set_unk_9f(crate::game::layouts::DaEnHatenaBalloon::at(object as usize).contact_side());
    DaEnHatenaBalloon::at(object).set_unk_518(4);
    crate::game::layouts::DActor::at(object as usize)
        .cc()
        .set_unk_9e(1);
    crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_contact_arm_timer(0);
    crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_contact_gate(0);
    crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_contact_latched(0);
    crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_snapshot_taken(0);
    if (crate::game::layouts::DaEnHatenaBalloon::at(object as usize).entry_class() as u32) == 0
        && crate::game::layouts::DaEnHatenaBalloon::at(object as usize).entry_kind() == 2
    {
        crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_record_clear_flag(0x28);
    }
    vcall60_1(object, 0xD4, DATA_80375108 as u32);
    1
}

/// Snapshots the contact position while the entry gate is open.
///
/// Both `+0x87C` (word) and `+0x880` (byte) must be clear. The contact is
/// accepted when the `+0x394` name component rejects `0x80375248` (the
/// `(int)(-v | v) < 0` idiom is the export's "value is non-zero" test). On
/// success [`hit_callback_fire`] stores the position triple from `0x8006CED0` at
/// `+0x870..+0x878` and raises `+0x86C`.
///
/// # Original
/// - Ghidra: `FUN_801111B0` at `0x801111B0` (212 bytes)
/// - Symbol: `daEnHatenaBalloon_c::hitCallback_Fire( dCc_c*, dCc_c* )`
/// - Evidence: `work/ghidra/main-gb/export/801111b0_FUN_801111b0.c`
///
/// - observed: the name query is followed by `neg r0,r3` / `or r0,r0,r3` /
///   `rlwinm. r0,r0,1,31,31` / `bne` to the epilogue, so the snapshot runs
///   when the query answers 0 (and exits for any non-zero id).
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
/// * `event` - event record whose `+0x04` word is the other actor.
/// * `source` - record whose `+0x04` word provides the position.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// One virtual name query, `0x80110CA0`, `0x8006CED0` and four stores.
///
/// # Safety
/// Both records and the actor behind `event + 0x04` must be live.
///
/// # Confidence
/// medium - the guard and stores are literal; the roles of `+0x870` and `+0x86C`
/// as the cached contact position and its valid flag are inferred.
pub unsafe fn hit_callback_fire(object: usize, event: usize, source: usize) -> u32 {
    if (crate::game::layouts::DaEnHatenaBalloon::at(object as usize).contact_arm_timer() as i32) < 1 && crate::game::layouts::DaEnHatenaBalloon::at(object as usize).contact_latched() == 0 {
        let other = DaEnHatenaBalloonEvent::at(event).unk_4() as usize;
        let component = vcall0(other + 0x394, 0x28) as usize;
        let id = vcall1(component, 0x14, DATA_80375248 as u32);
        if id == 0 {
            platform::call3(
                FUN_80110CA0,
                object as u32,
                DaEnHatenaBalloonSource::at(source).unk_4().to_bits(),
                other as u32,
            );
            let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
            platform::call2(
                FUN_8006CED0,
                position.as_mut_ptr() as u32,
                DaEnHatenaBalloonSource::at(source).unk_4().to_bits(),
            );
            crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_contact_x(f32::from_bits(position[0]));
            crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_contact_y(f32::from_bits(position[1]));
            crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_contact_z(position[2]);
            crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_contact_valid(1);
        }
    }
    1
}

/// Second, byte-identical copy of [`hit_callback_fire`].
///
/// # Original
/// - Ghidra: `FUN_80111580` at `0x80111580` (212 bytes)
/// - Symbol: `daEnHatenaBalloon_c::hitCallback_HipAttk( dCc_c*, dCc_c* )`
/// - Evidence: `work/ghidra/main-gb/export/80111580_FUN_80111580.c`
///
/// - observed: the name query is followed by `neg r0,r3` / `or r0,r0,r3` /
///   `rlwinm. r0,r0,1,31,31` / `bne` to the epilogue, so the snapshot runs
///   when the query answers 0 (and exits for any non-zero id).
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
/// * `event` - event record whose `+0x04` word is the other actor.
/// * `source` - record whose `+0x04` word provides the position.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Same as [`hit_callback_fire`].
///
/// # Safety
/// Both records and the actor behind `event + 0x04` must be live.
///
/// # Confidence
/// medium - the export is identical to `0x801111B0`; the field roles are the
/// same inference.
pub unsafe fn hit_callback_hip_attk(object: usize, event: usize, source: usize) -> u32 {
    if (crate::game::layouts::DaEnHatenaBalloon::at(object as usize).contact_arm_timer() as i32) < 1 && crate::game::layouts::DaEnHatenaBalloon::at(object as usize).contact_latched() == 0 {
        let other = DaEnHatenaBalloonEvent::at(event).unk_4() as usize;
        let component = vcall0(other + 0x394, 0x28) as usize;
        let id = vcall1(component, 0x14, DATA_80375248 as u32);
        if id == 0 {
            platform::call3(
                FUN_80110CA0,
                object as u32,
                DaEnHatenaBalloonSource::at(source).unk_4().to_bits(),
                other as u32,
            );
            let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
            platform::call2(
                FUN_8006CED0,
                position.as_mut_ptr() as u32,
                DaEnHatenaBalloonSource::at(source).unk_4().to_bits(),
            );
            crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_contact_x(f32::from_bits(position[0]));
            crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_contact_y(f32::from_bits(position[1]));
            crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_contact_z(position[2]);
            crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_contact_valid(1);
        }
    }
    1
}

/// Stores an entry position relative to the player and notifies the owner.
///
/// Copies the three words of `source` to `out`, subtracts `16.0f` from the
/// vertical word, records the player index at `+0x81F`, adds `9.0f` more when
/// the player still carries status `0x4F`, and posts `0x80375208` through slot
/// `+0xD4`.
///
/// # Original
/// - Ghidra: `FUN_801117A0` at `0x801117A0` (176 bytes)
/// - Symbol: `daEnHatenaBalloon_c::hipattackhit( signed char, mVec3_c )`
/// - Evidence: `work/ghidra/main-gb/export/801117a0_FUN_801117a0.c`
///
/// # Arguments
/// * `out` - three-word destination vector.
/// * `object` - item balloon (`daEnHatenaBalloon_c`) that receives the player index.
/// * `player_index` - signed player slot, or `-1` when no player is attached.
/// * `source` - three-float entry position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three words, one byte and one byte through the `+0xD4` vtable slot.
///
/// # Safety
/// `out` must have room for three words and `source` for three floats.
///
/// # Confidence
/// medium - the stores and the `0x4F` status test are literal; Ghidra prints
/// the vertical load as an integer conversion, but the subtraction and the
/// adjacent stores are single precision, so the load is transcribed as `f32`.
pub unsafe fn hipattackhit(out: usize, object: usize, player_index: i8, source: usize) {
    let vertical = DaEnHatenaBalloonSource::at(source).unk_4() - read_f32(R2_5CEC_SIXTEEN);
    DaEnHatenaBalloon::at(object).set_player_byte(player_index as u8);
    platform::write_u32(out, FBase::at(source).id());
    DaEnHatenaBalloonOut::at(out).set_unk_8(DaEnHatenaBalloonSource::at(source).unk_8());
    DaEnHatenaBalloonOut::at(out).set_unk_4(vertical);
    if player_index != -1 {
        let player = platform::call1(FUN_8005F900, player_index as i32 as u32) as usize;
        if player != 0 && platform::call2(FUN_80056CF0, player as u32, 0x4F) != 0 {
            DaEnHatenaBalloonOut::at(out).set_unk_4(DaEnHatenaBalloonOut::at(out).unk_4() + read_f32(R2_5CD4_NINE));
        }
    }
    vcall60_1(object, 0xD4, DATA_80375208 as u32);
}

/// Builds and rotates the `+0x7C` layout from an entry position.
///
/// Converts the position and the `+0x7A4..+0x7AC` offsets to a rotation with
/// `0x80064AF0`, writes the translation through `0x801C0BD0`, multiplies in a
/// scaled matrix (`8.0f` on the second axis), applies the first angle with
/// `0x8016ECB0`, multiplies in a second matrix (`-8.0f` on the second axis) and
/// finally commits the layout into the `+0x6B8` record with
/// `0x8016A170`/`0x8016A150`/`0x8016A1A0`.
///
/// # Original
/// - Ghidra: `FUN_80111C70` at `0x80111C70` (268 bytes)
/// - Symbol: `daEnHatenaBalloon_c::item_draw_calc( mVec3_c* )`
/// - Evidence: `work/ghidra/main-gb/export/80111c70_FUN_80111c70.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`); `+0x7A4..+0x7AC` is the offset.
/// * `position` - three-float world position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the `+0x7C` layout and the `+0x6B8` record.
///
/// # Safety
/// `object`'s layout must be initialised and `position` readable for 12 bytes.
///
/// # Confidence
/// medium - every call and store is literal; the two stack matrices are opaque
/// (`// unknown:` their exact layout), and the two scale values are the
/// verified `8.0f`/`-8.0f` constants at `r2-0x5CF0` and `r2-0x5CCC`.
pub unsafe fn item_draw_calc(object: usize, position: usize) {
    let mut local = crate::platform::GuestLocal::new( [0f32; 3]);
    local[0] = read_f32(position);
    local[1] = DaEnHatenaBalloonPosition::at(position).unk_4();
    local[2] = DaEnHatenaBalloonPosition::at(position).unk_8();
    let mut offset = crate::platform::GuestLocal::new( [0u32; 3]);
    offset[0] = DaEnHatenaBalloon::at(object).layout_offset().x().to_bits();
    offset[1] = DaEnHatenaBalloon::at(object).layout_offset().y().to_bits();
    offset[2] = DaEnHatenaBalloon::at(object).layout_offset().z().to_bits();
    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    platform::call3(
        FUN_80064AF0,
        local.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call_f64_f64_f64_u32(
        FUN_801C0BD0,
        local[0] as f64,
        local[1] as f64,
        local[2] as f64,
        (object + DBaseActor::OFFSET_MATRIX) as u32,
    );
    // unknown: the two stack matrices are only ever passed by pointer.
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 16]);
    call_f64_f64_f64_u32(
        FUN_801C0BD0,
        read_f32(R2_5D10_ZERO) as f64,
        read_f32(R2_5CF0_EIGHT) as f64,
        read_f32(R2_5D10_ZERO) as f64,
        matrix.as_mut_ptr() as u32,
    );
    platform::call3(
        FUN_801C0540,
        (object + DBaseActor::OFFSET_MATRIX) as u32,
        matrix.as_mut_ptr() as u32,
        (object + DBaseActor::OFFSET_MATRIX) as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [0u16; 2]);
    angle[0] = angles[0];
    platform::call2(FUN_8016ECB0, (object + DBaseActor::OFFSET_MATRIX) as u32, angle.as_ptr() as u32);
    let mut second = crate::platform::GuestLocal::new( [0u32; 16]);
    call_f64_f64_f64_u32(
        FUN_801C0BD0,
        read_f32(R2_5D10_ZERO) as f64,
        read_f32(R2_5CCC_NEG8) as f64,
        read_f32(R2_5D10_ZERO) as f64,
        second.as_mut_ptr() as u32,
    );
    platform::call3(
        FUN_801C0540,
        (object + DBaseActor::OFFSET_MATRIX) as u32,
        second.as_mut_ptr() as u32,
        (object + DBaseActor::OFFSET_MATRIX) as u32,
    );
    platform::call2(FUN_8016A170, (object + DaEnHatenaBalloon::OFFSET_KINOKO_MODEL) as u32, (object + DBaseActor::OFFSET_MATRIX) as u32);
    platform::call2(FUN_8016A150, (object + DaEnHatenaBalloon::OFFSET_KINOKO_MODEL) as u32, offset.as_ptr() as u32);
    platform::call2(FUN_8016A1A0, (object + DaEnHatenaBalloon::OFFSET_KINOKO_MODEL) as u32, 0);
}

/// Binds the two animation records at `+0x544` and `+0x584`.
///
/// For each of the two resource arrays (`r13-0x63C8` and `r13-0x63C0`) the
/// record selected by `index` is built with `0x8023A0B0`, bound with
/// `0x801651F0`, committed at scale `1.0f` with `0x80169F80`/`0x801680E0`, and
/// the selected index is stored at `+0x7E8`.
///
/// # Original
/// - Ghidra: `FUN_80111D80` at `0x80111D80` (204 bytes)
/// - Symbol: `daEnHatenaBalloon_c::anm_set( int )`
/// - Evidence: `work/ghidra/main-gb/export/80111d80_FUN_80111d80.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
/// * `index` - record index into both resource arrays.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites `+0x5C4`, `+0x5FC` and `+0x7E8`.
///
/// # Safety
/// The resource arrays must contain at least `index + 1` entries.
///
/// # Confidence
/// medium - all calls are literal; `0x80169F80` is declared `void` by Ghidra
/// but receives a `f64` scale and two pointers, so it is called through an
/// explicit `extern "C"` pointer as in the earlier ice-object body.
pub unsafe fn anm_set(object: usize, index: usize) {
    let mut id = crate::platform::GuestLocal::new( [platform::call2(
        FUN_8023A0B0,
        (object + DaEnHatenaBalloon::OFFSET_ARCHIVE) as u32,
        crate::game::layouts::Sda63c8TableRecord::at(SDA_63C8_TABLE).entry(index),
    )]);
    platform::call4(
        FUN_801651F0,
        (object + DaEnHatenaBalloon::OFFSET_LAYOUT_FRONT) as u32,
        (object + DaEnHatenaBalloon::OFFSET_MODEL_FRONT) as u32,
        id.as_mut_ptr() as u32,
        0,
    );
    let model = crate::platform::guest_fn!(FUN_80169F80, fn(f64, usize, usize));
    model(
        read_f32(R2_5D0C_ONE) as f64,
        object + DaEnHatenaBalloon::OFFSET_MODEL_FRONT,
        object + DaEnHatenaBalloon::OFFSET_LAYOUT_FRONT,
    );
    let _ = call_f64_u32(FUN_801680E0, read_f32(R2_5D0C_ONE) as f64, (object + DaEnHatenaBalloon::OFFSET_LAYOUT_FRONT) as u32);
    id[0] = platform::call2(
        FUN_8023A0B0,
        (object + DaEnHatenaBalloon::OFFSET_ARCHIVE) as u32,
        crate::game::layouts::Sda63c0TableRecord::at(SDA_63C0_TABLE).entry(index),
    );
    platform::call4(
        FUN_801651F0,
        (object + DaEnHatenaBalloon::OFFSET_LAYOUT_BACK) as u32,
        (object + DaEnHatenaBalloon::OFFSET_MODEL_BACK) as u32,
        id.as_mut_ptr() as u32,
        0,
    );
    model(
        read_f32(R2_5D0C_ONE) as f64,
        object + DaEnHatenaBalloon::OFFSET_MODEL_BACK,
        object + DaEnHatenaBalloon::OFFSET_LAYOUT_BACK,
    );
    let _ = call_f64_u32(FUN_801680E0, read_f32(R2_5D0C_ONE) as f64, (object + DaEnHatenaBalloon::OFFSET_LAYOUT_BACK) as u32);
    DaEnHatenaBalloon::at(object).set_resource_index(index as i32);
}

/// Counts down the `+0x81D` blink timer.
///
/// When the `+0x394` name component accepts `0x80375208` the routine returns
/// `0` untouched. Otherwise it decrements `+0x81D` and either clears `+0x7C4`
/// (timer elapsed) or mirrors its sign, returning the remaining count.
///
/// # Original
/// - Ghidra: `FUN_80111E50` at `0x80111E50` (168 bytes)
/// - Symbol: `daEnHatenaBalloon_c::pause_check( void )`
/// - Evidence: `work/ghidra/main-gb/export/80111e50_FUN_80111e50.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
///
/// # Returns
/// The remaining blink count, or `0` when the exit record is active.
///
/// # Side effects
/// Writes `+0x81D` and `+0x7C4`.
///
/// # Safety
/// `object` and its `+0x394` component must be live.
///
/// # Confidence
/// high - the guard, the byte decrement and the two stores are literal.
pub unsafe fn pause_check(object: usize) -> u8 {
    let component = vcall0(object + DActorMultiState::OFFSET_STATE_MGR, 0x28) as usize;
    let id = vcall1(component, 0x14, DATA_80375208 as u32);
    if id != 0 {
        return 0;
    }
    if DaEnHatenaBalloon::at(object).blink_timer() != 0 {
        let count = DaEnHatenaBalloon::at(object).blink_timer() - 1;
        DaEnHatenaBalloon::at(object).set_blink_timer(count);
    }
    if DaEnHatenaBalloon::at(object).blink_timer() == 0 {
        DaEnHatenaBalloon::at(object).set_blink_value(f32::from_bits(platform::read_u32(R2_5D10_ZERO)));
    } else {
        let value = DaEnHatenaBalloon::at(object).blink_value();
        DaEnHatenaBalloon::at(object).set_blink_value(-value);
    }
    DaEnHatenaBalloon::at(object).blink_timer()
}

/// Counts `+0x7E4` down and restarts the blink on the last frame.
///
/// # Original
/// - Ghidra: `FUN_80111F90` at `0x80111F90` (48 bytes)
/// - Symbol: `daEnHatenaBalloon_c::shake_disp_check( void )`
/// - Evidence: `work/ghidra/main-gb/export/80111f90_FUN_80111f90.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x7E4`, clears `+0x7C8` and calls [`anm_set`] with index `0`
/// when the counter reaches `1`.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - both counter updates and the single call are literal.
pub unsafe fn shake_disp_check(object: usize) {
    if DaEnHatenaBalloon::at(object).blink_counter() != 0 {
        let value = DaEnHatenaBalloon::at(object).blink_counter() - 1;
        DaEnHatenaBalloon::at(object).set_blink_counter(value);
    }
    DaEnHatenaBalloon::at(object).set_unk_7c8(platform::read_u32(R2_5D10_ZERO));
    if DaEnHatenaBalloon::at(object).blink_counter() != 1 {
        return;
    }
    anm_set(object, 0);
}

/// Spawns the exit effect `0x286` at the object's position.
///
/// Builds the position `(+0xAC, +0xB0 + 8.0f, 600.0f)`, requests effect
/// `0x07000008` through `0x80064610` and attaches the spawned word to the
/// `r13-0x58F8` holder, then emits sound `0x286` with `0x80198C30`.
///
/// # Original
/// - Ghidra: `FUN_80111FD0` at `0x80111FD0` (172 bytes)
/// - Symbol: `daEnHatenaBalloon_c::createItem( void )`
/// - Evidence: `work/ghidra/main-gb/export/80111fd0_FUN_80111fd0.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns one effect, clears `holder+0x18` and posts one sound event.
///
/// # Safety
/// The effect holder and sound manager globals must be initialised.
///
/// # Confidence
/// medium - every call and constant is literal; the `0x07000008` argument and
/// the holder's `+0x18` field are unnamed, so their roles stay unknown.
pub unsafe fn create_item(object: usize) {
    // observed: `r1 + 0x10`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(0x10, [0f32; 3]);
    position[0] = DBaseActor::at(object).pos().x();
    position[1] = DBaseActor::at(object).pos().y() + read_f32(R2_5CF0_EIGHT);
    position[2] = read_f32(R2_5CC8_600);
    let effect = platform::call5(
        FUN_80064610,
        0x3C,
        0x0700_0008,
        position.as_ptr() as u32,
        0,
        0,
    ) as usize;
    if effect != 0 {
        let holder = platform::read_u32(SDA_58F8_OBJECT) as usize;
        platform::call2(FUN_8006C0E0, holder as u32, platform::read_u32(effect));
    }
    let holder = platform::read_u32(SDA_58F8_OBJECT) as usize;
    DaEnHatenaBalloonHolder::at(holder).set_unk_18(0);
    let sound = platform::read_u32(SDA_5920_WORD);
    let mut buffer = crate::platform::GuestLocal::new( [0u32; 8]);
    platform::call2(
        FUN_8006A4B0,
        buffer.as_mut_ptr() as u32,
        (object + DBaseActor::OFFSET_POS) as u32,
    );
    platform::call4(FUN_80198C30, sound, 0x286, buffer.as_mut_ptr() as u32, 0);
}

/// Detaches the display child or runs the exit effect.
///
/// With entry class `+0x7EC == 0` the player behind `+0x81F` supplies the
/// status byte copied onto the player behind `+0x810` through `0x80138510`.
/// Otherwise the exit effect [`create_item`] runs instead.
///
/// # Original
/// - Ghidra: `FUN_80112080` at `0x80112080` (160 bytes)
/// - Symbol: `daEnHatenaBalloon_c::break_balloon( short )`
/// - Evidence: `work/ghidra/main-gb/export/80112080_FUN_80112080.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
/// * `arg` - forwarded to `0x80138510`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x38F` and `+0x1035` of the destination player, or spawns the exit
/// effect.
///
/// # Safety
/// Both player slots must resolve through `0x8005F900`, which is tested.
///
/// # Confidence
/// medium - the guard, call and two stores are literal; the player-actor field
/// roles are inferred from the surrounding bodies.
pub unsafe fn break_balloon(object: usize, arg: u32) {
    if DaEnHatenaBalloon::at(object).entry_class() == 0 {
        let index = DaEnHatenaBalloon::at(object).player_byte() as i8 as i32 as u32;
        let source = platform::call1(FUN_8005F900, index) as usize;
        if source != 0 {
            let target = platform::call1(FUN_8005F900, DaEnHatenaBalloon::at(object).player_index()) as usize;
            if target != 0 {
                platform::call3(
                    FUN_80138510,
                    target as u32,
                    DaEnHatenaBalloon::at(object).player_byte() as u32,
                    arg,
                );
                DActor::at(target).set_layer(0);
                DaPlBase::at(target).set_unk_1035(DaPlBase::at(source).unk_1035());
            }
        }
    } else {
        crate::platform::in_frame(0x8011_1FD0, || create_item(object));
    }
}

/// Gates the exit on the `0x801126A0` result.
///
/// When `0x801126A0` reports "no contact" (both its flag byte and its result
/// are zero) and the `r13-0x59B4` word is clear, the routine detaches the
/// display child, plays the burst, clears the `+0x148` record and drops
/// `+0x822`.
///
/// # Original
/// - Ghidra: `FUN_80112120` at `0x80112120` (140 bytes)
/// - Symbol: `daEnHatenaBalloon_c::player_set( void )`
/// - Evidence: `work/ghidra/main-gb/export/80112120_FUN_80112120.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
///
/// # Returns
/// `0` when the exit ran, `1` when it stayed blocked.
///
/// # Side effects
/// Calls `0x801126A0`, `0x80112080`, `0x80113490`, `0x8008C380` and writes
/// `+0x822`.
///
/// # Safety
/// `0x801126A0` must accept a 16-byte stack buffer as its second argument.
///
/// # Confidence
/// high - the guard, the three calls and the byte store are literal.
pub unsafe fn player_set(object: usize) -> u32 {
    let mut flag = crate::platform::GuestLocal::new( [0u8; 16]);
    flag[0] = 0;
    let result = platform::call2(FUN_801126A0, object as u32, flag.as_mut_ptr() as u32);
    if flag[0] == 0 && result == 0 {
        if platform::read_u32(SDA_59B4_WORD) == 0 {
            crate::platform::in_frame(0x8011_2080, || break_balloon(object, 0));
            wm_balloon_burst_effect(object);
            platform::call1(FUN_8008C380, (object + DActor::OFFSET_CC) as u32);
            crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_exit_armed(0);
        }
        return 0;
    }
    1
}

/// Tests the object's `+0xAC` coordinate against the scene limit.
///
/// The scene object comes from `r13-0x5940`; its `+0x44` word is a limit and
/// `-8000.0f` marks "no limit". The test passes when the coordinate is at least
/// the limit minus `8.0f`.
///
/// # Original
/// - Ghidra: `FUN_80112440` at `0x80112440` (60 bytes)
/// - Symbol: `daEnHatenaBalloon_c::goalpole_check( void )`
/// - Evidence: `work/ghidra/main-gb/export/80112440_FUN_80112440.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
///
/// # Returns
/// `1` when inside the band, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// The scene object must be initialised.
///
/// # Confidence
/// high - the two compares and the two constants are literal.
pub unsafe fn goalpole_check(object: usize) -> u32 {
    let scene = platform::read_u32(SDA_5940_OBJECT) as usize;
    let limit = DaEnHatenaBalloonScene::at(scene).unk_44();
    if read_f32(R2_5CE4_NEG8000) != limit
        && limit <= read_f32(R2_5CF0_EIGHT) + DBaseActor::at(object).pos().x()
    {
        return 1;
    }
    0
}

/// Runs eight point probes and packs the hit bits into one byte.
///
/// The eight probes are the Cartesian product of the `+0xAC` offset
/// `±7.0f` and the `+0xB0` offsets `3.0f`, `29.0f`, `5.0f`, `24.0f`; each hit
/// sets one bit of the result, in the order `0x01`, `0x02`, `0x04`, `0x08`,
/// `0x10`, `0x20`, `0x40`, `0x80`.
///
/// # Original
/// - Ghidra: `FUN_80112480` at `0x80112480` (532 bytes)
/// - Symbol: `daEnHatenaBalloon_c::floor_check( void )`
/// - Evidence: `work/ghidra/main-gb/export/80112480_FUN_80112480.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
///
/// # Returns
/// The bitmask of the probes that hit.
///
/// # Side effects
/// Eight collider queries; no writes to the object.
///
/// # Safety
/// The scene collider global must be initialised.
///
/// # Confidence
/// high - the export is eight copies of one probe; the loop below keeps their
/// order and constants exactly.
pub unsafe fn floor_check(object: usize) -> u8 {
    let scene = platform::read_u32(SDA_5940_OBJECT);
    let probes: [(usize, f32, u8); 8] = [
        (R2_5CC0_THREE, -1.0, 0x01),
        (R2_5CC0_THREE, 1.0, 0x02),
        (R2_5CB8_29, -1.0, 0x04),
        (R2_5CB8_29, 1.0, 0x08),
        (R2_5CB4_FIVE, -1.0, 0x10),
        (R2_5CB0_24, -1.0, 0x20),
        (R2_5CB4_FIVE, 1.0, 0x40),
        (R2_5CB0_24, 1.0, 0x80),
    ];
    let mut flags = 0u8;
    let mut point = crate::platform::GuestLocal::new( [0f32; 2]);
    for (height, side, bit) in probes {
        point[1] = f32::from_bits(FBase::at(height as usize).id()) + DBaseActor::at(object).pos().y();
        point[0] = side * read_f32(R2_5CBC_SEVEN) + DBaseActor::at(object).pos().x();
        if platform::call2(FUN_800668F0, scene, point.as_ptr() as u32) != 0 {
            flags |= bit;
        }
    }
    flags
}

/// Clamps the object's height into the scene floor band.
///
/// The band is `scene+0x3C - 24.0f` down to `scene+0x3C - scene+0x44`, and the
/// correction is taken from the camera height at `camera+0x8FEAC`, clamped to
/// `±7.0f`. On a correction the turn value `+0xEC` is halved toward the
/// correction, and when the correction is exactly `0.0f` the turn sign flips.
///
/// # Original
/// - Ghidra: `FUN_80112B30` at `0x80112B30` (220 bytes)
/// - Symbol: `daEnHatenaBalloon_c::fly_ydisp_check( bool )`
/// - Evidence: `work/ghidra/main-gb/export/80112b30_FUN_80112b30.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
/// * `flag` - non-zero enables the exact-zero turn flip.
///
/// # Returns
/// `1` when the height was unchanged, `0` when it was corrected (the export
/// returns `(uint)-mode >> 31`).
///
/// # Side effects
/// Writes `+0xB0` and possibly `+0xEC`.
///
/// # Safety
/// The scene and camera globals must be initialised.
///
/// # Confidence
/// medium - the arithmetic is literal; the `+0x8FEAC` camera field and the
/// `+0x3C`/`+0x44` scene fields are named from their use here and in the
/// neighbouring bodies, not by the export.
pub unsafe fn fly_ydisp_check(object: usize, flag: usize) -> u32 {
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let camera = platform::read_u32(SDA_58B0_OBJECT) as usize;
    let limit = read_f32(R2_5CBC_SEVEN);
    let mut correction = -(DaEnHatenaBalloonCamera::at(camera).unk_8feac()
        - DaEnHatenaBalloonScene::at(scene).unk_3c());
    if correction < -limit {
        correction = -limit;
    }
    if limit < correction {
        correction = limit;
    }
    let mut mode = 0;
    let floor_limit = DaEnHatenaBalloonScene::at(scene).unk_3c() - read_f32(R2_5CB0_24);
    let turn = DBaseActor::at(object).speed().y();
    if !(DBaseActor::at(object).pos().y() > floor_limit) {
        let lower =
            DaEnHatenaBalloonScene::at(scene).unk_3c() - DaEnHatenaBalloonScene::at(scene).unk_44();
        if DBaseActor::at(object).pos().y() < lower {
            DBaseActor::at(object).pos().set_y(lower);
            mode = 2;
            if turn < correction {
                DBaseActor::at(object)
                    .speed()
                    .set_y(read_f32(R2_5CD0_HALF) * correction);
            }
        }
    } else {
        DBaseActor::at(object).pos().set_y(floor_limit);
        mode = 1;
        if correction < turn {
            DBaseActor::at(object)
                .speed()
                .set_y(read_f32(R2_5CD0_HALF) * correction);
        }
    }
    if mode != 0 && flag != 0 && correction == read_f32(R2_5D10_ZERO) {
        DBaseActor::at(object).speed().set_y(-turn);
    }
    if mode != 0 {
        1
    } else {
        0
    }
}

/// Tests the `+0x7B0` vector against the object through `0x80160D10`.
///
/// # Original
/// - Ghidra: `FUN_80113260` at `0x80113260` (88 bytes)
/// - Symbol: `daEnHatenaBalloon_c::break_speed_set( void )`
/// - Evidence: `work/ghidra/main-gb/export/80113260_FUN_80113260.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`); `+0x7B0`/`+0x7B4` are the target
///   coordinates and `+0xB4` its third word.
///
/// # Returns
/// `1` when `0x80160D10` reports no hit, `0` otherwise.
///
/// # Side effects
/// One collider query with a three-word stack vector.
///
/// # Safety
/// The collider behind `0x80160D10` must be initialised.
///
/// # Confidence
/// high - the vector assembly, the `1.5f` argument and the final test are
/// literal.
pub unsafe fn break_speed_set(object: usize) -> u32 {
    let mut target = crate::platform::GuestLocal::new( [0u32; 3]);
    target[0] = DaEnHatenaBalloon::at(object).target_x().to_bits();
    target[1] = DaEnHatenaBalloon::at(object).target_y();
    target[2] = DBaseActor::at(object).pos().z().to_bits();
    let hit = call_f64_u32_u32(
        FUN_80160D10,
        read_f32(R2_5C70_1_5) as f64,
        (object + DBaseActor::OFFSET_POS) as u32,
        target.as_ptr() as u32,
    );
    if hit != 0 {
        1
    } else {
        0
    }
}

/// Bumps the `+0x7F8` retry counter and posts retry cue `0x14`.
///
/// # Original
/// - Ghidra: `FUN_801132C0` at `0x801132C0` (84 bytes)
/// - Symbol: `daEnHatenaBalloon_c::remocon_times_check( void )`
/// - Evidence: `work/ghidra/main-gb/export/801132c0_FUN_801132c0.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x7F8` and calls `0x800B3720(player, 0x14, 0)` once the counter
/// passes `2`, then pins it at `3`.
///
/// # Safety
/// The `+0x810` player slot must be resolvable by `0x800B3720`.
///
/// # Confidence
/// high - the counter, the threshold and the call are literal.
pub unsafe fn remocon_times_check(object: usize) {
    let count = DaEnHatenaBalloon::at(object).retry_count() + 1;
    DaEnHatenaBalloon::at(object).set_retry_count(count);
    if 2 < count {
        platform::call3(FUN_800B3720, DaEnHatenaBalloon::at(object).player_index(), 0x14, 0);
        DaEnHatenaBalloon::at(object).set_retry_count((3) as i32);
    }
}

/// Runs the exit only while status `0x53` is clear.
///
/// # Original
/// - Ghidra: `FUN_80113320` at `0x80113320` (140 bytes)
/// - Symbol: `daEnHatenaBalloon_c::player_out_check( void )`
/// - Evidence: `work/ghidra/main-gb/export/80113320_FUN_80113320.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
///
/// # Returns
/// `1` when the exit ran, `0` when it stayed blocked.
///
/// # Side effects
/// Calls `0x80112080`, `0x80113490`, `0x8008C380` and clears `+0x822`.
///
/// # Safety
/// The player slot must resolve through `0x8005F900`, which is tested.
///
/// # Confidence
/// high - the two guards, the three calls and the store are literal.
pub unsafe fn player_out_check(object: usize) -> u32 {
    if DaEnHatenaBalloon::at(object).entry_class() == 1 {
        return 0;
    }
    let player = platform::call1(FUN_8005F900, DaEnHatenaBalloon::at(object).player_index()) as usize;
    if player == 0 || platform::call2(FUN_80056CF0, player as u32, 0x53) != 0 {
        return 0;
    }
    crate::platform::in_frame(0x8011_2080, || break_balloon(object, 0));
    wm_balloon_burst_effect(object);
    platform::call1(FUN_8008C380, (object + DActor::OFFSET_CC) as u32);
    DaEnHatenaBalloon::at(object).set_exit_armed(0);
    1
}

/// Starts the contact chain when the player touches the entry.
///
/// While `+0x7E0` counts down the routine only decrements it. At zero, the
/// `+0xEA4` contact record of the `+0x810` player decides whether the chain
/// starts: `+0x7E0`/`+0x7E4` are armed with `0x1E`/`0x1F`, the retry cue fires,
/// and `0x80138D40`, [`anm_set`] and `0x80112F50` run in that order.
///
/// # Original
/// - Ghidra: `FUN_801133B0` at `0x801133B0` (192 bytes)
/// - Symbol: `daEnHatenaBalloon_c::remocon_shake_check( void )`
/// - Evidence: `work/ghidra/main-gb/export/801133b0_FUN_801133b0.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Counters, one sound cue and four calls.
///
/// # Safety
/// The player slot must resolve through `0x8005F900`, which is not tested
/// here (`// observed:` the export dereferences it directly).
///
/// # Confidence
/// medium - the guard, call order and constants are literal; the `+0xEA4`
/// contact record and its non-zero return are inferred from
/// `0x8005E780`'s other call sites.
pub unsafe fn remocon_shake_check(object: usize) {
    if DaEnHatenaBalloon::at(object).entry_class() == 1 {
        return;
    }
    if DaEnHatenaBalloon::at(object).contact_timer() == 0 {
        let player = platform::call1(FUN_8005F900, DaEnHatenaBalloon::at(object).player_index()) as usize;
        let contact = platform::call1(FUN_8005E780, (player + 0xEA4) as u32) as usize;
        if contact != 0 {
            DaEnHatenaBalloon::at(object).set_contact_timer(0x1E);
            DaEnHatenaBalloon::at(object).set_blink_counter((0x1F) as i32);
            crate::platform::in_frame(0x8011_32C0, || remocon_times_check(object));
            let index = (DaEnHatenaBalloon::at(object).player_index() as u8 as i8) as i32 as u32;
            platform::call5(
                FUN_800D8BB0,
                platform::read_u32(SDA_5678_WORD),
                index,
                10,
                0,
                0,
            );
            platform::call1(FUN_80138D40, player as u32);
            crate::platform::in_frame(0x8011_1D80, || anm_set(object, 1));
            platform::call1(FUN_80112F50, object as u32);
        }
    } else {
        let value = DaEnHatenaBalloon::at(object).contact_timer() - 1;
        DaEnHatenaBalloon::at(object).set_contact_timer(value);
    }
}

/// Clears the `+0x148` display record when `+0x7FC` is armed.
///
/// # Original
/// - Ghidra: `FUN_80113470` at `0x80113470` (20 bytes)
/// - Symbol: `daEnHatenaBalloon_c::ButtonPlayerColSet( void )`
/// - Evidence: `work/ghidra/main-gb/export/80113470_FUN_80113470.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8008C330` on `+0x148`.
///
/// # Safety
/// The `+0x148` record must be initialised.
///
/// # Confidence
/// high - one guard and one call.
pub unsafe fn button_player_col_set(object: usize) {
    if (DaEnHatenaBalloon::at(object).record_clear_flag()) as i32 != 1 {
        return;
    }
    platform::call1(FUN_8008C330, (object + DActor::OFFSET_CC) as u32);
}

/// Advances the lane counter and clamps the turn value.
///
/// The function first requires the ground-band test `0x80112DB0` to pass.
/// It then clears `+0x148` (unless entry class `0` and kind `2`), counts down the
/// `r13-0x5770` lane counter, runs the side-selected acceleration
/// `0x801129C0`, picks `-1.7f`/`1.7f` for side `2`/`3`, and posts
/// `0x80375188`.
///
/// # Original
/// - Ghidra: `FUN_80113500` at `0x80113500` (256 bytes)
/// - Symbol: `daEnHatenaBalloon_c::dispInFlyInitCheck( int )`
/// - Evidence: `work/ghidra/main-gb/export/80113500_FUN_80113500.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
/// * `flag` - non-zero counts the shared lane counter down.
///
/// # Returns
/// `1` when the band test passed, `0` otherwise.
///
/// # Side effects
/// Writes `+0xEC`, the shared `+0x110` lane counter, and calls five helpers.
///
/// # Safety
/// The `r13-0x5770` manager and the `+0x148` record must be initialised.
///
/// # Confidence
/// medium - every call and store is literal; the `+0x110` field is named as a
/// lane counter from its four-entry wrap in this body.
pub unsafe fn disp_in_fly_init_check(object: usize, flag: u32) -> u32 {
    if platform::call1(FUN_80112DB0, object as u32) == 0 {
        return 0;
    }
    let skip = DaEnHatenaBalloon::at(object).entry_class() == 0 && (DaEnHatenaBalloon::at(object).entry_kind()) as i32 == 2;
    if !skip {
        platform::call1(FUN_8008C330, (object + DActor::OFFSET_CC) as u32);
    }
    if flag != 0 {
        let manager = platform::read_u32(SDA_5770_OBJECT) as usize;
        let value = DaEnHatenaBalloonManager::at(manager).unk_110() - 1;
        DaEnHatenaBalloonManager::at(manager).set_unk_110(value);
        if 3 < DaEnHatenaBalloonManager::at(manager).unk_110() as u32 {
            DaEnHatenaBalloonManager::at(manager).set_unk_110(0);
        }
    }
    platform::call2(FUN_801129C0, object as u32, 1);
    match DActor::at(object).facing() {
        2 => DBaseActor::at(object).speed().set_y(f32::from_bits(platform::read_u32(R2_5C6C_NEG1_7))),
        3 => DBaseActor::at(object).speed().set_y(f32::from_bits(platform::read_u32(R2_5C68_1_7))),
        _ => {}
    }
    vcall60_1(object, 0xD4, DATA_80375188 as u32);
    1
}

/// Places the Mushroom bubble where it comes into the picture, by its number at
/// `+0x7F0`.
///
/// Projects `+0xAC` onto the scene rail with `0x80082240`, sets `+0xB0` to the
/// scene floor `+0x3C`, then offsets both coordinates per side selector
/// `+0x348`: side `2` keeps the floor, side `3` drops it by
/// `32.0f + scene+0x44`, side `0` uses the positive side, and the default is
/// the negative side. The lateral term is the rail projection plus `0.5f * scene+0x40` and the
/// `0x802F4BA8[+0x7F0]` lane offset.
///
/// # Original
/// - Ghidra: `FUN_80113600` at `0x80113600` (400 bytes)
/// - Symbol: `daEnHatenaBalloon_c::create_wait_pos_set( void )`
/// - Evidence: `work/ghidra/main-gb/export/80113600_FUN_80113600.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC` and `+0xB0`.
///
/// # Safety
/// The scene object and its `+0x3C`/`+0x40`/`+0x44` fields must be readable.
///
/// # Confidence
/// medium - the four branches and every operand are literal; the meaning of
/// `+0x348` as a side selector and of `+0x7F0` as a lane index is inferred.
pub unsafe fn create_wait_pos_set(object: usize) {
    if (DaEnHatenaBalloon::at(object).entry_kind()) as i32 != 0 {
        return;
    }
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let rail = call_f64_u32_f32(
        FUN_80082240,
        DBaseActor::at(object).pos().x() as f64,
        scene as u32,
    );
    DBaseActor::at(object).pos().set_x(rail);
    let side = DActor::at(object).facing();
    let floor = DaEnHatenaBalloonScene::at(scene).unk_3c();
    DBaseActor::at(object).pos().set_y(floor);
    let lane = read_f32(DATA_802F4BA8 + (DaEnHatenaBalloon::at(object).lane_index()) as i32 as usize * 4);
    let lateral = rail + read_f32(R2_5CD0_HALF) * DaEnHatenaBalloonScene::at(scene).unk_40();
    match side {
        2 => DBaseActor::at(object).pos().set_x(lateral + lane),
        3 => {
            DBaseActor::at(object).pos().set_x(lateral + lane);
            DBaseActor::at(object).pos().set_y(floor - (read_f32(R2_5C94_32) + DaEnHatenaBalloonScene::at(scene).unk_44()));
        }
        0 => {
            DBaseActor::at(object).pos().set_x(rail + (read_f32(R2_5C94_32) + DaEnHatenaBalloonScene::at(scene).unk_40()));
            DBaseActor::at(object).pos().set_y(floor
                    - (read_f32(R2_5C94_32)
                        + read_f32(R2_5CD0_HALF) * DaEnHatenaBalloonScene::at(scene).unk_44())
                    + lane);
        }
        _ => {
            DBaseActor::at(object).pos().set_x(rail - read_f32(R2_5C94_32));
            DBaseActor::at(object).pos().set_y(floor
                    - (read_f32(R2_5C94_32)
                        + read_f32(R2_5CD0_HALF) * DaEnHatenaBalloonScene::at(scene).unk_44())
                    + lane);
        }
    }
}

/// Per-frame update of the whole `+0x7xx` group.
///
/// Runs the side-selected acceleration once `+0x500` expires, seeds that timer
/// from `200.0f`, eases the `+0x7CC` value over `0.02f` when `+0x502` is set,
/// then runs both clamps, copies `+0x10C` to `+0xF4`, clears `+0xF0`, and runs
/// the contact and exit chains.
///
/// # Original
/// - Ghidra: `FUN_80113CC0` at `0x80113CC0` (200 bytes)
/// - Symbol: `daEnHatenaBalloon_c::executeState_Fly( void )`
/// - Evidence: `work/ghidra/main-gb/export/80113cc0_FUN_80113cc0.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x500`, `+0x10C`, `+0xF4` and `+0xF0`, and calls nine helpers.
///
/// # Safety
/// All sub-records and globals used by the helpers must be live.
///
/// # Confidence
/// medium - the call order and every store are literal; the `+0x500` timer is
/// only inferred from its `200.0f` seed and zero test.
pub unsafe fn execute_state_fly(object: usize) {
    if crate::game::layouts::DEn::at(object as usize).timer_0() == 0 {
        platform::call2(FUN_801129C0, object as u32, 0);
        let seed = read_f32(SDA_6404_200) as i32 as u16;
        crate::game::layouts::DEn::at(object as usize).set_timer_0(seed);
    }
    if crate::game::layouts::DEn::at(object as usize).timer_1() == 0 {
        platform::call1(FUN_80112810, object as u32);
    } else {
        call_f64_f64_u32(
            FUN_8015F480,
            crate::game::layouts::DaEnHatenaBalloon::at(object as usize).ease_value() as f64,
            read_f32(R2_5C64_0_02) as f64,
            (object + DBaseActor::OFFSET_SPEED + 4) as u32,
        );
    }
    platform::call2(FUN_80112B30, object as u32, 1);
    platform::call2(FUN_80112C10, object as u32, 1);
    button_player_col_set(object);
    crate::game::layouts::DBaseActor::at(object as usize).speed_target().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(object as usize).forward_speed().to_bits()));
    platform::call1(FUN_8006CD90, object as u32);
    crate::platform::in_frame(0x8011_33B0, || remocon_shake_check(object));
    crate::game::layouts::DBaseActor::at(object as usize).speed().set_z(f32::from_bits(platform::read_u32(R2_5D10_ZERO)));
    platform::call1(FUN_800955F0, object as u32);
    crate::platform::in_frame(0x8011_3320, || player_out_check(object));
}

/// Exit/landing update with side selection.
///
/// When the widened band test [`escape_dispout_check`] passes, the routine refreshes
/// the `+0x7CC` entry vector or eases it over `0.02f`, copies `+0x10C` to
/// `+0xF4` and clears `+0xF0`. While the shared exit state
/// `r13-0x5770 + 0x15C` is zero it also selects side `0`/`1` from the
/// `0x80082240` projection, resets kind `2` to `0`, and either arms `+0x7F4`
/// with `0x80375108` or records the landing with `0x80375188`.
///
/// # Original
/// - Ghidra: `FUN_80113E40` at `0x80113E40` (316 bytes)
/// - Symbol: `daEnHatenaBalloon_c::executeState_Escape( void )`
/// - Evidence: `work/ghidra/main-gb/export/80113e40_FUN_80113e40.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x348`, `+0x814`, `+0x7F4`, `+0xF4`, `+0xF0` and the `+0x148`
/// record.
///
/// # Safety
/// The scene global, the `r13-0x5770` manager and the `+0x148` record must be
/// live.
///
/// # Confidence
/// medium - every call and store is literal; the second `0x80082240` call is
/// printed with one argument in the export, so the scene pointer is passed
/// consistently with the first call.
pub unsafe fn execute_state_escape(object: usize) {
    if platform::call1(FUN_80112E80, object as u32) != 0 {
        if crate::game::layouts::DEn::at(object as usize).timer_1() == 0 {
            platform::call1(FUN_80112810, object as u32);
        } else {
            call_f64_f64_u32(
                FUN_8015F480,
                crate::game::layouts::DaEnHatenaBalloon::at(object as usize).ease_value() as f64,
                read_f32(R2_5C64_0_02) as f64,
                (object + DBaseActor::OFFSET_SPEED + 4) as u32,
            );
        }
        crate::game::layouts::DBaseActor::at(object as usize).speed_target().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(object as usize).forward_speed().to_bits()));
        crate::game::layouts::DBaseActor::at(object as usize).speed().set_z(f32::from_bits(platform::read_u32(R2_5D10_ZERO)));
        platform::call1(FUN_8006CD90, object as u32);
        platform::call1(FUN_800955F0, object as u32);
    }
    let manager = platform::read_u32(SDA_5770_OBJECT) as usize;
    if DaEnHatenaBalloonManager::at(manager).unk_15c() == 0 {
        let scene = platform::read_u32(SDA_5880_PTR) as usize;
        let projection = call_f64_u32_f32(
            FUN_80082240,
            crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
            scene as u32,
        );
        if (projection as f64) < crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64 {
            crate::game::layouts::DActor::at(object as usize).set_facing(0);
        } else {
            crate::game::layouts::DActor::at(object as usize).set_facing(1);
        }
        if (crate::game::layouts::DaEnHatenaBalloon::at(object as usize).entry_kind() as i32) == 2 {
            crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_entry_kind(0);
        }
        if platform::call1(FUN_80112DB0, object as u32) == 0 {
            crate::game::layouts::DaEnHatenaBalloon::at(object as usize).set_landing_armed(1);
            vcall60_1(object, 0xD4, DATA_80375108 as u32);
        } else {
            platform::call1(FUN_8008C330, (object + DActor::OFFSET_CC) as u32);
            vcall60_1(object, 0xD4, DATA_80375188 as u32);
        }
    }
    button_player_col_set(object);
    crate::platform::in_frame(0x8011_3320, || player_out_check(object));
}

/// Notifies the owner and runs both movement clamps.
///
/// # Original
/// - Ghidra: `FUN_80113FA0` at `0x80113FA0` (96 bytes)
/// - Symbol: `daEnHatenaBalloon_c::executeState_HipAttack( void )`
/// - Evidence: `work/ghidra/main-gb/export/80113fa0_FUN_80113fa0.c`
///
/// # Arguments
/// * `object` - item balloon (`daEnHatenaBalloon_c`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`player_set`], posts `0x80375248` through slot `+0xD4`, then calls
/// `0x80112B30` and `0x80112C10` with flag `1`.
///
/// # Safety
/// `object` and its sub-records must be live.
///
/// # Confidence
/// high - the four calls and the record pointer are literal; the export
/// prints `FUN_80112120()` without its argument.
pub unsafe fn execute_state_hip_attack(object: usize) {
    let _ = crate::platform::in_frame(0x8011_2120, || player_set(object));
    vcall60_1(object, 0xD4, DATA_80375248 as u32);
    platform::call2(FUN_80112B30, object as u32, 1);
    platform::call2(FUN_80112C10, object as u32, 1);
}

/// Evaluates the bounding-box gate used by `0x80110B60`.
///
/// Returns the ground query for `other + 0x38F` when `x` lies in
/// `[0.0, 8192.0)` and `y` in the same interval, else `0`.
///
/// # Original
/// - Ghidra: `FUN_80110B10` at `0x80110B10` (72 bytes)
/// - Symbol: `daEnHatenaBalloon_c::ccLineCheck( float, float )`
/// - Evidence: `work/ghidra/main-gb/export/80110b10_FUN_80110b10.c`
///
/// # Arguments
/// * `x`, `y` - the two probe coordinates, promoted to `f64` by the EABI.
/// * `other` - object whose `+0x38F` byte (ground kind) is queried.
///
/// # Returns
/// The `0x800767F0` ground query, or `0`.
///
/// # Side effects
/// One ground query when both coordinates are inside the box.
///
/// # Safety
/// `other` must be live; `+0x38F` is read as a byte.
///
/// # Confidence
/// medium - the two clamps and the forwarded byte are literal; the export drops
/// the third argument of the first self-call, which is restored from the three
/// other call sites in `0x80110B60`.
pub unsafe fn cc_line_check(x: f64, y: f64, other: usize) -> u32 {
    let upper = read_f32(W100_R2_5CE8_8192) as f64;
    let lower = read_f32(R2_5D10_ZERO) as f64;
    if upper <= x || x < lower {
        return 0;
    }
    // observed 0x80110B34..0x80110B44: `fcmpo` + `cror`, so an unordered y
    // falls through to the call.
    if upper <= y || y < lower {
        return 0;
    }
    // observed 0x80110B54: a tail call with f1/f2 still `x`/`y`
    // (`dBc_c::checkWireNet(float, float, unsigned char)`).
    crate::platform::guest_fn!(FUN_800767F0, fn(u32, f64, f64) -> u32)(
        DActor::at(other).layer() as u32,
        x,
        y,
    )
}

/// Snapshots the actor's position into the controller when the contact gate is
/// open.
///
/// The gate opens when `other`'s layer (`+0x38F`) is not zero, when its `+0xB4`
/// depth and `+0x821` side disagree, or when none of the action bits
/// `0x20000`/`0x40000`/`0x80000`/`0x100000` of `+0x10D8` are set; in every case
/// `other + 0x800` must be zero. The passed position is written to
/// `+0x7B0..+0x7B8` through `0x801117A0`, then clamped so that it never sits
/// further than `8.0` in front of the scene collider's `+0x44` entry.
///
/// # Original
/// - Ghidra: `FUN_80110CA0` at `0x80110CA0` (316 bytes)
/// - Symbol: `daEnHatenaBalloon_c::PlYsHitCheck( dActor_c*, daEnHatenaBalloon_c* )`
/// - Evidence: `work/ghidra/main-gb/export/80110ca0_FUN_80110ca0.c`
///
/// # Arguments
/// * `this` - item balloon receiving `+0x7B0..+0x7B8`.
/// * `actor` - actor whose position and name supply the record.
/// * `other` - object owning the `+0x38F`/`+0x800`/`+0x821` gate fields.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three position words plus the optional X clamp; one position copy, one name
/// query and one `0x801117A0` call.
///
/// # Safety
/// All three pointers must be live; `+0x10D8` and `+0x800` are read as words.
///
/// # Confidence
/// medium - every test and store is literal; the first character of the object
/// name is forwarded as the player index, and `0x8006CED0` is called with the
/// actor restored from the caller `0x801111B0`.
pub unsafe fn pl_ys_hit_check(this: usize, actor: usize, other: usize) {
    let depth = DaEnHatenaBalloonActor::at(actor).unk_b4();
    let action = DaEnHatenaBalloonActor::at(actor).unk_10d8();
    let zero = read_f32(R2_5D10_ZERO);
    let gate = DaEnHatenaBalloonOther::at(other).unk_38f() != 0
        || ((depth <= zero || DaEnHatenaBalloonOther::at(other).unk_821() != 2)
            && (zero <= depth || DaEnHatenaBalloonOther::at(other).unk_821() != 1))
        || ((action & 0x20000) == 0
            && (action & 0x40000) == 0
            && (action & 0x80000) == 0
            && (action & 0x100000) == 0);
    if !gate || DaEnHatenaBalloonOther::at(other).unk_800() != 0 {
        return;
    }
    let mut frame = crate::platform::GuestLocal::new( [0u32; 4]);
    w100_read_position(frame.as_mut_ptr(), actor);
    let name = vcall60_0(actor, 0x6C) as usize;
    let mut record = crate::platform::GuestLocal::new( [0u32; 3]);
    crate::platform::in_frame(0x8011_17A0, || hipattackhit(
        record.as_mut_ptr() as usize,
        other,
        platform::read_u8(name) as i8,
        frame.as_ptr() as usize,
    ));
    crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_target_x(f32::from_bits(record[0]));
    crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_target_y(record[1]);
    crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_target_z(record[2]);
    // observed: `-8000.0` is the "unset" sentinel for the rail entry.
    let sentinel = read_f32(R2_5CE4_NEG8000);
    let entry = read_f32(platform::read_u32(SDA_5940_OBJECT) as usize + 0x44);
    if sentinel != entry && entry <= read_f32(R2_5CF0_EIGHT) + crate::game::layouts::DBaseActor::at(this as usize).pos().x() {
        crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_target_x(entry - read_f32(R2_5CEC_SIXTEEN));
    }
}

/// Sweeps a box around `position` through the collision probes.
///
/// The actor's bounding box (`+0x760..+0x788`) and position are replaced with
/// the `dx`/`dz` box scaled by `0x1000`, four probes are run, and both the box
/// and the position are restored. `mask` disables individual probes: bit `2`
/// the ceiling, bit `1` the floor, bit `4` the `-1.0` wall and bit `8` the
/// `1.0` wall. Each probe counts as a hit when its query succeeds and its
/// surface kind is not `3`.
///
/// # Original
/// - Ghidra: `FUN_801121B0` at `0x801121B0` (652 bytes)
/// - Symbol: `daEnHatenaBalloon_c::pointBgCheck( const mVec3_c&, unsigned long, unsigned long, unsigned long )`
/// - Evidence: `work/ghidra/main-gb/export/801121b0_FUN_801121b0.c`
///
/// # Arguments
/// * `actor` - actor whose box and position are temporarily replaced.
/// * `position` - three-float probe position.
/// * `dx`, `dz` - half extents, truncated to the signed `char` the export uses.
/// * `mask` - probe-disable bit set.
///
/// # Returns
/// `1` when any enabled probe reports a non-`3` surface, else `0`.
///
/// # Side effects
/// Twelve box words and three position words are written and then restored;
/// four collision queries run in between.
///
/// # Safety
/// `actor` must own a live collision shape at `+0x1EC`; `position` must hold
/// three readable floats.
///
/// # Confidence
/// medium - the box stores, the probe order and the restore are literal; the
/// register-save prologue `0x802DCD5C` is not reproduced, it only re-exposes
/// the declared arguments.
pub unsafe fn point_bg_check(
    actor: usize,
    position: usize,
    dx: i32,
    dz: i32,
    mask: u32,
) -> u32 {
    let mut saved_box = [0u32; 12];
    let mut index = 0;
    while index < 12 {
        saved_box[index] = crate::game::layouts::DBaseActor::at(actor).arr_75c(index);
        index += 1;
    }
    let saved_x = crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits();
    let saved_y = crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits();
    let saved_z = crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits();
    // observed 0x801121C4/0x801121CC and 0x801121D0/0x801121E4: `neg` runs on the
    // 32-bit argument before `extsb`, so the byte 0x80 negates to itself.
    let neg_dx = (dx.wrapping_neg() as i8 as i32) << 12;
    let neg_dz = (dz.wrapping_neg() as i8 as i32) << 12;
    let dx = (dx as i8 as i32) << 12;
    let dz = (dz as i8 as i32) << 12;
    DaEnHatenaBalloonC::at(actor).set_unk_760(neg_dx as u32);
    DaEnHatenaBalloonC::at(actor).set_unk_764(dx as u32);
    DaEnHatenaBalloonC::at(actor).set_unk_768(dz as u32);
    DaEnHatenaBalloonC::at(actor).set_unk_770(neg_dx as u32);
    DaEnHatenaBalloonC::at(actor).set_unk_774(dx as u32);
    DaEnHatenaBalloonC::at(actor).set_unk_778(neg_dz as u32);
    DaEnHatenaBalloonC::at(actor).set_unk_780(neg_dz as u32);
    DaEnHatenaBalloonC::at(actor).set_unk_784(dz as u32);
    DaEnHatenaBalloonC::at(actor).set_unk_788(dx as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(platform::read_u32(position)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(DaEnHatenaBalloonPosition::at(position).unk_4().to_bits()));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(DaEnHatenaBalloonPosition::at(position).unk_8().to_bits()));
    let mut hit = 0u32;
    if mask & 2 == 0
        && platform::call1(FUN_8006DB30, (actor + DActor::OFFSET_BC) as u32) != 0
        && platform::call1(FUN_80070720, (actor + DActor::OFFSET_BC) as u32) != 3
    {
        hit = 1;
    }
    if mask & 1 == 0
        && platform::call2(FUN_8006EF40, (actor + DActor::OFFSET_BC) as u32, 0) != 0
        && platform::call1(W100_FUN_80070730, (actor + DActor::OFFSET_BC) as u32) != 3
    {
        hit = 1;
    }
    if mask & 4 == 0 {
        let mut wall = crate::platform::GuestLocal::new( read_f32(W100_R2_5CC4_NEG1));
        if platform::call2(
            FUN_8006FA40,
            (actor + DActor::OFFSET_BC) as u32,
            (wall.as_mut_ptr() as *mut f32) as u32,
        ) != 0
            && platform::call2(W100_FUN_80070740, (actor + DActor::OFFSET_BC) as u32, 1) != 3
        {
            // observed: `-(uVar8 | 4) >> 31` is always `1` for a signed shift.
            hit = 1;
        }
    }
    if mask & 8 == 0 {
        let mut wall = crate::platform::GuestLocal::new( read_f32(R2_5D0C_ONE));
        if platform::call2(
            FUN_8006FA40,
            (actor + DActor::OFFSET_BC) as u32,
            (wall.as_mut_ptr() as *mut f32) as u32,
        ) != 0
            && platform::call2(W100_FUN_80070740, (actor + DActor::OFFSET_BC) as u32, 0) != 3
        {
            hit = 1;
        }
    }
    index = 0;
    while index < 12 {
        crate::game::layouts::DBaseActor::at(actor).set_arr_75c(index, saved_box[index]);
        index += 1;
    }
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(saved_x));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(saved_y));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(saved_z));
    hit
}

/// Mushroom bubble: chooses its up-and-down speed.
///
/// The half-width of the rail entry (`0.5 * scene[+0x44]`) is scaled by
/// `0.125` and used as the `6.0`/`7.0` distance unit. Inside the inner band the
/// side flips only when the inferred roll is below `0.7`, and outside the outer
/// band only when it is below `0.5`. `+0x81E` toggles and seeds `+0x7CC` with
/// `+-0.4`; the result is stored in `+0x820` and `+0x502` (`100`, or `0x96`
/// when the actor is on the wrong side of the rail centre).
///
/// # Original
/// - Ghidra: `FUN_80112810` at `0x80112810` (428 bytes)
/// - Symbol: `daEnHatenaBalloon_c::fly_yspeed_set( void )`
/// - Evidence: `work/ghidra/main-gb/export/80112810_FUN_80112810.c`
///
/// # Arguments
/// * `this` - item balloon.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x81E`, `+0x7CC`, `+0x820` and the `+0x502` halfword.
///
/// # Safety
/// `this` must be live and the scene global must hold a rail object.
///
/// # Confidence
/// medium - all comparisons and stores are literal; the value compared with
/// `0.5`/`0.7` comes from a callee the export declares `void`, so it is
/// modelled as an inferred roll.
pub unsafe fn fly_yspeed_set(this: usize) {
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let half = read_f32(R2_5CD0_HALF) * DaEnHatenaBalloonScene::at(scene).unk_44();
    let centre = DaEnHatenaBalloonScene::at(scene).unk_3c() - half;
    let span = half * read_f32(W100_R2_5CAC_0_125);
    let distance = ((read_f32(R2_5CEC_SIXTEEN)
        + crate::game::layouts::DBaseActor::at(this as usize)
            .pos()
            .y()) as f64
        - centre as f64)
        .abs() as f32 as f64;
    let roll = w100_float_probe();
    let mut flip = false;
    if !(distance < (read_f32(W100_R2_5CF8_SIX) * span) as f64) {
        if !(distance < (read_f32(R2_5CBC_SEVEN) * span) as f64) {
            flip = true;
        } else if roll < read_f32(W100_R2_5CA8_0_7) as f64 {
            flip = true;
        }
    } else if roll < read_f32(R2_5CD0_HALF) as f64 {
        flip = true;
    }
    if crate::game::layouts::DaEnHatenaBalloon::at(this as usize).side_toggle() == 0 {
        crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_side_toggle(1);
        crate::game::layouts::DaEnHatenaBalloon::at(this as usize)
            .set_ease_value(-read_f32(W100_SDA_6400_0_4));
    } else {
        crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_side_toggle(0);
        crate::game::layouts::DaEnHatenaBalloon::at(this as usize)
            .set_ease_value(read_f32(W100_SDA_6400_0_4));
    }
    let position = crate::game::layouts::DBaseActor::at(this as usize)
        .pos()
        .y();
    if flip {
        crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_flip_flag(1);
        let mut timer = 100u16;
        if crate::game::layouts::DaEnHatenaBalloon::at(this as usize).side_toggle() == 0 {
            if (position as f64) < centre as f64 {
                timer = 0x96;
            }
        } else if (centre as f64) < position as f64 {
            timer = 0x96;
        }
        crate::game::layouts::DEn::at(this as usize).set_timer_1(timer);
    } else {
        let mut timer = 100u16;
        if crate::game::layouts::DaEnHatenaBalloon::at(this as usize).side_toggle() == 0 {
            if (centre as f64) < position as f64 {
                timer = 0x96;
            }
        } else if (position as f64) < centre as f64 {
            timer = 0x96;
        }
        crate::game::layouts::DEn::at(this as usize).set_timer_1(timer);
    }
}

/// Mushroom bubble: chooses its sideways speed.
///
/// With `flag` clear it first compares the X distance to `0.5 * scene[+0x40]`
/// projected through `0x80082240`, using `3.0`/`5.0` units of a sixth of that
/// offset and the same inferred roll; on a hit `+0x10C` becomes `+-0.4`
/// pointing away from the rail. Otherwise `+0x10C` is `-0.4` when the roll is
/// at least `0.3`, else `0.4`.
///
/// # Original
/// - Ghidra: `FUN_801129C0` at `0x801129C0` (356 bytes)
/// - Symbol: `daEnHatenaBalloon_c::fly_xspeed_set( bool )`
/// - Evidence: `work/ghidra/main-gb/export/801129c0_FUN_801129c0.c`
///
/// # Arguments
/// * `this` - item balloon.
/// * `flag` - non-zero to skip the distance branch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10C`.
///
/// # Safety
/// `+0xAC` must be readable and the scene global must hold a rail object.
///
/// # Confidence
/// medium - the thresholds and the final sign choice are literal; the roll
/// callee is declared `void` in the export.
pub unsafe fn fly_xspeed_set(this: usize, flag: u32) {
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let limit = read_f32(W100_R2_5CA4_0_4);
    if flag == 0 {
        let half = read_f32(R2_5CD0_HALF) * DaEnHatenaBalloonScene::at(scene).unk_40();
        let projected = call_f64_u32_f32(
            FUN_80082240,
            crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .x() as f64,
            scene as u32,
        );
        let target = (half as f64 + projected as f64) as f32;
        let span = (half / read_f32(W100_R2_5CF8_SIX)) as f32;
        let distance = ((crate::game::layouts::DBaseActor::at(this as usize)
            .pos()
            .x() as f64)
            - target as f64)
            .abs() as f32 as f64;
        let roll = w100_float_probe();
        let mut steer = false;
        if !(distance < (read_f32(R2_5CC0_THREE) * span) as f64) {
            if !(distance < (read_f32(R2_5CB4_FIVE) * span) as f64) {
                steer = true;
            } else if roll < read_f32(W100_R2_5CA8_0_7) as f64 {
                steer = true;
            }
        } else if roll < read_f32(R2_5CD0_HALF) as f64 {
            steer = true;
        }
        if steer {
            crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(
                if !(crate::game::layouts::DBaseActor::at(this).pos().x() < target) {
                    -limit
                } else {
                    limit
                },
            );
            return;
        }
    }
    let roll = w100_float_probe();
    if roll < read_f32(W100_R2_5CA0_0_8) as f64 || flag != 0 {
        if !(roll < read_f32(W100_R2_5C9C_0_3) as f64) {
            crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(-limit);
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(limit);
        }
    }
}

/// Clamps the actor to the rail and returns whether it moved.
///
/// The X offset to the rail projection (`0x80111F00`) is clamped to `+-7.0`;
/// when the actor is left of `projected + 16` it is snapped to
/// `scene[+0x38] + 16`, and when it is past `(projected + scene[+0x40]) - 16` to
/// that bound, each with a `0.5`-scaled speed correction. A final `ABS < 0.4` test forces the
/// minimum `+-0.4` speed.
///
/// # Original
/// - Ghidra: `FUN_80112C10` at `0x80112C10` (408 bytes)
/// - Symbol: `daEnHatenaBalloon_c::fly_xdisp_check( bool )`
/// - Evidence: `work/ghidra/main-gb/export/80112c10_FUN_80112c10.c`
///
/// # Arguments
/// * `this` - item balloon.
/// * `flag` - non-zero to enable the minimum-speed overrides.
///
/// # Returns
/// `1` when the actor was clamped on either side, else `0`.
///
/// # Side effects
/// May write `+0xAC` and `+0x10C`.
///
/// # Safety
/// The scene global must hold a rail object.
///
/// # Confidence
/// medium - the clamps and stores are literal; the third `0x80082240` call
/// omits its argument in the export and reuses `+0xAC`.
pub unsafe fn fly_xdisp_check(this: usize, flag: u32) -> u32 {
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let limit = read_f32(R2_5CBC_SEVEN);
    let projected = call_f64_u32_f32(
        FUN_80082240,
        crate::game::layouts::DBaseActor::at(this as usize)
            .pos()
            .x() as f64,
        scene as u32,
    );
    let camera = crate::platform::guest_fn!(0x8011_1F00usize, fn(usize) -> f32)(this) as f32;
    let delta = -((camera - projected) as f32) as f64;
    let mut offset = delta;
    if delta < -(limit as f64) {
        offset = -(limit as f64);
    }
    if (limit as f64) < offset {
        offset = limit as f64;
    }
    let mut moved = 0u32;
    let projected = call_f64_u32_f32(
        FUN_80082240,
        crate::game::layouts::DBaseActor::at(this as usize)
            .pos()
            .x() as f64,
        scene as u32,
    );
    if !(crate::game::layouts::DBaseActor::at(this as usize)
        .pos()
        .x()
        < read_f32(R2_5CEC_SIXTEEN) + projected)
    {
        let half = DaEnHatenaBalloonScene::at(scene).unk_40();
        let projected = call_f64_u32_f32(
            FUN_80082240,
            crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .x() as f64,
            scene as u32,
        );
        if (projected + half) - read_f32(R2_5CEC_SIXTEEN)
            < crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .x()
        {
            let half = DaEnHatenaBalloonScene::at(scene).unk_40();
            let projected = call_f64_u32_f32(
                FUN_80082240,
                crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .x() as f64,
                scene as u32,
            );
            moved = 2;
            crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .set_x(((projected + half) as f32) - read_f32(R2_5CEC_SIXTEEN));
            if offset < crate::game::layouts::DBaseActor::at(this as usize).forward_speed() as f64 {
                crate::game::layouts::DBaseActor::at(this as usize)
                    .set_forward_speed(read_f32(R2_5CD0_HALF) * offset as f32);
            }
        }
    } else {
        moved = 1;
        crate::game::layouts::DBaseActor::at(this as usize)
            .pos()
            .set_x((read_f32(R2_5CEC_SIXTEEN) + DaEnHatenaBalloonScene::at(scene).unk_38()) as f32);
        if (crate::game::layouts::DBaseActor::at(this as usize).forward_speed() as f64) < offset {
            crate::game::layouts::DBaseActor::at(this as usize)
                .set_forward_speed(read_f32(R2_5CD0_HALF) * offset as f32);
        }
    }
    if moved != 0 && flag != 0 && (offset.abs() as f32) < read_f32(W100_R2_5CA4_0_4) {
        if moved == 1 {
            crate::game::layouts::DBaseActor::at(this as usize)
                .set_forward_speed(read_f32(W100_R2_5CA4_0_4));
        } else {
            crate::game::layouts::DBaseActor::at(this as usize)
                .set_forward_speed(read_f32(W100_R2_5C98_NEG0_4));
        }
    }
    (moved != 0) as u32
}

/// Tests whether the actor is inside the narrow rail box.
///
/// The Y interval is `[scene[+0x3C] - scene[+0x44], scene[+0x3C] - 24]` and the
/// X interval is `[projected + 16, projected + scene[+0x40] - 16]`.
///
/// # Original
/// - Ghidra: `FUN_80112DB0` at `0x80112DB0` (200 bytes)
/// - Symbol: `daEnHatenaBalloon_c::fly_dispin_check( void )`
/// - Evidence: `work/ghidra/main-gb/export/80112db0_FUN_80112db0.c`
///
/// # Arguments
/// * `this` - actor whose `+0xAC`/`+0xB0` position is tested.
///
/// # Returns
/// `1` inside the box, else `0`.
///
/// # Side effects
/// Two projection queries; no writes.
///
/// # Safety
/// The scene global must hold a rail object.
///
/// # Confidence
/// medium - all four bounds are literal; the second `0x80082240` call omits its
/// scene argument and is restored from the first.
pub unsafe fn fly_dispin_check(this: usize) -> u32 {
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let top = DaEnHatenaBalloonScene::at(scene).unk_3c();
    if crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= top - read_f32(R2_5CB0_24)
        && top - DaEnHatenaBalloonScene::at(scene).unk_44() <= crate::game::layouts::DBaseActor::at(this as usize).pos().y()
    {
        let projected =
            call_f64_u32_f32(FUN_80082240, crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64, scene as u32);
        // observed 0x80112E14 `fadds`: the sum is rounded to single before the compare.
        if crate::platform::fadds(read_f32(R2_5CEC_SIXTEEN) as f64, projected as f64) as f64 <= crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64 {
            let half = DaEnHatenaBalloonScene::at(scene).unk_40();
            let projected =
                call_f64_u32_f32(FUN_80082240, crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64, scene as u32);
            if crate::game::layouts::DBaseActor::at(this as usize).pos().x() <= (projected + half) - read_f32(R2_5CEC_SIXTEEN) {
                return 1;
            }
        }
    }
    0
}

/// Tests whether the actor is inside the wide rail box.
///
/// Same shape as [`fly_dispin_check`] with a `32.0` margin on both Y bounds and a
/// `48.0` margin on both X bounds.
///
/// # Original
/// - Ghidra: `FUN_80112E80` at `0x80112E80` (204 bytes)
/// - Symbol: `daEnHatenaBalloon_c::escape_dispout_check( void )`
/// - Evidence: `work/ghidra/main-gb/export/80112e80_FUN_80112e80.c`
///
/// # Arguments
/// * `this` - actor whose `+0xAC`/`+0xB0` position is tested.
///
/// # Returns
/// `1` inside the box, else `0`.
///
/// # Side effects
/// Two projection queries; no writes.
///
/// # Safety
/// The scene global must hold a rail object.
///
/// # Confidence
/// medium - both margins are literal; the second `0x80082240` call omits its
/// scene argument and is restored from the first.
pub unsafe fn escape_dispout_check(this: usize) -> u32 {
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let top = DaEnHatenaBalloonScene::at(scene).unk_3c();
    if crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= read_f32(R2_5C94_32) + top
        && (top - DaEnHatenaBalloonScene::at(scene).unk_44()) - read_f32(R2_5C94_32) <= crate::game::layouts::DBaseActor::at(this as usize).pos().y()
    {
        let projected =
            call_f64_u32_f32(FUN_80082240, crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64, scene as u32);
        if (projected as f64 - read_f32(W100_R2_5C90_48) as f64) <= crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64 {
            let half = DaEnHatenaBalloonScene::at(scene).unk_40();
            let projected =
                call_f64_u32_f32(FUN_80082240, crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64, scene as u32);
            if crate::game::layouts::DBaseActor::at(this as usize).pos().x() <= read_f32(W100_R2_5C90_48) + ((projected + half) as f32) {
                return 1;
            }
        }
    }
    0
}

/// Nudges the background toward the actor's lane while the two disagree.
///
/// When the actor is behind the background the X accumulator `+0xE8` and the
/// speed `+0x10C` are stepped down, otherwise up; the Y pair `+0xEC`/`+0x7CC`
/// follows the same rule against `+0xB0 + 16`. Bit `0x40` of the global flag
/// word selects the larger `0.63`/`2.52` and `0.42`/`1.26` steps instead of
/// `0.45`/`1.8` and `0.3`/`0.9`.
///
/// # Original
/// - Ghidra: `FUN_80112F50` at `0x80112F50` (776 bytes)
/// - Symbol: `daEnHatenaBalloon_c::remocon_speed_set( void )`
/// - Evidence: `work/ghidra/main-gb/export/80112f50_FUN_80112f50.c`
///
/// # Arguments
/// * `this` - item balloon.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0x10C` and `+0x7CC`, but only when the
/// `0x80064740` probe succeeds.
///
/// # Safety
/// `this` must be live and `0x80064740` must accept `(this, 20-byte frame)`.
///
/// # Confidence
/// high - every comparison, constant and store is literal; only the repeated
/// branch shape is factored into one helper.
pub unsafe fn remocon_speed_set(this: usize) {
    let mut frame = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 5]);
    let other = platform::call2(W100_FUN_80064740, this as u32, frame.as_mut_ptr() as u32) as usize;
    if other == 0 {
        return;
    }
    if platform::read_u32(W100_SDA_5700_FLAGS) & 0x40 != 0 {
        // observed: the diagonal pair uses 0.63/2.52 and 0.42/1.26.
        let x_direction = if DBaseActor::at(other).pos().x()
            > crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .x()
        {
            1
        } else {
            -1
        };
        w100_rail_step(
            this,
            0xE8,
            0x10C,
            W100_R2_5C84_2_52,
            W100_R2_5C80_0_63,
            W100_R2_5C8C_1_26,
            W100_R2_5C88_0_42,
            x_direction,
        );
        let y_direction = if DBaseActor::at(other).pos().y()
            > read_f32(R2_5CEC_SIXTEEN)
                + crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .y()
        {
            1
        } else {
            -1
        };
        w100_rail_step(
            this,
            0xEC,
            0x7CC,
            W100_R2_5C84_2_52,
            W100_R2_5C80_0_63,
            W100_R2_5C8C_1_26,
            W100_R2_5C88_0_42,
            y_direction,
        );
    } else {
        let x_direction = if DBaseActor::at(other).pos().x()
            > crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .x()
        {
            1
        } else {
            -1
        };
        w100_rail_step(
            this,
            0xE8,
            0x10C,
            W100_R2_5C78_1_8,
            W100_R2_5C74_0_45,
            W100_R2_5C7C_0_9,
            W100_R2_5C9C_0_3,
            x_direction,
        );
        let y_direction = if DBaseActor::at(other).pos().y()
            > read_f32(R2_5CEC_SIXTEEN)
                + crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .y()
        {
            1
        } else {
            -1
        };
        w100_rail_step(
            this,
            0xEC,
            0x7CC,
            W100_R2_5C78_1_8,
            W100_R2_5C74_0_45,
            W100_R2_5C7C_0_9,
            W100_R2_5C9C_0_3,
            y_direction,
        );
    }
}

/// Starts the Mushroom bubble's arrival: keeps its position, waits `10` frames and
/// picks the edge it comes from by the scroll direction.
///
/// Copies the position to `+0x798`, arms the `10`-frame timer `+0x500`, seeds
/// the speeds (`+0x114`/`+0xEC`/`+0x10C` zero, `+0x118` `-4.0`, `+0x11C`
/// `0.02`), takes the next lane index from the course manager (`+0x110`,
/// wrapping at four) into `+0x7F0`, derives the side byte `+0x348` from the
/// camera's `+0x90079` mode, and bumps the lane counter.
///
/// # Original
/// - Ghidra: `FUN_80113790` at `0x80113790` (424 bytes)
/// - Symbol: `daEnHatenaBalloon_c::initializeState_DispFlyWait( void )`
/// - Evidence: `work/ghidra/main-gb/export/80113790_FUN_80113790.c`
///
/// # Arguments
/// * `this` - item balloon.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ten field writes, one `0x80113600` call and one increment in the course
/// manager.
///
/// # Safety
/// `this` must be live and the camera/course globals must hold live objects.
///
/// # Confidence
/// high - all four side values, the lane wrap at four and the stores are
/// literal.
pub unsafe fn initialize_state_disp_fly_wait(this: usize) {
    let zero = read_f32(R2_5D10_ZERO);
    DaEnHatenaBalloon::at(this as usize).checkpoint_pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits()));
    DaEnHatenaBalloon::at(this as usize).checkpoint_pos().set_y(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits()));
    DaEnHatenaBalloon::at(this as usize).checkpoint_pos().set_z(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits()));
    crate::game::layouts::DEn::at(this as usize).set_timer_0(10);
    crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(read_f32(R2_5D04_NEG4));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(R2_5C64_0_02));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(zero);
    let course = platform::read_u32(SDA_5770_OBJECT) as usize;
    let mut lane = DaEnHatenaBalloonCourse::at(course).unk_110();
    if lane > 3 {
        DaEnHatenaBalloonCourse::at(course).set_unk_110(0);
        lane = 0;
    }
    crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_lane_index(lane);
    if crate::game::layouts::DaEnHatenaBalloon::at(this as usize).landing_armed() == 0 {
        let camera = platform::read_u32(SDA_58B0_OBJECT) as usize;
        let mode = DaEnHatenaBalloonCamera::at(camera).unk_90079();
        if crate::game::layouts::DaEnHatenaBalloon::at(this as usize).entry_kind() == 0 {
            let side = match mode {
                1 => 2,
                0 => 0,
                3 => 3,
                _ => 1,
            };
            crate::game::layouts::DActor::at(this as usize).set_facing(side);
        } else if mode == 1 || mode == 3 {
            let scene = platform::read_u32(SDA_5880_PTR) as usize;
            let centre = DaEnHatenaBalloonScene::at(scene).unk_3c() - read_f32(R2_5CD0_HALF) * DaEnHatenaBalloonScene::at(scene).unk_44();
            crate::game::layouts::DActor::at(this as usize).set_facing(if centre <= crate::game::layouts::DBaseActor::at(this as usize).pos().y() { 2 } else { 3 });
        } else {
            let scene = platform::read_u32(SDA_5880_PTR) as usize;
            let half = read_f32(R2_5CD0_HALF) * DaEnHatenaBalloonScene::at(scene).unk_40();
            let projected =
                call_f64_u32_f32(FUN_80082240, crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64, scene as u32);
            crate::game::layouts::DActor::at(this as usize).set_facing(if (half + projected) <= crate::game::layouts::DBaseActor::at(this as usize).pos().x() {
                    0
                } else {
                    1
                });
        }
    }
    crate::platform::in_frame(0x8011_3600, || create_wait_pos_set(this));
    DaEnHatenaBalloonCourse::at(course).set_unk_110(DaEnHatenaBalloonCourse::at(course).unk_110() + 1);
}

/// Per-frame background update; snaps the actor back onto the rail when the
/// lane timer expires.
///
/// In variant `2` it first runs the rail clamp and the lane push. After the
/// `0x80113600` step, when `+0x500` has counted down it pushes the actor off
/// the rail (`32.0` outside either Y bound) and, on that path, posts the `0x80375148`
/// lane-switch record.
///
/// # Original
/// - Ghidra: `FUN_80113950` at `0x80113950` (348 bytes)
/// - Symbol: `daEnHatenaBalloon_c::executeState_DispFlyWait( void )`
/// - Evidence: `work/ghidra/main-gb/export/80113950_FUN_80113950.c`
///
/// # Arguments
/// * `this` - item balloon.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0xB0`/`+0xAC`; one virtual `+0xD4` post.
///
/// # Safety
/// `+0x60` must hold the event vtable and the scene global a rail object.
///
/// # Confidence
/// high - the timer test, both snap distances and the posted record are
/// literal.
pub unsafe fn execute_state_disp_fly_wait(this: usize) {
    if crate::game::layouts::DaEnHatenaBalloon::at(this as usize).entry_kind() == 2 {
        crate::platform::in_frame(0x8011_2C10, || fly_xdisp_check(this, 1));
        fly_ydisp_check(this, 1);
    }
    crate::platform::in_frame(0x8011_3600, || create_wait_pos_set(this));
    if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 {
        let scene = platform::read_u32(SDA_5880_PTR) as usize;
        if crate::game::layouts::DaEnHatenaBalloon::at(this as usize).entry_kind() == 0 {
            let side = crate::game::layouts::DActor::at(this as usize).facing();
            if side.wrapping_sub(2) < 2 {
                fly_ydisp_check(this, 0);
                if side == 2 {
                    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y((read_f32(R2_5C94_32) + DaEnHatenaBalloonScene::at(scene).unk_3c()) as f32);
                } else {
                    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(((DaEnHatenaBalloonScene::at(scene).unk_3c() - DaEnHatenaBalloonScene::at(scene).unk_44()) as f32)
                            - read_f32(R2_5C94_32));
                }
            } else if side < 2 {
                crate::platform::in_frame(0x8011_2C10, || fly_xdisp_check(this, 0));
                if side == 0 {
                    let half = DaEnHatenaBalloonScene::at(scene).unk_40();
                    let projected =
                        call_f64_u32_f32(FUN_80082240, crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64, scene as u32);
                    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x((read_f32(R2_5C94_32) as f64 + (projected + half) as f64) as f32);
                } else {
                    let projected =
                        call_f64_u32_f32(FUN_80082240, crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64, scene as u32);
                    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x((projected - read_f32(R2_5C94_32)) as f32);
                }
            }
        }
        vcall60_1(this, 0xD4, W100_DATA_80375148 as u32);
    }
}

/// Applies the per-side steering and refresh after the lane push.
///
/// For side `2`/`3` the vertical `+0xEC` is clamped to `-1.7`/`1.7` against the
/// camera height `+0x8FEAC`; for side `0`/`1` the horizontal `+0x10C` follows
/// the rail offset. Then the speed is copied to `+0xF4`, `+0xF0` is cleared,
/// two sub-object steps run and variant `2` repeats the rail clamp.
///
/// # Original
/// - Ghidra: `FUN_80113AE0` at `0x80113AE0` (412 bytes)
/// - Symbol: `daEnHatenaBalloon_c::executeState_DispFlyMove( void )`
/// - Evidence: `work/ghidra/main-gb/export/80113ae0_FUN_80113ae0.c`
///
/// # Arguments
/// * `this` - item balloon.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xEC` or `+0x10C`, then `+0xF4`/`+0xF0`; four sub-object calls.
///
/// # Safety
/// The camera and scene globals must hold live objects.
///
/// # Confidence
/// medium - every clamp and store is literal; the camera height's role is
/// inferred from `+0x8FEAC` being read next to `+0x8FEA8` in `0x80111F00`.
pub unsafe fn execute_state_disp_fly_move(this: usize) {
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let camera = platform::read_u32(SDA_58B0_OBJECT) as usize;
    let limit = (DaEnHatenaBalloonCamera::at(camera).unk_8feac()
        - DaEnHatenaBalloonScene::at(scene).unk_3c()) as f64;
    let projected = call_f64_u32_f32(
        FUN_80082240,
        crate::game::layouts::DBaseActor::at(this as usize)
            .pos()
            .x() as f64,
        scene as u32,
    );
    let clamp = crate::platform::guest_fn!(0x8011_1F00usize, fn(usize) -> f32)(this) as f32;
    let side = crate::game::layouts::DActor::at(this as usize).facing();
    let delta = -((clamp - projected) as f32) as f64;
    match side {
        2 => {
            crate::platform::call2(0x8011_2C10usize, this as u32, 0);
            let mut value = read_f32(R2_5C6C_NEG1_7);
            if -limit < value as f64 {
                value = -limit as f32;
            }
            crate::game::layouts::DBaseActor::at(this as usize)
                .speed()
                .set_y(value);
        }
        3 => {
            crate::platform::call2(0x8011_2C10usize, this as u32, 0);
            let mut value = read_f32(R2_5C68_1_7);
            if (value as f64) < -limit {
                value = -limit as f32;
            }
            crate::game::layouts::DBaseActor::at(this as usize)
                .speed()
                .set_y(value);
        }
        0 => {
            platform::call2(0x8011_2B30, this as u32, 0);
            let floor = read_f32(R2_5C6C_NEG1_7);
            let value = (delta - read_f32(R2_5D0C_ONE) as f64) as f32;
            crate::game::layouts::DBaseActor::at(this as usize)
                .set_forward_speed(if value < floor { value } else { floor });
        }
        1 => {
            platform::call2(0x8011_2B30, this as u32, 0);
            let floor = read_f32(R2_5C68_1_7);
            let value = (read_f32(R2_5D0C_ONE) as f64 + delta) as f32;
            crate::game::layouts::DBaseActor::at(this as usize)
                .set_forward_speed(if floor < value { value } else { floor });
        }
        _ => {}
    }
    crate::platform::call2(0x8011_3500usize, this as u32, 1);
    platform::call1(0x8011_3470, this as u32);
    let zero = read_f32(R2_5D10_ZERO);
    crate::game::layouts::DBaseActor::at(this as usize)
        .speed_target()
        .set_x(crate::game::layouts::DBaseActor::at(this as usize).forward_speed());
    crate::game::layouts::DBaseActor::at(this as usize)
        .speed()
        .set_z(zero);
    platform::call1(FUN_8006CD90, this as u32);
    platform::call1(FUN_800955F0, this as u32);
    if crate::game::layouts::DaEnHatenaBalloon::at(this as usize).entry_kind() == 2 {
        crate::platform::call2(0x8011_2C10usize, this as u32, 1);
        platform::call2(0x8011_2B30, this as u32, 1);
    }
}

/// Re-enables the layout channel and aims the actor along the rail.
///
/// Enables channel `+0x148`, then either `0.8` (goal state `+0x15C == 1` and
/// the actor past the projected centre) or `-0.8` is stored in `+0x10C`.
///
/// # Original
/// - Ghidra: `FUN_80113D90` at `0x80113D90` (156 bytes)
/// - Symbol: `daEnHatenaBalloon_c::initializeState_Escape( void )`
/// - Evidence: `work/ghidra/main-gb/export/80113d90_FUN_80113d90.c`
///
/// # Arguments
/// * `this` - item balloon.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One channel enable and one `+0x10C` store.
///
/// # Safety
/// The course manager and scene globals must hold live objects.
///
/// # Confidence
/// high - the enable call, the goal-state test and both constants are literal.
pub unsafe fn initialize_state_escape(this: usize) {
    platform::call1(FUN_8008C380, (this + DActor::OFFSET_CC) as u32);
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let half = read_f32(R2_5CD0_HALF) * DaEnHatenaBalloonScene::at(scene).unk_40();
    let projected = call_f64_u32_f32(FUN_80082240, crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64, scene as u32);
    let course = platform::read_u32(SDA_5770_OBJECT) as usize;
    let value = if DaEnHatenaBalloonCourse::at(course).unk_15c() == 1
        && ((half + projected) as f32) < crate::game::layouts::DBaseActor::at(this as usize).pos().x()
    {
        read_f32(W100_R2_5CA0_0_8)
    } else {
        read_f32(R2_5C60_NEG0_8)
    };
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(value);
}

/// Runs the background's landing/contact update.
///
/// Caches the position in `+0x884` the first time, then folds the `0x80113260`
/// result with the two rail clamps. When anything moved it probes the actor
/// with [`point_bg_check`] at `+0x7D4`/`+0x7D8` and either commits the contact
/// (`+0x86C` cleared, `+0x87C` armed, `+0x880` set, balloon burst) or posts the
/// `0x80375188` contact record and copies `+0x7B0` into `+0x828`. When nothing
/// moved it measures the distance from the previous position, counts idle
/// frames at `+0x804` and, after five of them,
/// re-posts the contact record.
///
/// # Original
/// - Ghidra: `FUN_80114050` at `0x80114050` (736 bytes)
/// - Symbol: `daEnHatenaBalloon_c::executeState_SearchSpace( void )`
/// - Evidence: `work/ghidra/main-gb/export/80114050_FUN_80114050.c`
///
/// # Arguments
/// * `this` - item balloon.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to a dozen field writes, three sub-object calls, two `+0xD4` posts and
/// one balloon-burst effect.
///
/// # Safety
/// `+0x60` must hold the event vtable; the collider global must be live.
///
/// # Confidence
/// medium - every guard and store is literal; `0x802BE470` is declared `void`
/// in the export and its result is used as the idle timer, so it is modelled as
/// returning `f64`.
pub unsafe fn execute_state_search_space(this: usize) {
    if crate::game::layouts::DaEnHatenaBalloon::at(this as usize).snapshot_taken() == 0 {
        crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_snapshot_x(f32::from_bits(
            crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .x()
                .to_bits(),
        ));
        crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_snapshot_y(f32::from_bits(
            crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .y()
                .to_bits(),
        ));
        crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_snapshot_z(
            crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .z()
                .to_bits(),
        );
    }
    let mut moved = crate::platform::call1(0x8011_3260usize, this as u32) != 0;
    if crate::game::layouts::DaEnHatenaBalloon::at(this as usize).snapshot_taken() == 0 {
        let zero = read_f32(R2_5D10_ZERO);
        crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_snapshot_dx(
            crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .x()
                - crate::game::layouts::DaEnHatenaBalloon::at(this as usize).snapshot_x(),
        );
        crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_snapshot_dy(
            crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .y()
                - crate::game::layouts::DaEnHatenaBalloon::at(this as usize).snapshot_y(),
        );
        crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_snapshot_dz(zero);
        crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_snapshot_taken(1);
    }
    let pushed = platform::call2(0x8011_2B30, this as u32, 1) != 0;
    let clamped = crate::platform::call2(0x8011_2C10usize, this as u32, 1) != 0;
    if pushed || clamped {
        moved = true;
    }
    if moved {
        let mut position = crate::platform::GuestLocal::at_frame(0x14, [0u32; 3]);
        position[0] = crate::game::layouts::DBaseActor::at(this as usize)
            .pos()
            .x()
            .to_bits();
        position[1] = crate::game::layouts::DBaseActor::at(this as usize)
            .pos()
            .y()
            .to_bits();
        let height = crate::game::layouts::DBaseActor::at(this as usize)
            .pos()
            .y()
            + crate::game::layouts::DaEnHatenaBalloon::at(this as usize).probe_height();
        position[1] = height.to_bits();
        position[2] = crate::game::layouts::DBaseActor::at(this as usize)
            .pos()
            .z()
            .to_bits();
        let dz = platform::guest_fn!(0x802D_CC4Cusize, fn(f64) -> u32)(
            crate::game::layouts::DaEnHatenaBalloon::at(this as usize).probe_dz() as f64,
        );
        let dx = platform::guest_fn!(0x802D_CC4Cusize, fn(f64) -> u32)(
            crate::game::layouts::DaEnHatenaBalloon::at(this as usize).probe_dx() as f64,
        );
        let contact = crate::platform::call5(
            0x8011_21B0usize,
            this as u32,
            position.as_ptr() as u32,
            dx as u32,
            dz as u32,
            0,
        );
        let blocked = if platform::call1(0x8011_2440, this as u32) != 0 {
            0xFFu32
        } else {
            0
        };
        let mut commit = false;
        if crate::game::layouts::DaEnHatenaBalloon::at(this as usize).contact_valid() != 0 {
            if contact == 0 && blocked == 0 {
                commit = true;
                crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_contact_valid(0);
                crate::game::layouts::DaEnHatenaBalloon::at(this as usize)
                    .set_contact_arm_timer(0x1E);
                crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_contact_latched(1);
            } else if (crate::game::layouts::DBaseActor::at(this as usize)
                .pos()
                .x()
                - crate::game::layouts::DaEnHatenaBalloon::at(this as usize).contact_x())
            .abs()
                <= read_f32(W100_R2_5CDC_TWO)
                && (crate::game::layouts::DBaseActor::at(this as usize)
                    .pos()
                    .y()
                    - crate::game::layouts::DaEnHatenaBalloon::at(this as usize).contact_y())
                .abs()
                    <= read_f32(W100_R2_5CDC_TWO)
            {
                commit = false;
            }
        }
        if platform::read_u32(SDA_59B4_WORD) != 0 {
            commit = false;
        }
        if commit {
            crate::platform::call2(0x8011_2080usize, this as u32, 0);
            platform::call1(0x8011_3490, this as u32);
            platform::call1(FUN_8008C380, (this + DActor::OFFSET_CC) as u32);
            crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_exit_armed(0);
        } else {
            vcall60_1(this, 0xD4, DATA_80375188 as u32);
            crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_record_out_x(
                crate::game::layouts::DaEnHatenaBalloon::at(this as usize)
                    .target_x()
                    .to_bits(),
            );
            crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_record_out_y(
                crate::game::layouts::DaEnHatenaBalloon::at(this as usize).target_y(),
            );
            crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_record_out_z(
                crate::game::layouts::DaEnHatenaBalloon::at(this as usize).target_z(),
            );
            crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_contact_arm_timer(0x1E);
            crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_contact_valid(0);
        }
    } else {
        // observed: 0x801C1650 returns the squared distance in f1, and
        // 0x802BE470 (a square root) takes it straight from f1.
        let squared = {
            let f = crate::platform::guest_fn!(W100_FUN_801C1650, fn(u32, u32) -> f32);
            f(
                (this + DBaseActor::OFFSET_PREV_POS) as u32,
                (this + DBaseActor::OFFSET_POS) as u32,
            )
        };
        let delta = {
            let f = crate::platform::guest_fn!(W100_FUN_802BE470, fn(f32) -> f64);
            f(squared)
        };
        if delta < read_f32(R2_5C64_0_02) as f64 {
            let idle = crate::game::layouts::DaEnHatenaBalloon::at(this as usize).idle_frames() + 1;
            crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_idle_frames(idle);
            if idle > 4 {
                vcall60_1(this, 0xD4, DATA_80375188 as u32);
                crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_record_out_x(
                    crate::game::layouts::DaEnHatenaBalloon::at(this as usize)
                        .target_x()
                        .to_bits(),
                );
                crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_record_out_y(
                    crate::game::layouts::DaEnHatenaBalloon::at(this as usize).target_y(),
                );
                crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_record_out_z(
                    crate::game::layouts::DaEnHatenaBalloon::at(this as usize).target_z(),
                );
                crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_idle_frames(0);
            }
        }
    }
}

/// Chooses the balloon gate byte from the four probes around the actor.
///
/// The gate opens when `+0x38F` (the collider layer) is `1`, which leaves
/// `+0x1E7` at `3`. Otherwise the function probes `(x, y + h)`, `(x, y - h)`,
/// `(x - x, y)` and `(x + x, y)` through [`cc_line_check`], where
/// `x = +0xAC + +0x164`, `y = +0xB0 + +0x168` and `h = +0x170`; any hit copies
/// the object's `+0x821` byte into `+0x1E7`, no hit leaves `3`.
///
/// # Original
/// - Ghidra: `FUN_80110B60` at `0x80110B60` (312 bytes)
/// - Symbol: `daEnHatenaBalloon_c::setCcLine( void )`
/// - Evidence: `work/ghidra/main-gb/export/80110b60_FUN_80110b60.c`
///
/// # Arguments
/// - `this`: balloon actor; reads `+0xAC`, `+0xB0`, `+0x164`, `+0x168`,
///   `+0x170`, `+0x38F` and `+0x821`, writes `+0x1E7`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four [`cc_line_check`] ground queries and one byte store.
///
/// # Safety
/// `this` must be live and `cc_line_check` must accept `(f64, f64, usize)`.
///
/// # Confidence
/// medium - the four probe coordinates and the store ladder are literal; the
/// export drops the receiver of the first probe, which the raw call site in
/// `0x80110B60` restores from `r3` (`this`).
pub unsafe fn set_cc_line(this: usize) {
    if crate::game::layouts::DActor::at(this as usize).layer() as i8 == 1 {
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(3);
        return;
    }
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DActor::at(this as usize).cc().unk_1c();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DActor::at(this as usize).cc().unk_20();
    let half = crate::game::layouts::DActor::at(this as usize).cc().unk_28();
    let mut hit = cc_line_check(x as f64, (y + half) as f64, this) != 0;
    if !hit && cc_line_check(x as f64, (y - half) as f64, this) != 0 {
        hit = true;
    }
    // observed: `(float)(dVar5 - dVar5)` - the export subtracts the X value
    // from itself, so this probe uses `0.0` for the X coordinate.
    if !hit && cc_line_check((x - x) as f64, y as f64, this) != 0 {
        hit = true;
    }
    // observed: `(float)(dVar5 + dVar5)` - twice the X value.
    if !hit && cc_line_check((x + x) as f64, y as f64, this) != 0 {
        hit = true;
    }
    if hit {
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(crate::game::layouts::DaEnHatenaBalloon::at(this as usize).contact_side());
    } else {
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(3);
    }
}

/// Pushes the balloon apart from a second actor on contact.
///
/// The second actor's gate is its `+8` halfword equal to `0xDD`. The horizontal
/// separation vector (`x`, `y`, `0`) is built from the two `+0xAC`/`+0xB0`
/// positions, its length is taken with `0x801C14C0`, and it is normalised with
/// `0x80170980` (or replaced by the zero vector when the length is not
/// positive). Below a length of `33.0` the two `+0x394` name components are
/// asked whether they hold `0x80375248`: when both do, the vector is doubled,
/// written to the first actor's `+0xE8..+0xF0`, `+0x86C` is cleared and the
/// `0x80375188` reaction is posted through slot `+0xD4`. When only the first
/// accepts, nothing is stored; otherwise the vector
/// is stored unscaled.
///
/// # Original
/// - Ghidra: `FUN_80110FA0` at `0x80110FA0` (528 bytes)
/// - Symbol: `daEnHatenaBalloon_c::Normal_VsEnHitCheck( dCc_c*, dCc_c* )`
/// - Evidence: `work/ghidra/main-gb/export/80110fa0_FUN_80110fa0.c`
///
/// # Arguments
/// - `this`: balloon controller; writes `+0x86C`.
/// - `first`, `second`: two gadget records whose `+4` word points at the
///   actors that carry the `+0x394` components.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the first actor's `+0xE8..+0xF0`, clears `+0x86C`, may post
/// `0x80375188` and runs one vector length and one normalise call.
///
/// # Safety
/// All three records must be live; `0x80375188`/`0x80375248` must be readable
/// identifiers and the `+0x394` vtable must have slots `+0x28`/`+0x14`.
///
/// # Confidence
/// medium - the gate, the vector construction, both vcalls and the scale
/// ladder are literal; the two `+0x394` query results are modelled as pointers
/// because the export passes the first result as the second call's receiver.
pub unsafe fn normal_vs_en_hit_check(this: usize, first: usize, second: usize) {
    let a = DaEnHatenaBalloonFirst::at(first).unk_4() as usize;
    let b = DaEnHatenaBalloonSecond::at(second).unk_4() as usize;
    if DaEnHatenaBalloonB::at(b).unk_8() != 0xDD {
        return;
    }
    let mut delta = crate::platform::GuestLocal::new( [
        DaEnHatenaBalloonA::at(a).unk_ac() - DaEnHatenaBalloonB::at(b).unk_ac(),
        DaEnHatenaBalloonA::at(a).unk_b0() - DaEnHatenaBalloonB::at(b).unk_b0(),
        // observed: the export loads `r2 - 0x5D10` (0.0) for the Z component,
        // so the test uses the horizontal distance only.
        read_f32(R2_5D10_ZERO),
    ]);
    let length = call_u32_f64(W102_FUN_801C14C0, delta.as_mut_ptr() as u32);
    if length <= read_f32(R2_5D10_ZERO) as f64 {
        *delta = [
            read_f32(W106_DATA_80377DD4),
            crate::game::layouts::W106Data80377dd4Record::at(W106_DATA_80377DD4).unk_4(),
            crate::game::layouts::W106Data80377dd4Record::at(W106_DATA_80377DD4).unk_8(),
        ];
    } else {
        platform::call1(W106_FUN_80170980, delta.as_mut_ptr() as u32);
    }
    if length > read_f32(W100_R2_5CE0_33) as f64 {
        return;
    }
    // observed: the first query is made on the first actor's `+0x394`
    // component and the second on the second actor's; both must accept
    // `0x80375248` before the vector is doubled.
    let component_a = vcall0(a + 0x394, 0x28) as usize;
    let (scale, notify) = if vcall1(component_a, 0x14, DATA_80375248 as u32) != 0 {
        let component_b = vcall0(b + 0x394, 0x28) as usize;
        if vcall1(component_b, 0x14, DATA_80375248 as u32) == 0 {
            return;
        }
        (read_f32(W100_R2_5CDC_TWO), true)
    } else {
        (read_f32(R2_5D0C_ONE), false)
    };
    DaEnHatenaBalloonA::at(a).set_unk_e8(delta[0] * scale);
    DaEnHatenaBalloonA::at(a).set_unk_ec(delta[1] * scale);
    DaEnHatenaBalloonA::at(a).set_unk_f0(delta[2] * scale);
    if notify {
        crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_contact_valid(0);
        vcall60_1(a, 0xD4, DATA_80375188 as u32);
    }
}

/// Binds the two balloon model sets and their layout records.
///
/// The function opens the `+0x524` layout range, loads `Fg3d_balloon.brres`,
/// and for each of the `balloon`/`float` and `balloon_back`/`float_back` pairs
/// binds a model into `+0x544`/`+0x584`, a layout record into `+0x5C4`/`+0x5FC`
/// and a quad record into `+0x634`/`+0x660`, then commits the quads. When
/// `+0x7EC` is `1` it repeats the same sequence for `g3d_I_kinoko.brres` 
//// `I_kinoko` / `wait` into `+0x6B8`/`+0x6F8`.
///
/// # Original
/// - Ghidra: `FUN_80111850` at `0x80111850` (1,044 bytes)
/// - Symbol: `daEnHatenaBalloon_c::model_set( void )`
/// - Evidence: `work/ghidra/main-gb/export/80111850_FUN_80111850.c`
///
/// # Arguments
/// - `this`: item balloon (`daEnHatenaBalloon_c`); writes `+0x540`, `+0x544..+0x6F8` and
///   `+0x7EC` is only read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates and binds three model/layout/quad groups, runs two `0x80066540`
/// mode queries and commits `+0x524`.
///
/// # Safety
/// `this` must be live with the `+0x524` display range; the archive loader at
/// `r13 - 0x5648` must hold a loaded archive.
///
/// # Confidence
/// medium - every call, offset and constant is literal; the `0x80166EF0` 
//// `0x80166F10` / `0x801680E0` prototypes are widened from one `f64` and one
/// record pointer as in the neighbouring ice-object bodies, and `0x80169F80`
/// is called through the same explicit `extern "C"` pointer.
pub unsafe fn model_set_80111850(this: usize) {
    platform::call5(
        W94_FUN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W89_DATA_80377C48 as usize),
        0,
        0x20,
    );
    let loader = platform::read_u32(W89_SDA_5648) as usize;
    let archive = platform::call3(
        W89_FUN_800DF180,
        (loader + 4) as u32,
        W106_SDA_63F0_BALLOON as u32,
        W106_STR_G3D_BALLOON as u32,
    );
    crate::game::layouts::DaEnHatenaBalloon::at(this as usize).set_archive(archive);
    let place = crate::platform::guest_fn!(FUN_80169F80, fn(f64, usize, usize));
    // observed 0x8011193C: `lfs f1,-0x5D0C(r2)` = 1.0 before the 0x80169F80 call.
    let commit = read_f32(R2_5D0C_ONE) as f64;
    // --- `balloon` / `float` into `+0x544` / `+0x5C4` / `+0x634` -------------
    let model = platform::call2(
        W94_FUN_80239E30,
        (this + DaEnHatenaBalloon::OFFSET_ARCHIVE) as u32,
        W106_SDA_63F0_BALLOON as u32,
    );
    let mut id = crate::platform::GuestLocal::new( model);
    platform::call6(
        W94_FUN_80169D90,
        (this + DaEnHatenaBalloon::OFFSET_MODEL_FRONT) as u32,
        ((id.as_mut_ptr() as *mut u32)) as u32,
        (this + 0x524) as u32,
        0x20,
        1,
        0,
    );
    platform::call3(W94_FUN_8016A2A0, (this + DaEnHatenaBalloon::OFFSET_MODEL_FRONT) as u32, 0xFFFF_FFFF, 0x98);
    let mut resource = crate::platform::GuestLocal::new( platform::call2(
        FUN_8023A0B0,
        (this + DaEnHatenaBalloon::OFFSET_ARCHIVE) as u32,
        W106_SDA_63E8_FLOAT as u32,
    ));
    let mut model_word = crate::platform::GuestLocal::new( model);
    platform::call5(
        W106_FUN_801650D0,
        (this + DaEnHatenaBalloon::OFFSET_LAYOUT_FRONT) as u32,
        ((model_word.as_mut_ptr() as *mut u32)) as u32,
        ((resource.as_mut_ptr() as *mut u32)) as u32,
        (this + 0x524) as u32,
        0,
    );
    let mut resource_word = crate::platform::GuestLocal::new( *resource);
    platform::call4(
        FUN_801651F0,
        (this + DaEnHatenaBalloon::OFFSET_LAYOUT_FRONT) as u32,
        (this + DaEnHatenaBalloon::OFFSET_MODEL_FRONT) as u32,
        ((resource_word.as_mut_ptr() as *mut u32)) as u32,
        0,
    );
    place(commit, this + DaEnHatenaBalloon::OFFSET_MODEL_FRONT, this + DaEnHatenaBalloon::OFFSET_LAYOUT_FRONT);
    let mut layout = platform::call2(
        W94_FUN_8023A270,
        (this + DaEnHatenaBalloon::OFFSET_ARCHIVE) as u32,
        W106_SDA_63E8_FLOAT as u32,
    );
    let mut layout_word = crate::platform::GuestLocal::new( layout);
    let mut model_word = crate::platform::GuestLocal::new( model);
    platform::call7(
        W94_FUN_80167420,
        (this + DaEnHatenaBalloon::OFFSET_LAYOUT_RECORD) as u32,
        ((model_word.as_mut_ptr() as *mut u32)) as u32,
        ((layout_word.as_mut_ptr() as *mut u32)) as u32,
        (this + 0x524) as u32,
        0,
        1,
        0,
    );
    let mut bound = crate::platform::GuestLocal::new( layout);
    platform::call5(
        W94_FUN_80167800,
        (this + DaEnHatenaBalloon::OFFSET_LAYOUT_RECORD) as u32,
        (this + DaEnHatenaBalloon::OFFSET_MODEL_FRONT) as u32,
        ((bound.as_mut_ptr() as *mut u32)) as u32,
        0,
        0,
    );
    place(commit, this + DaEnHatenaBalloon::OFFSET_MODEL_FRONT, this + DaEnHatenaBalloon::OFFSET_LAYOUT_RECORD);
    let mut quad_id = crate::platform::GuestLocal::new( platform::call2(
        W106_FUN_8023A200,
        (this + DaEnHatenaBalloon::OFFSET_ARCHIVE) as u32,
        W106_SDA_63F0_BALLOON as u32,
    ));
    let mut model_word = crate::platform::GuestLocal::new( model);
    platform::call7(
        W106_FUN_80166830,
        (this + DaEnHatenaBalloon::OFFSET_QUAD_FRONT) as u32,
        ((model_word.as_mut_ptr() as *mut u32)) as u32,
        ((quad_id.as_mut_ptr() as *mut u32)) as u32,
        (this + 0x524) as u32,
        0,
        1,
        0,
    );
    let mut quad_word = crate::platform::GuestLocal::new( *quad_id);
    platform::call5(
        W106_FUN_80166BD0,
        (this + DaEnHatenaBalloon::OFFSET_QUAD_FRONT) as u32,
        (this + DaEnHatenaBalloon::OFFSET_MODEL_FRONT) as u32,
        ((quad_word.as_mut_ptr() as *mut u32)) as u32,
        0,
        1,
    );
    let _ = vcall1(this + DaEnHatenaBalloon::OFFSET_MODEL_FRONT, 0x18, (this + DaEnHatenaBalloon::OFFSET_QUAD_FRONT) as u32);
    let mut tint = read_f32(R2_5D10_ZERO) as f64;
    if platform::call1(
        W106_FUN_80066540,
        platform::read_u32(SDA_5940_OBJECT) as u32,
    ) != 0
    {
        tint = read_f32(R2_5D0C_ONE) as f64;
    }
    w106_call_f64_u32_u32(W106_FUN_80166EF0, tint, (this + DaEnHatenaBalloon::OFFSET_QUAD_FRONT) as u32, 0);
    w106_call_f64_u32_u32(
        W106_FUN_80166F10,
        read_f32(R2_5D10_ZERO) as f64,
        (this + DaEnHatenaBalloon::OFFSET_QUAD_FRONT) as u32,
        0,
    );
    // --- `balloon_back` / `float_back` into `+0x584` / `+0x5FC` / `+0x660` --
    let back = platform::call2(
        W94_FUN_80239E30,
        (this + DaEnHatenaBalloon::OFFSET_ARCHIVE) as u32,
        W106_STR_BALLOON_BACK as u32,
    );
    let mut id = crate::platform::GuestLocal::new( back);
    platform::call6(
        W94_FUN_80169D90,
        (this + DaEnHatenaBalloon::OFFSET_MODEL_BACK) as u32,
        ((id.as_mut_ptr() as *mut u32)) as u32,
        (this + 0x524) as u32,
        0x20,
        1,
        0,
    );
    let mut resource = crate::platform::GuestLocal::new( platform::call2(
        FUN_8023A0B0,
        (this + DaEnHatenaBalloon::OFFSET_ARCHIVE) as u32,
        W106_STR_FLOAT_BACK as u32,
    ));
    let mut model_word = crate::platform::GuestLocal::new( back);
    platform::call5(
        W106_FUN_801650D0,
        (this + DaEnHatenaBalloon::OFFSET_LAYOUT_BACK) as u32,
        ((model_word.as_mut_ptr() as *mut u32)) as u32,
        ((resource.as_mut_ptr() as *mut u32)) as u32,
        (this + 0x524) as u32,
        0,
    );
    let mut resource_word = crate::platform::GuestLocal::new( *resource);
    platform::call4(
        FUN_801651F0,
        (this + DaEnHatenaBalloon::OFFSET_LAYOUT_BACK) as u32,
        (this + DaEnHatenaBalloon::OFFSET_MODEL_BACK) as u32,
        ((resource_word.as_mut_ptr() as *mut u32)) as u32,
        0,
    );
    place(commit, this + DaEnHatenaBalloon::OFFSET_MODEL_BACK, this + DaEnHatenaBalloon::OFFSET_LAYOUT_BACK);
    let mut quad_id = crate::platform::GuestLocal::new( platform::call2(
        W106_FUN_8023A200,
        (this + DaEnHatenaBalloon::OFFSET_ARCHIVE) as u32,
        W106_STR_BALLOON_BACK as u32,
    ));
    let mut model_word = crate::platform::GuestLocal::new( back);
    platform::call7(
        W106_FUN_80166830,
        (this + DaEnHatenaBalloon::OFFSET_QUAD_BACK) as u32,
        ((model_word.as_mut_ptr() as *mut u32)) as u32,
        ((quad_id.as_mut_ptr() as *mut u32)) as u32,
        (this + 0x524) as u32,
        0,
        1,
        0,
    );
    let mut quad_word = crate::platform::GuestLocal::new( *quad_id);
    platform::call5(
        W106_FUN_80166BD0,
        (this + DaEnHatenaBalloon::OFFSET_QUAD_BACK) as u32,
        (this + DaEnHatenaBalloon::OFFSET_MODEL_BACK) as u32,
        ((quad_word.as_mut_ptr() as *mut u32)) as u32,
        0,
        1,
    );
    let _ = vcall1(this + DaEnHatenaBalloon::OFFSET_MODEL_BACK, 0x18, (this + DaEnHatenaBalloon::OFFSET_QUAD_BACK) as u32);
    let mut tint = read_f32(R2_5D10_ZERO) as f64;
    if platform::call1(
        W106_FUN_80066540,
        platform::read_u32(SDA_5940_OBJECT) as u32,
    ) != 0
    {
        tint = read_f32(R2_5D0C_ONE) as f64;
    }
    w106_call_f64_u32_u32(W106_FUN_80166EF0, tint, (this + DaEnHatenaBalloon::OFFSET_QUAD_BACK) as u32, 0);
    w106_call_f64_u32_u32(
        W106_FUN_80166F10,
        read_f32(R2_5D10_ZERO) as f64,
        (this + DaEnHatenaBalloon::OFFSET_QUAD_BACK) as u32,
        0,
    );
    // --- optional `I_kinoko` set into `+0x6B8` / `+0x6F8` --------------------
    if crate::game::layouts::DaEnHatenaBalloon::at(this as usize).entry_class() == 1 {
        let mut kinoko = crate::platform::GuestLocal::new( platform::call3(
            W89_FUN_800DF180,
            (loader + 4) as u32,
            W106_STR_KINOKO as u32,
            W106_STR_G3D_KINOKO as u32,
        ));
        let model = platform::call2(W94_FUN_80239E30, ((kinoko.as_mut_ptr() as *mut u32)) as u32, W106_STR_KINOKO as u32);
        let mut id = crate::platform::GuestLocal::new( model);
        platform::call6(
            W94_FUN_80169D90,
            (this + DaEnHatenaBalloon::OFFSET_KINOKO_MODEL) as u32,
            ((id.as_mut_ptr() as *mut u32)) as u32,
            (this + 0x524) as u32,
            0x20,
            1,
            0,
        );
        platform::call1(W106_FUN_80064C10, (this + DaEnHatenaBalloon::OFFSET_KINOKO_MODEL) as u32);
        let mut resource = crate::platform::GuestLocal::new( platform::call2(
            FUN_8023A0B0,
            ((kinoko.as_mut_ptr() as *mut u32)) as u32,
            W106_SDA_63E0_WAIT as u32,
        ));
        let mut model_word = crate::platform::GuestLocal::new( model);
        platform::call5(
            W106_FUN_801650D0,
            (this + DaEnHatenaBalloon::OFFSET_KINOKO_LAYOUT) as u32,
            ((model_word.as_mut_ptr() as *mut u32)) as u32,
            ((resource.as_mut_ptr() as *mut u32)) as u32,
            (this + 0x524) as u32,
            0,
        );
        let mut resource_word = crate::platform::GuestLocal::new( *resource);
        platform::call4(
            FUN_801651F0,
            (this + DaEnHatenaBalloon::OFFSET_KINOKO_LAYOUT) as u32,
            (this + DaEnHatenaBalloon::OFFSET_KINOKO_MODEL) as u32,
            ((resource_word.as_mut_ptr() as *mut u32)) as u32,
            0,
        );
        place(commit, this + DaEnHatenaBalloon::OFFSET_KINOKO_MODEL, this + DaEnHatenaBalloon::OFFSET_KINOKO_LAYOUT);
        let _ = call_f64_u32(
            FUN_801680E0,
            read_f32(R2_5CD0_HALF) as f64,
            (this + DaEnHatenaBalloon::OFFSET_KINOKO_LAYOUT) as u32,
        );
    }
    platform::call1(W106_FUN_8016A8E0, (this + 0x524) as u32);
}

/// Sweeps the eight grid probes and publishes the coverage mask.
///
/// [`goalpole_check`] is the enable gate: when it reports non-zero the byte at
/// `out` becomes `0xFF` and the result is `0xF`. Otherwise the function walks
/// the four records of `0x802F4B20`; each record holds two `(dx, dy)` pairs and
/// a mask word (`1`, `2`, `4`, `8`). A group is skipped when its mask is already
/// set in the result, and each unskipped point runs [`point_bg_check`] with the
/// accumulated sub-mask. The optional record's `+0x38F` byte is copied to
/// `+0x2D8` first, [`floor_check`]'s byte is stored at `out`, and a ground probe
/// through `0x80075270` upgrades the result to `1` when the contact kind is
/// `3` or `4`.
///
/// # Original
/// - Ghidra: `FUN_801126A0` at `0x801126A0` (356 bytes)
/// - Symbol: `daEnHatenaBalloon_c::all_bgcheck( unsigned char& )`
/// - Evidence: `work/ghidra/main-gb/export/801126a0_FUN_801126a0.c`
///
/// # Arguments
/// - `object`: grid controller with `+0x81F` (player byte), `+0x2D8`,
///   `+0xAC`/`+0xB0`/`+0xB4` and `+0x38F`.
/// - `out`: one-byte result slot written by [`floor_check`] (or `0xFF` on the
///   gate branch).
///
/// # Returns
/// The `1`/`2`/`4`/`8` coverage mask, `0xF` when the gate is closed, or `1`
/// after a `3`/`4` ground contact.
///
/// # Side effects
/// Up to eight [`point_bg_check`] box sweeps, one `0x80075270` ground probe, two
/// `0x8005F900` player lookups and two byte stores.
///
/// # Safety
/// `object` and the player record must be live; `out` must be writable.
///
/// # Confidence
/// medium - the gate, the table walk, the mask arithmetic and the stores are
/// literal; the export prints the function as `void`, but the raw epilogue
/// returns the mask in `r3`, so `u32` is returned, and `0x80112440`
//// `0x80112480` receive the object as their dropped argument.
pub unsafe fn all_bgcheck(object: usize, out: usize) -> u32 {
    if goalpole_check(object) != 0 {
        platform::write_u8(out, 0xFF);
        return 0xF;
    }
    let player_byte = crate::game::layouts::DaEnHatenaBalloon::at(object as usize).player_byte() as i8;
    if player_byte != -1 {
        let record = platform::call1(W102_FUN_8005F900, player_byte as i32 as u32) as usize;
        if record != 0 {
            crate::game::layouts::DActor::at(object as usize).bc().set_unk_ec(DActor::at(record).layer());
        }
    }
    let mut found = 0u32;
    for group in 0..4usize {
        // observed: the mask word is loaded as a float and used through
        // `(uint)`, so its bit pattern is the mask.
        let mask = crate::game::layouts::W106Tbl802f4b20Record::at(W106_TBL_802F4B20).arr_10(group);
        let mut sub_mask = 0u32;
        for point in 0..2usize {
            let base = W106_TBL_802F4B20 + group * 0x14 + point * 8;
            let mut position = crate::platform::GuestLocal::new( [
                (crate::game::layouts::DBaseActor::at(object as usize).pos().x() + f32::from_bits(FBase::at(base as usize).id())).to_bits(),
                (crate::game::layouts::DBaseActor::at(object as usize).pos().y() + f32::from_bits(FBase::at(base as usize).params())).to_bits(),
                crate::game::layouts::DBaseActor::at(object as usize).pos().z().to_bits(),
            ]);
            if found & mask == 0 {
                let hit = crate::platform::in_frame(0x8011_21B0, || point_bg_check(
                    object,
                    position.as_mut_ptr() as usize,
                    1,
                    1,
                    sub_mask,
                ));
                sub_mask |= hit;
                if sub_mask != 0 {
                    found |= mask & 0xFF;
                }
            }
        }
    }
    platform::write_u8(out, crate::platform::in_frame(0x8011_2480, || floor_check(object)));
    let mut ground = crate::platform::GuestLocal::new( read_f32(R2_5D10_ZERO));
    let record = platform::call1(W102_FUN_8005F900, player_byte as i32 as u32) as usize;
    if record != 0 {
        let kind = call_f64_f64_u32_u32_ret(
            FUN_80075270,
            crate::game::layouts::DBaseActor::at(object as usize).pos().x() as f64,
            crate::game::layouts::DBaseActor::at(object as usize).pos().y() as f64,
            DActor::at(record).layer() as u32,
            ((ground.as_mut_ptr() as *mut f32)) as u32,
        );
        if kind.wrapping_sub(3) < 2 {
            found = 1;
        }
    }
    found
}
