//! `daEnDoor_c`: 19 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


use super::common_ag::*;
use crate::game::layouts::{DBaseActor, DaEnDoor, DoorRecord, DoorReference};

/// Finds the actor of profile `0x1A3` whose byte at `+0x39C` equals `key`.
///
/// # Original
/// - Ghidra: `FUN_8002ab40` at `0x8002AB40` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ab40_FUN_8002ab40.c`
///
/// # Arguments
/// - `key`: value matched against the record's `+0x39C` byte.
///
/// # Returns
/// The matching actor record, or `0` when the profile list is exhausted.
///
/// # Side effects
/// One `0x80162D50` list probe per candidate; no writes.
///
/// # Safety
/// Each returned record must have a readable `+0x39C` byte.
///
/// # Confidence
/// high - `li r3,419` (`0x1A3`) / `mr r4,r3` / `bl 0x80162d50` /
/// `cmpi cr0,3,r3,0` / `lbz r0,0x39c(r3)` / `cmpl cr0,r31,r0` reproduce the
/// loop exactly, including the unsigned compare against the zero-extended
/// byte.
///
/// # Note
/// The cursor starts at `0`, which is the iterator's "restart at the head"
/// sentinel, not a record address.
pub unsafe fn da_en_door_search_parent_center_a(key: u32) -> usize {
    let mut previous = 0usize;
    loop {
        let record = platform::call2(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x1A3, previous as u32) as usize;
        let record_obj = DoorRecord::at(record as usize);
        if record == 0 {
            return 0;
        }
        if record_obj.unk_39c() as u32 == key {
            return record;
        }
        previous = record;
    }
}

/// Finds the actor of profile `0x1A4` whose byte at `+0x3E2` equals `key`.
///
/// # Original
/// - Ghidra: `FUN_8002aba0` at `0x8002ABA0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002aba0_FUN_8002aba0.c`
///
/// # Arguments
/// - `key`: value matched against the record's `+0x3E2` byte.
///
/// # Returns
/// The matching actor record, or `0` when the profile list is exhausted.
///
/// # Side effects
/// One `0x80162D50` list probe per candidate; no writes.
///
/// # Safety
/// Each returned record must have a readable `+0x3E2` byte.
///
/// # Confidence
/// high - identical to [`da_en_door_search_parent_center_a`] with `li r3,420` (`0x1A4`) and
/// `lbz r0,0x3e2(r3)`.
pub unsafe fn da_en_door_search_parent_center_b(key: u32) -> usize {
    let mut previous = 0usize;
    loop {
        let record = platform::call2(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x1A4, previous as u32) as usize;
        let record_obj = DoorRecord::at(record as usize);
        if record == 0 {
            return 0;
        }
        if record_obj.unk_3e2() as u32 == key {
            return record;
        }
        previous = record;
    }
}

/// Applies `key` to the `0x1A4` list only when the `0x1A3` list has no match.
///
/// # Original
/// - Ghidra: `FUN_8002ac00` at `0x8002AC00` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ac00_FUN_8002ac00.c`
///
/// # Arguments
/// - `key`: value forwarded to [`da_en_door_search_parent_center_b`].
///
/// # Returns
/// Nothing; both lookups' results are discarded.
///
/// # Side effects
/// Up to two list walks through `0x80162D50`; no writes.
///
/// # Safety
/// Each visited record must have a readable `+0x39C` and `+0x3E2` byte.
///
/// # Confidence
/// high - `bl 0x8002ab40` / `cmpi cr0,3,r3,0` / `beq` / `b` / `mr r3,r31` /
/// `bl 0x8002aba0` map one-to-one.
///
/// # Note
/// Ghidra prints `FUN_8002ab40()` with no argument; `r3` still holds the
/// incoming parameter at `0x8002AC14`, so `key` is passed through.
pub unsafe fn da_en_door_search_parent(key: u32) -> u32 {
    let found = platform::in_frame(0x8002_AB40u32, || da_en_door_search_parent_center_a(key)) as u32;
    if found != 0 {
        return found;
    }
    platform::in_frame(0x8002_ABA0u32, || da_en_door_search_parent_center_b(key)) as u32
}

/// Stores `source`'s record word and the offset from `source` to `this`.
///
/// # Original
/// - Ghidra: `FUN_8002ac40` at `0x8002AC40` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ac40_FUN_8002ac40.c`
///
/// # Arguments
/// - `this`: destination actor; writes `+0x5BC` and the vector at
///   `+0x5C0..+0x5C8`.
/// - `source`: reference actor; reads `+0x00` and the position at
///   `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four word writes into `this`, no reads outside the two records.
///
/// # Safety
/// Both records must be readable at the offsets above and `this` writable.
///
/// # Confidence
/// high - the disassembly is `lwz r0,0x0(r4)` / `stw r0,0x5bc(r3)` followed by
/// three `lfs` / `fsubs` / `stfs` triples.
///
/// # Note
/// Ghidra renders the three differences as integer casts (`(float)param_2[0x2b]`
/// and so on); the shipped instructions are `lfs`/`fsubs`/`stfs`, so the
/// reconstruction keeps them as `f32` throughout. The stored vector is
/// `this.pos - source.pos`, i.e. the direction *to* the reference actor.
/// `This`'s `+0x5BC` is a plain word copy of `source[+0x00]`, not a float.
pub unsafe fn da_en_door_set_parent_info_8002ac40(this: usize, source: usize) {
    let source_body = DBaseActor::at(source);
    crate::game::layouts::DaEnDoor::at(this as usize).set_unk_5bc(platform::read_u32(source));
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - source_body.pos().x();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y() - source_body.pos().y();
    let z = crate::game::layouts::DBaseActor::at(this as usize).pos().z() - source_body.pos().z();
    crate::game::layouts::DaEnDoor::at(this as usize).set_unk_5c0(x);
    crate::game::layouts::DaEnDoor::at(this as usize).set_unk_5c4(y);
    crate::game::layouts::DaEnDoor::at(this as usize).set_unk_5c8(z);
}

/// Advances the orbit angle and rotates the stored offset onto the position.
///
/// `reference`'s 16-bit angle at `+0x104` is advanced by a quarter turn
/// (`0x4000`) and that sum is stored into this record's `+0x104` plus the
/// per-instance bias `+0x5D8`. The same pre-bias sum is converted to an 8-bit
/// phase (`* 1/256`) and evaluated by the sine and cosine wrappers; the offset
/// vector `+0x5C0..+0x5C4` is rotated by it and added to the position
/// `+0xAC..+0xB0`:
///
/// ```text
/// x' = x + (dx * cos - dy * sin)
/// y' = y + (dx * sin + dy * cos)
/// ```
///
/// # Original
/// - Ghidra: `FUN_8002ac90` at `0x8002AC90` (216 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ac90_FUN_8002ac90.c`
/// - observed: the whole prologue is stack scaffolding - `psq_st f31` at
///   `0x8002ACA4` and `stfd f31` at `0x8002ACA0` are the only FPR saves.
///
/// # Arguments
/// - `this`: record to move; writes `+0x104`, `+0xAC` and `+0xB0`.
/// - `reference`: record the angle is taken from; reads `+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two trigonometric calls, one halfword write, two `f32` writes.
///
/// # Safety
/// Both records must be readable at the offsets above and `this` writable;
/// `+0x5C0..+0x5C8` must hold the vector stored by [`da_en_door_set_parent_info_8002ac40`].
///
/// # Confidence
/// high - every load, store and arithmetic opcode is literal
/// (`lha`/`addi`/`add`/`sth`, `psq_l`/`fmuls`/`bl`, then `fmuls`/`fsubs`/
/// `fadds`/`stfs`).
///
/// # Note
/// Ghidra renders the two `psq_l ...,1,3` conversions as `ldexpf`/`GQR3`
/// garbage. They are the compiler's `u16 -> f32` idiom: `sth` the halfword on
/// the stack and load it back through the paired-single quantiser, exactly as
/// documented for `0x8000D75C` in `crate::render::geometry`, so the
/// reconstruction converts the halfword with `as f32`. The `psq_l` at
/// `0x8002ACE4` reads the *pre-bias* sum and the `sth` at `0x8002ACD8` stores
/// it for that read; the biased sum only goes to `+0x104`.
pub unsafe fn da_en_door_rotation_move_8002ac90(this: usize, reference: usize) {
    let reference_obj = DoorReference::at(reference);
    // observed: `lha`/`sth` pair, so the angle stays a 16-bit quantity.
    let phase = reference_obj.unk_104().wrapping_add(0x4000);
    let origin = crate::game::layouts::DBaseActor::at(reference);
    let x = origin.pos().x();
    let y = origin.pos().y();
    let bias = crate::game::layouts::DaEnDoor::at(this as usize).unk_5d8();
    crate::game::layouts::DBaseActor::at(this as usize)
        .angle()
        .set_z((phase.wrapping_add(bias)) as i16);

    let argument = phase as f32 * platform::read_f32(F32_SDA2_7CB8_A);
    let cosine = call_f32_f32_a(FN_80237C40_A, argument);
    let sine = call_f32_f32_a(FN_80237BD0_A, argument);

    let dx = crate::game::layouts::DaEnDoor::at(this as usize).unk_5c0();
    let dy = crate::game::layouts::DaEnDoor::at(this as usize).unk_5c4();
    crate::game::layouts::DBaseActor::at(this as usize)
        .pos()
        .set_x(x + (dx * cosine - dy * sine));
    crate::game::layouts::DBaseActor::at(this as usize)
        .pos()
        .set_y(y + (dx * sine + dy * cosine));
}

/// Resolves the reference actor and orbits around it.
///
/// # Original
/// - Ghidra: `FUN_8002ad70` at `0x8002AD70` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ad70_FUN_8002ad70.c`
///
/// # Arguments
/// - `this`: record whose `+0x5BC` handle names the reference actor.
///
/// # Returns
/// The resolved actor record, or `0` when the handle is dead.
///
/// # Side effects
/// One registry lookup and, when it succeeds, one [`da_en_door_rotation_move_8002ac90`] orbit.
///
/// # Safety
/// A non-null result must be a live actor record; `this` must be writable at
/// `+0x104`/`+0xAC`/`+0xB0`.
///
/// # Confidence
/// high - `lwz r3,0x5bc(r3)` / `bl 0x80162d00` / `cmpi` / `beq` /
/// `mr r3,r30` / `mr r4,r31` / `bl 0x8002ac90` / `mr r3,r31` are literal, and
/// the result register is returned unchanged on both arms.
pub unsafe fn da_en_door_rotation_move_8002ad70(this: usize) -> usize {
    let reference = platform::call1(
        FN_80162D00_A,
        crate::game::layouts::DaEnDoor::at(this as usize).unk_5bc(),
    ) as usize;
    if reference != 0 {
        platform::call2(0x8002_AC90, this as u32, reference as u32);
    }
    reference
}

/// Attaches `key`'s actor to this record: snapshot, orbit, then notify.
///
/// The lookup order is the one the neighbouring `0x8002AC00` wrapper performs
/// (the `0x1A3` list first, then the `0x1A4` list). When an actor is found its
/// handle and offset are snapshotted by [`da_en_door_set_parent_info_8002ac40`], the orbit of
/// [`da_en_door_rotation_move_8002ac90`] runs once, and virtual slot `+0xD4` receives
/// `&DAT_80353090`.
///
/// # Original
/// - Ghidra: `FUN_8002add0` at `0x8002ADD0` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002add0_FUN_8002add0.c`
/// - observed: the body ends in `bcctr` at `0x8002AE2C` (the `+0xD4` virtual
///   call is the last instruction sequence); the epilogue at `0x8002AE30`
///   returns `r31`, i.e. the found actor.
///
/// # Arguments
/// - `this`: record to attach the actor to.
/// - `key`: selector forwarded to the two registry lists.
///
/// # Returns
/// The resolved actor record, or `0` when neither list matches.
///
/// # Side effects
/// Up to two list walks, four word/vector writes, one orbit and one indirect
/// call.
///
/// # Safety
/// `this` must be writable at `+0x5BC`/`+0x5C0..+0x5C8`/`+0x104`/`+0xAC` and
/// its `+0x60` word must point at a live vtable with a `+0xD4` slot.
///
/// # Confidence
/// high - three direct `bl`s, the null guard and the `bcctr` are literal.
///
/// # Note
/// `0x8002AC00` is typed `void` in [`da_en_door_search_parent`], but this caller consumes
/// `r3` after it returns (`cmpi cr0,3,r3,0` at `0x8002ADF0`). The two lookup
/// calls are therefore repeated inline here in the same order with the same
/// "first list, else second list" contract, which is byte-for-byte what
/// `0x8002AC00` does; calling the void body would silently drop the result.
pub unsafe fn da_en_door_set_parent_info_8002add0(this: usize, key: u32) -> usize {
    // observed: `bl 0x8002AC00`, which calls both lookups from its own frame.
    let record = platform::call1(0x8002_AC00, key) as usize;
    if record != 0 {
        platform::call2(0x8002_AC40, this as u32, record as u32);
        platform::call2(0x8002_AC90, this as u32, record as u32);
        platform::call2(
            vtable_method(this, 0x60, 0xD4),
            p32(this),
            p32(DAT_80353090_A),
        );
    }
    record
}

/// Runs the `+0x524` model context around the owner's virtual slot `+0x288`.
///
/// # Original
/// - Ghidra: `FUN_8002afd0` at `0x8002AFD0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002afd0_FUN_8002afd0.c`
///
/// # Arguments
/// - `this`: record with the model context at `+0x524` and the owner at
///   `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets up and later releases the `+0x524` buffer around one virtual call.
///
/// # Safety
/// `+0x524` must be a model-context buffer and `+0x60` a live vtable with a
/// `+0x288` slot.
///
/// # Confidence
/// high - the five operands (`+0x524`, `-1`, `DAT_80377C48`, `0`, `0x20`), the
/// `bcctr` and the two `bl`s (`0x800690c0`, `0x800690e0`) are literal; the same
/// pair brackets [`da_en_big_pile_create_mdl`].
///
/// # Note
/// The third call targets the one-instruction thunk `0x800690E0`
/// (`b 0x8016A8E0`), not the detach body directly.
pub unsafe fn da_en_door_allocate(this: usize) {
    let door = DaEnDoor::at(this);
    let created = platform::call_registers(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        &[
            p32(door.unk_524_addr() as usize),
            0xFFFF_FFFF,
            platform::read_u32(DAT_80377C48 as usize),
            0,
            0x20,
        ],
        &[],
    )
    .expect("0x800690C0 call");
    // observed: only `mr r3,r31` precedes the `bctrl`, so r4 is what
    // `0x800690C0` left there.
    platform::call_registers(vtable_method(this, 0x60, 0x288), &[p32(this), created.r4], &[])
        .expect("+0x288 call");
    platform::call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, p32(door.unk_524_addr() as usize));
}

/// Releases the two sub-objects when the cached singleton has changed.
///
/// `+0x538` caches the value of `0x8016A5D0()`; whenever the two disagree the
/// virtual `+0x10` slot of the embedded `+0x584` and `+0x544` records is run
/// (their release path). The cache word itself is never rewritten here.
///
/// # Original
/// - Ghidra: `FUN_8002b110` at `0x8002B110` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002b110_FUN_8002b110.c`
///
/// # Arguments
/// - `this`: record with the cache at `+0x538` and the two sub-objects.
///
/// # Returns
/// `1`, always (`li r3,1` at `0x8002B160`).
///
/// # Side effects
/// Up to two indirect calls; no writes.
///
/// # Safety
/// `+0x584` and `+0x544` must hold live objects whose vtable has a `+0x10`
/// slot.
///
/// # Confidence
/// high - `bl 0x8016a5d0` / `lwz r0,0x538(r31)` / `cmpl` / `beq` / the two
/// `lwz r12`+`addi r3`+`bcctr` sequences are literal.
pub unsafe fn da_en_door_do_delete(this: usize) -> u32 {
    let door = DaEnDoor::at(this);
    let current = call0_r(FN_8016A5D0_A);
    if crate::game::layouts::DaEnDoor::at(this as usize).unk_538() != current {
        platform::call1(vtable_method(this, 0x584, 0x10), p32(door.unk_584_addr() as usize));
        platform::call1(vtable_method(this, 0x544, 0x10), p32(door.unk_544_addr() as usize));
    }
    1
}

/// Copies the scene position and angle triple into the sprite record.
///
/// The `f32` triple at `+0xAC..+0xB4` and the three `u16` angles at
/// `+0x100..+0x104` are copied to the stack, normalised in place by
/// `0x80064af0`, emitted through `0x801c0bd0`, then written into the sprite
/// record at `+0x7C` one angle at a time - second (`+0x102`), first (`+0x100`),
/// third (`+0x104`). The `+0x544` emitter finally receives the sprite record
/// and the `+0xDC` source.
///
/// # Original
/// - Ghidra: `FUN_8002b180` at `0x8002B180` (220 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002b180_FUN_8002b180.c`
///
/// # Arguments
/// - `this`: record with the position at `+0xAC`, the angles at `+0x100`, the
///   sprite record at `+0x7C`, the emitter at `+0x544` and `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three angles of the sprite record and rebinds `+0x544` three
/// times.
///
/// # Safety
/// `+0x544` must be a live sprite-emitter record.
///
/// # Confidence
/// high - every operand is literal and the body is [`da_en_big_pile_calc_mdl`] without its
/// virtual `+0x298` pre-step and with the write order `+0x102`, `+0x100`,
/// `+0x104` instead of `+0x104`, `+0x102`, `+0x100`.
///
/// # Note
/// The angles are loaded with `lha` and stored with `sth`; the round trip keeps
/// the same 16 bits, so the reconstruction reads them as `u16` like the sibling
/// bodies. The position is re-read from the stack *after* `0x80064af0`, i.e.
/// the normaliser's in-place result is what reaches `0x801c0bd0`.
pub unsafe fn da_en_door_calc_mdl(this: usize) {
    let body = DBaseActor::at(this);
    let door = DaEnDoor::at(this);
    let mut position = crate::platform::GuestLocal::new([
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new([
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    let position_ptr = position.as_mut_ptr() as usize;
    let angles_ptr = angles.as_mut_ptr() as usize;

    platform::call3(D_ACTOR_CHANGE_POS_ANGLE, p32(position_ptr), p32(angles_ptr), 1);
    call_3f_1u(
        PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        p32(body.matrix_addr() as usize),
    );

    // observed: the second angle is written first, then the first, then the
    // third; each call takes the address of a fresh one-halfword buffer.
    let mut second = crate::platform::GuestLocal::new([angles[1]]);
    platform::call2(
        M_MTX_YROT_M,
        p32(body.matrix_addr() as usize),
        p32(second.as_mut_ptr() as usize),
    );
    let mut first = crate::platform::GuestLocal::new([angles[0]]);
    platform::call2(
        M_MTX_XROT_M,
        p32(body.matrix_addr() as usize),
        p32(first.as_mut_ptr() as usize),
    );
    let mut third = crate::platform::GuestLocal::new([angles[2]]);
    platform::call2(
        M_MTX_ZROT_M,
        p32(body.matrix_addr() as usize),
        p32(third.as_mut_ptr() as usize),
    );

    platform::call2(SCN_LEAF_SET_LOCAL_MTX, p32(door.unk_544_addr() as usize), p32(body.matrix_addr() as usize));
    platform::call2(SCN_LEAF_SET_SCALE, p32(door.unk_544_addr() as usize), p32(body.scale().addr as usize));
    platform::call2(SCN_LEAF_CALC, p32(door.unk_544_addr() as usize), 0);
}

/// Reports whether the record is busy with the answer flow.
///
/// When virtual `+0x280` answers zero, the embedded owner at `+0x394` is asked
/// for its answer record through virtual `+0x28`, and that record's virtual
/// `+0x14` is tested against `&DAT_80353010`. A non-zero answer *and* mode
/// `+0x5CC == 1` make this record busy.
///
/// # Original
/// - Ghidra: `FUN_8002b3c0` at `0x8002B3C0` (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002b3c0_FUN_8002b3c0.c`
///
/// # Arguments
/// - `this`: record with the owner table at `+0x60` and `+0x394`.
///
/// # Returns
/// `1` when virtual `+0x280` is non-zero, or when the owner test is non-zero
/// and `+0x5CC == 1`; otherwise `0`.
///
/// # Side effects
/// Two or three indirect calls; no writes.
///
/// # Safety
/// Both vtables and the returned answer record must be live.
///
/// # Confidence
/// high - the `neg`/`or`/`srwi 31` triple at `0x8002B420..0x8002B428` is the
/// canonical "is `r3` non-zero" test, and `cmpi cr0,0,r0,1` compares `+0x5CC`
/// with `1`.
///
/// # Note
/// Ghidra prints the first call with no operand; `r3` still holds `this` at
/// `0x8002B3D4`, so `this` is passed. The second call's receiver is
/// `this + 0x394`, not `this`, exactly as written.
pub unsafe fn da_en_door_check_open_ok(this: usize) -> u32 {
    if platform::call1(vtable_method(this, 0x60, 0x280), p32(this)) != 0 {
        return 1;
    }
    let owner = platform::call1(vtable_method(this, 0x394, 0x28), p32(this + 0x394)) as usize;
    let answer = platform::call2(
        vtable_method(owner, 0, 0x14),
        p32(owner),
        p32(DAT_80353010_A),
    );
    if answer != 0 && crate::game::layouts::DaEnDoor::at(this as usize).unk_5cc() == 1 {
        1
    } else {
        0
    }
}

/// Forwards `this` to the owner's virtual slots `+0x29C` and `+0x2A0`.
///
/// # Original
/// - Ghidra: `FUN_8002b490` at `0x8002B490` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002b490_FUN_8002b490.c`
///
/// # Arguments
/// - `this`: record whose `+0x60` word holds the owner vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two indirect calls on the same receiver.
///
/// # Safety
/// `+0x60` must point at a live vtable with both slots.
///
/// # Confidence
/// high - two `lwz r12,0x60(rX)` / `lwz r12,off(r12)` / `bcctr` sequences; both
/// calls keep `r3 = this`, the second one through an explicit `mr r3,r31`.
pub unsafe fn da_en_door_initialize_state_open(this: usize) {
    platform::call1(vtable_method(this, 0x60, 0x29C), p32(this));
    platform::call1(vtable_method(this, 0x60, 0x2A0), p32(this));
}

/// Advances the `+0x544` emitter and latches the animation-finished word.
///
/// # Original
/// - Ghidra: `FUN_8002b510` at `0x8002B510` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002b510_FUN_8002b510.c`
///
/// # Arguments
/// - `this`: record with the emitter at `+0x544`, the animation at `+0x584`,
///   the latch at `+0x5D0` and the mode at `+0x5CC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call, one `0x80169020` probe, one latch write and - in mode `3`
/// only - one virtual `+0xD4` notification.
///
/// # Safety
/// The `+0x544` vtable and the `+0x584` animation record must be live.
///
/// # Confidence
/// high - `lwz r12,0x544(r3)` / `lwz r12,0x1c(r12)` / `addi r3,r3,0x544` /
/// `bcctr`, `bl 0x80169020`, `li r3,1` / `stw r3,0x5d0(r31)`,
/// `cmpi cr0,0,r0,3` and the `+0xD4` tail are literal.
///
/// # Note
/// The original loads `+0x5CC` before writing the latch and compares it after,
/// because the latch store targets a different word; the reconstruction writes
/// the latch first and then compares, with the same result.
pub unsafe fn da_en_door_execute_state_open(this: usize) {
    let door = DaEnDoor::at(this);
    platform::call1(vtable_method(this, 0x544, 0x1C), p32(door.unk_544_addr() as usize));
    if platform::call1(FANM_IS_STOP, p32(door.unk_584_addr() as usize)) != 0 {
        crate::game::layouts::DaEnDoor::at(this as usize).set_unk_5d0(1);
        if crate::game::layouts::DaEnDoor::at(this as usize).unk_5cc() == 3 {
            platform::call2(
                vtable_method(this, 0x60, 0xD4),
                p32(this),
                p32(DAT_80353050_A),
            );
        }
    }
}

/// Fires the open-door burst at the record position.
///
/// The raw position `+0xAC..+0xB4` is projected twice: once for sound `0x295`,
/// and once - through `0x8006CED0`, which adds the `+0xD0..+0xD8` offset - for
/// both the `"Wm_en_obakedoor"` effect and the `0x80066630` emitter. The effect
/// vector's height is then pinned to `F32_SDA2_7CA0_A` (2800.0).
///
/// # Original
/// - Ghidra: `FUN_8002b590` at `0x8002B590` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002b590_FUN_8002b590.c`
///
/// # Arguments
/// - `this`: record with the position at `+0xAC..+0xB4` and the offset at
///   `+0xD0..+0xD8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sound event, one effect spawn and one five-operand emitter submission.
///
/// # Safety
/// `this` must be live and both managers (`SDA_BASE - 0x5920`,
/// `SDA_BASE - 0x5940`) initialised.
///
/// # Confidence
/// high - the call graph, operands and the `stfs` of `0x452F0000` are literal;
/// the effect name at `0x80303648` is the same string the open-door twin in
/// `crate::game::bases` spawns. The `2800.0` height is an unnamed constant.
///
/// # Note
/// `0x8006A4B0` writes exactly two floats, so its buffer is modelled as a
/// two-element vector; the two `0x8006CED0` buffers are full three-float
/// vectors, and only the first one is overridden in `z`.
pub unsafe fn da_en_door_initialize_state_dummy(this: usize) {
    let body = DBaseActor::at(this);
    let mut sound_position = crate::platform::GuestLocal::new([0f32; 2]);
    platform::call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        p32(sound_position.as_mut_ptr() as usize),
        p32(body.pos().addr as usize),
    );
    platform::call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(SDA_BASE - 0x5920),
        0x295,
        p32(sound_position.as_mut_ptr() as usize),
        0,
    );

    let mut effect_position = crate::platform::GuestLocal::new([0f32; 3]);
    platform::call2(
        D_BASE_ACTOR_GET_CENTER_POS,
        p32(effect_position.as_mut_ptr() as usize),
        p32(this),
    );
    effect_position[2] = platform::read_f32(F32_SDA2_7CA0_A);
    platform::call5(
        M_EF_CREATE_EFFECT,
        p32(S_WM_EN_OBAKEDOOR_A),
        0,
        p32(effect_position.as_mut_ptr() as usize),
        0,
        0,
    );

    let mut emitter_position = crate::platform::GuestLocal::new([0f32; 3]);
    platform::call2(
        D_BASE_ACTOR_GET_CENTER_POS,
        p32(emitter_position.as_mut_ptr() as usize),
        p32(this),
    );
    platform::call5(
        FN_80066630_A,
        platform::read_u32(G_SDA_5940_A),
        p32(emitter_position.as_mut_ptr() as usize),
        0,
        1,
        0,
    );
}

/// Per-frame tick of the leaf/door state machine: reset, update, notify.
///
/// The body is three literal steps:
/// 1. virtual slot `+0x1C` on the record at `+0x544`, with the record address
///    as its only argument (a per-frame reset/advance);
/// 2. virtual slot `+0x2AC` on the owner at `+0x60`, with `this`;
/// 3. when `0x80169020(this + 0x584)` answers non-zero (the animation-player
///    "finished" test), virtual slot `+0x2A8` on the owner with `this`, then
///    virtual slot `+0xD4` with `this` and the BSS record `0x80353090`.
///
/// # Original
/// - Ghidra: `FUN_8002b690` at `0x8002B690` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002b690_FUN_8002b690.c`
///
/// # Arguments
/// - `this`: the actor; owner vtable at `+0x60`, record at `+0x544`,
///   animation at `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two or four indirect calls; the notification pair only runs after the
/// `+0x584` animation has finished.
///
/// # Safety
/// `this` must be a live actor; `*(this + 0x60)` and `*(this + 0x544)` must be
/// readable vtables, and `this + 0x584` must be a live animation record.
///
/// # Confidence
/// high - the three vtable slots (`0x1C`, `0x2AC`, `0x2A8`, `0xD4`), the
/// `cmpi`-against-zero test and the `0x80353090` operand are literal.
pub unsafe fn da_en_door_execute_state_close(this: usize) {
    let door = DaEnDoor::at(this);
    // Virtual +0x1C on the +0x544 record, with the record as argument.
    let reset = vtable_method(this, 0x544, 0x1C);
    platform::call1(reset, p32(door.unk_544_addr() as usize));

    // Virtual +0x2AC on the owner at +0x60.
    let update = vtable_method(this, 0x60, 0x2AC);
    platform::call1(update, p32(this));

    // 0x80169020(this + 0x584) != 0: the animation has finished.
    if platform::call1(FANM_IS_STOP, p32(door.unk_584_addr() as usize)) != 0 {
        // Virtual +0x2A8 on the owner at +0x60.
        let finish = vtable_method(this, 0x60, 0x2A8);
        platform::call1(finish, p32(this));

        // Virtual +0xD4 on the owner at +0x60 with the state record.
        let notify = vtable_method(this, 0x60, 0xD4);
        platform::call2(notify, p32(this), p32(DAT_80353090_B));
    }
}

/// Per-frame tick without the animation-finished arm.
///
/// Same two leading steps as [`da_en_door_execute_state_close`] (virtual `+0x1C` on the `+0x544`
/// record, then virtual `+0x298` on the owner at `+0x60`), but the notification
/// is gated by the state pair instead of the animation test: it fires only when
/// `+0x5D4` is non-zero **and** `+0x5CC` is `1` or `2`. The second test is
/// `addi r0,r3,-1` / `cmpli cr0,0,r0,0x1`, i.e. an unsigned `x - 1 < 2`, so
/// `0` and values above `2` both skip the notify.
///
/// # Original
/// - Ghidra: `FUN_8002b780` at `0x8002B780` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002b780_FUN_8002b780.c`
///
/// # Arguments
/// - `this`: the actor; owner vtable at `+0x60`, record at `+0x544`, state at
///   `+0x5CC`/`+0x5D4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two indirect calls, plus the `+0xD4` notification with the BSS record
/// `0x80353010` when the state pair matches.
///
/// # Safety
/// `this` must be a live actor and both vtables readable; `+0x5CC`/`+0x5D4`
/// must be readable words.
///
/// # Confidence
/// high - both guards and the `0x80353010` operand are literal, and the
/// unsigned `-1`/`cmpli 1` ladder is explicit in the disassembly.
pub unsafe fn da_en_door_execute_state_wait(this: usize) {
    let door = DaEnDoor::at(this);
    // Virtual +0x1C on the +0x544 record.
    let reset = vtable_method(this, 0x544, 0x1C);
    platform::call1(reset, p32(door.unk_544_addr() as usize));

    // Virtual +0x298 on the owner at +0x60.
    let update = vtable_method(this, 0x60, 0x298);
    platform::call1(update, p32(this));

    // (*(this + 0x5D4) != 0) && (*(this + 0x5CC) - 1U < 2)
    if crate::game::layouts::DaEnDoor::at(this as usize).unk_5d4() != 0
        && crate::game::layouts::DaEnDoor::at(this as usize).unk_5cc().wrapping_sub(1) < 2
    {
        let notify = vtable_method(this, 0x60, 0xD4);
        platform::call2(notify, p32(this), p32(DAT_80353010_B));
    }
}

/// Deleting-destructor wrapper: destroy the record, then free it when asked.
///
/// Byte-for-byte the same body as [`s_f_state_id_da_en_dfpakkun_destruct`]: `0x8015F800(this, 0)` for a
/// non-null record, then `0x802B9280(this)` only when `free > 0`. The first
/// argument is always returned unchanged.
///
/// # Original
/// - Ghidra: `FUN_8002bcc0` at `0x8002BCC0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002bcc0_FUN_8002bcc0.c`
///
/// # Arguments
/// * `this` - record to destroy; may be null.
/// * `free` - release flag; only values above zero free the record.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Runs the record destructor and, for `free > 0`, the deallocator.
///
/// # Safety
/// `this` must be null or a live record of this class.
///
/// # Confidence
/// high - the guard, the `cmpi cr0,31` (`> 0`) test and both call targets are
/// literal.
pub unsafe fn s_f_state_id_da_en_door_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        platform::call2(S_STATE_ID_DT, p32(this), 0);
        if free > 0 {
            platform::call1(DL, p32(this));
        }
    }
    this
}

/// `0x802DCBFC` forward: `interface_call` reads the descriptor at the first operand's
/// second is passed twice.
///
/// The raw words are `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` /
/// `bl 0x802dcbfc`, so the descriptor at `a + 0x18` travels in `r12` and the
/// object itself in `r5`, while `r3`/`r4` both receive `b`. This is the same
/// shape and the same descriptor offset as [`s_f_state_id_da_en_bros_base_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_8002bde0` at `0x8002BDE0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002bde0_FUN_8002bde0.c`
/// - observed: the decompiled body prints `FUN_802dcbfc(b, b, a)` because the
///   export drops the `r12` operand.
///
/// # Arguments
/// - `a`: object whose descriptor lives at `+0x18`.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a + 0x18` must address a live three-word descriptor.
///
/// # Confidence
/// high - five literal instructions; the `r12` selector matches the trampoline
/// documented at `0x802DCBFC`.
pub unsafe fn s_f_state_id_da_en_door_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Twin of [`s_f_state_id_da_en_door_execute_state`] with the descriptor at `a + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8002be10` at `0x8002BE10` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002be10_FUN_8002be10.c`
///
/// # Arguments
/// - `a`: object whose descriptor lives at `+0x24`.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a + 0x24` must address a live three-word descriptor.
///
/// # Confidence
/// high - byte-identical to [`s_f_state_id_da_en_door_execute_state`] apart from `addi r12,r5,0x24`.
pub unsafe fn s_f_state_id_da_en_door_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}
