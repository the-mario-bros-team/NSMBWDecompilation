//! `daEnSakasaTogezo_c`: 14 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Enters the upside-down `walk` state: rebinds the clip when the object
/// belongs to the `0x80B77CF0` group, then seeds the side speed and angle.
///
/// # Original
/// - Ghidra: `FUN_80af9290` at `0x80AF9290` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9290_FUN_80af9290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Side effects
/// May rebind the `walk` clip on `+0x83C`, and writes `+0x102`, `+0x100`,
/// `+0xE8`, `+0xEC`, `+0xF0`, `+0x9D4`, `+0x77C` and `+0x114`.
///
/// # Safety
/// The owner object at `+0x394` and its `+0x2C` resolve slot must be live.
///
/// # Confidence
/// medium - every value and call is literal; the state identity is inferred
/// from the clip name and the two halfword angle writes.
pub unsafe fn fn_80af9290(this: usize) {
    let owner_vtable = platform::read_u32(this + 0x394) as usize;
    let get_object = platform::read_u32(owner_vtable + 0x2C) as usize;
    let object = call1(get_object, (this + 0x394) as u32) as usize;
    let object_vtable = platform::read_u32(object) as usize;
    let contains = platform::read_u32(object_vtable + 0x18) as usize;
    if call2(contains, object as u32, crate::platform::rel(EN88_WORD_80B77CF0) as u32) != 0 {
        let clip = call2(
            EN88_FN_8023A0B0,
            (this + 0x7F8) as u32,
            crate::platform::rel(EN88_STR_80B647F4) as u32,
        );
        let mut clip_word = crate::platform::GuestLocal::new( [clip]);
        call4(
            EN88_FN_801651F0,
            (this + 0x83C) as u32,
            (this + 0x7FC) as u32,
            clip_word.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            EN88_FN_80169F80,
            read_f32(crate::platform::rel(EN88_FLOAT_80B31598)) as f64,
            (this + 0x7FC) as u32,
            (this + 0x83C) as u32,
        );
        call2_f64(
            EN88_FN_801680E0,
            read_f32(crate::platform::rel(EN88_FLOAT_80B3159C)) as f64,
            (this + 0x83C) as u32,
        );
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(crate::platform::rel(EN88_TBL_80B31570) + side * 2)) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((0x8000 as u16) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(EN88_TBL_8042B6B0 + side * 4)));
    let zero = platform::read_u32(crate::platform::rel(EN88_FLOAT_80B3158C));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    let alternate = if (platform::read_u32(this + 4) >> 0x10) & 1 == 0 {
        1
    } else {
        0
    };
    platform::write_u32(this + 0x9D4, alternate);
    platform::write_u32(this + 0x77C, 3);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(EN88_FLOAT_80B315A0))));
}

/// Frame step of the upside-down walk state: tracks the contact/ground state
/// and either enters the slide or returns to `0x80B77CF0`.
///
/// # Original
/// - Ghidra: `FUN_80af93c0` at `0x80AF93C0` (464 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af93c0_FUN_80af93c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Side effects
/// Runs the base updates and the holder step, reads the `0x80064740` probe,
/// may call [`fn_80af8cd0`], and dispatches `0x80B77CF0`.
///
/// # Safety
/// The holder at `+0x7FC`, the `+0x1EC` controller and the probe layer must
/// be valid.
///
/// # Confidence
/// medium - every call and comparison is literal; `0x80075CA0`'s output is
/// used only as a ground height, which is inferred from the two-float
/// signature.
pub unsafe fn fn_80af93c0(this: usize) {
    if platform::read_u32(this + 0x9D4) == 0 {
        let manager = platform::read_u32(DAT_80429D40) as usize;
        if platform::read_u32(manager + 0x3C) != 0 {
            return;
        }
        platform::write_u32(this + 0x9D4, 1);
    }
    release_via_slot(this + 0x7FC, 0x1C);
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    let mut surface = crate::platform::GuestLocal::new( [0.0f32; 2]);
    let probe = call2(
        FN_80064740,
        this as u32,
        surface.as_mut_ptr() as u32,
    ) as usize;
    if probe == 0 || read_f32(crate::platform::rel(EN88_FLOAT_80B315B0)) <= surface[0].abs() {
        let grounded = call2(FN_8006EF40, (this + 0x1EC) as u32, 0);
        if grounded != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN88_FLOAT_80B3158C))));
        }
        let hit = call1(FN_80097050, this as u32);
        if hit == 0 {
            if grounded == 0 {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN88_FLOAT_80B3158C))));
                switch_state(this, crate::platform::rel(EN88_WORD_80B77CF0));
            } else {
                let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
                let mut point = crate::platform::GuestLocal::new( [
                    crate::game::layouts::DBaseActor::at(this as usize).pos().x() + read_f32(crate::platform::rel(EN88_TBL_80B315A8) + side * 4),
                    crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(EN88_FLOAT_80B315B4)),
                    crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
                ]);
                let mut ground = crate::platform::GuestLocal::new( [0.0f32; 2]);
                let found = call4(
                    EN88_FN_80075CA0,
                    point.as_mut_ptr() as u32,
                    ground.as_mut_ptr() as u32,
                    crate::game::layouts::DActor::at(this as usize).layer() as u32,
                    1,
                );
                if found == 0
                    || read_f32(crate::platform::rel(EN88_FLOAT_80B315B4)) < ground[0] - point[1]
                {
                    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN88_FLOAT_80B3158C))));
                    switch_state(this, crate::platform::rel(EN88_WORD_80B77CF0));
                }
            }
        } else {
            switch_state(this, crate::platform::rel(EN88_WORD_80B77CF0));
        }
    } else {
        platform::in_frame(crate::platform::rel(0x80AF_8CD0u32), || fn_80af8cd0(this, probe));
    }
}

/// Frame step of the upside-down turn state: runs the base updates, then
/// returns to `0x80B77CB0` when the `+0x2E4` test reports the turn is done.
///
/// # Original
/// - Ghidra: `FUN_80af95d0` at `0x80AF95D0` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af95d0_FUN_80af95d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Side effects
/// Steps the `+0x7FC` holder, runs the three base updates, writes `+0xE8`
/// and dispatches `0x80B77CB0`.
///
/// # Safety
/// The `+0x7FC` holder, `+0x1EC` controller and `+0x60` vtable must be valid.
///
/// # Confidence
/// medium - every call and offset is literal; the `+0x2E4` slot's meaning is
/// inferred from the state change it guards.
pub unsafe fn fn_80af95d0(this: usize) {
    release_via_slot(this + 0x7FC, 0x1C);
    call1(FN_80096F60, this as u32);
    call2(FN_8006EF40, (this + 0x1EC) as u32, crate::game::layouts::DActor::at(this as usize).bc().unk_88());
    call1(FN_80097050, this as u32);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let finished = call1(platform::read_u32(vtable + 0x2E4) as usize, this as u32);
    if finished != 0 {
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(EN88_TBL_8042B6B0 + side * 4)));
        switch_state(this, crate::platform::rel(EN88_WORD_80B77CB0));
    }
}


/// Registers the three `daEnSakasaTogezo_c` states.
///
/// States: `Saka_` (truncated upside-down wait), `Saka_` (second truncated
/// variant) and `Slid_` (truncated slide). The first two share vtable
/// `0x80B64C38` and callback `0x80AF9B40`; `Slid_` uses vtable `0x80B64C04`,
/// callback `0x80AF9BA0` and extra callback `0x80AF9C00`.
///
/// # Original
/// - Ghidra: `FUN_80af98a0` at `0x80AF98A0` (664 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af98a0_FUN_80af98a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates three `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - three distinct `daEnSakasaTogezo_c::StateID_*` strings.
pub unsafe fn register_sakasa_togezo_states() {
    register_state(
        crate::platform::rel(0x80B7_7CA0),
        crate::platform::rel(0x80B7_7CB0),
        crate::platform::rel(0x80B6_4B90), // StateID_Saka_ (truncated)
        crate::platform::rel(0x80B6_4C38),
        crate::platform::rel(0x80B6_4B20),
        crate::platform::rel(0x80AF_9B40),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7CE0),
        crate::platform::rel(0x80B7_7CF0),
        crate::platform::rel(0x80B6_4BB8), // StateID_Saka_ (second truncated)
        crate::platform::rel(0x80B6_4C38),
        crate::platform::rel(0x80B6_4B44),
        crate::platform::rel(0x80AF_9B40),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7D20),
        crate::platform::rel(0x80B7_7D2C),
        crate::platform::rel(0x80B6_4BE0), // StateID_Slid_ (truncated)
        crate::platform::rel(0x80B6_4C04),
        crate::platform::rel(0x80B6_4B68),
        crate::platform::rel(0x80AF_9BA0),
        Some(call0_ret_u32(crate::platform::rel(0x80AF_9C00))),
    );
}

/// Allocating constructor of the `0x9D8`-byte `daEnSakasaTogezo_c` actor.
///
/// The body installs the intermediate vtable `0x803063F8`, builds the
/// embedded `+0x7DC` holder, the `+0x7FC` animation holder and the `+0x83C`
/// colour holder (vtable `0x80B330E0`), arms the `+0x89C` helper through its
/// `+0x98` slot, then installs the final class vtable `0x80B647FC`.
///
/// # Original
/// - Ghidra: `FUN_80af8a00` at `0x80AF8A00` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8a00_FUN_80af8a00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - none.
///
/// # Returns
/// The new actor, or `0` when allocation fails.
///
/// # Side effects
/// Allocates `0x9D8` bytes and initialises every embedded holder.
///
/// # Safety
/// Must run with the allocator (`0x801628C0`) available.
///
/// # Confidence
/// high - the allocation size, all offsets and both vtables are literal.
pub unsafe fn fn_80af8a00() -> usize {
    let this = call1(FN_801628C0, 0x9D8) as usize;
    if this != 0 {
        call1(FN_80037EF0, this as u32);
        platform::write_u32(this + 0x60, EN88_WORD_803063F8 as u32);
        call1(FN_80069020, (this + 0x7DC) as u32);
        platform::write_u32(this + 0x7F8, 0);
        call1(FN_80169CD0, (this + 0x7FC) as u32);
        call1(FN_80168D10, (this + 0x83C) as u32);
        platform::write_u32(this + 0x83C, crate::platform::rel(EN88_VT_80B330E0) as u32);
        platform::write_u32(this + 0x874, 0);
        call1(FN_8016A2F0, (this + 0x878) as u32);
        platform::write_u16(this + 0x88C, 0);
        call1(FN_802D7AA0, (this + 0x89C) as u32);
        platform::write_u32(this + 0x9B0, 0);
        platform::write_u32(this + 0x9B4, 0);
        platform::write_u8(this + 0x9B8, 0);
        platform::write_u8(this + 0x9B9, 0);
        platform::write_u32(this + 0x9BC, 0);
        platform::write_u32(this + 0x9C0, 0);
        platform::write_u32(this + 0x89C, EN88_WORD_8032989C as u32);
        let helper_vtable = platform::read_u32(this + 0x89C) as usize;
        let helper_init = platform::read_u32(helper_vtable + 0x98) as usize;
        call1(helper_init, (this + 0x89C) as u32);
        platform::write_u32(this + 0x60, crate::platform::rel(EN88_VT_80B647FC) as u32);
    }
    this
}

/// Enters the `Slid_` state: seeds the slide speed, the side byte, the
/// `+0x614`/`+0x630` attack blocks and the sound, then dispatches
/// `0x80353A64`.
///
/// # Original
/// - Ghidra: `FUN_80af8cd0` at `0x80AF8CD0` (396 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8cd0_FUN_80af8cd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
/// - `target`: object whose `+0xAC` x position decides the side byte.
///
/// # Side effects
/// Writes `+0x7C4`, `+0x77C`, `+0xB0`, `+0x100`, `+0x348`, `+0x114`,
/// `+0xE8..+0xFC`, `+0x38D`, `+0x178`, `+0x175`, `+0x284`, the `+0x614`
/// attack block, plays sound `0x1BC`, arms `0x800B86F0` and switches to
/// `0x80353A64`.
///
/// # Safety
/// `this` and `target` must be live; the `target` vtable `+0x6C` slot is
/// called.
///
/// # Confidence
/// medium - every value and call is literal; the roles of `+0x38D` and
/// `+0x284` are inferred from their use as a colour/type transfer.
pub unsafe fn fn_80af8cd0(this: usize, target: usize) {
    platform::write_u8(this + 0x7C4, 1);
    platform::write_u32(this + 0x77C, 0);
    write_f32(
        this + 0xB0,
        read_f32(this + 0xB0) - read_f32(crate::platform::rel(EN88_FLOAT_80B31584)),
    );
    platform::write_u16(this + 0x100, 0x8000);
    let mirrored = read_f32(target + 0xAC) < read_f32(this + 0xAC);
    platform::write_u8(this + 0x348, mirrored as u8);
    let zero = platform::read_u32(crate::platform::rel(EN88_FLOAT_80B3158C));
    platform::write_u32(this + 0x114, platform::read_u32(crate::platform::rel(EN88_FLOAT_80B31588)));
    platform::write_u32(this + 0xE8, zero);
    platform::write_u32(this + 0xEC, zero);
    platform::write_u32(this + 0xF0, zero);
    platform::write_u32(this + 0xF4, zero);
    platform::write_u32(this + 0xF8, platform::read_u32(crate::platform::rel(EN88_FLOAT_80B31590)));
    platform::write_u32(this + 0xFC, zero);

    let vtable = platform::read_u32(target + 0x60) as usize;
    let get_type = platform::read_u32(vtable + 0x6C) as usize;
    let type_ptr = call1(get_type, target as u32) as usize;
    platform::write_u8(this + 0x38D, platform::read_u8(type_ptr));
    platform::write_u32(this + 0x178, platform::read_u32(this + 0x178) | 0xA0);
    platform::write_u8(this + 0x175, 9);
    call5(
        FN_8006D090,
        (this + 0x1EC) as u32,
        this as u32,
        EN88_FN_802EE7D0 as u32,
        (this + 0x614) as u32,
        (this + 0x630) as u32,
    );
    platform::write_u8(this + 0x284, platform::read_u8(this + 0x38D));

    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(FN_8006A4B0, position.as_mut_ptr() as u32, (this + 0xAC) as u32);
    call4(
        FN_80197F00,
        platform::read_u32(DAT_80429D5C),
        0x1BC,
        position.as_mut_ptr() as u32,
        0,
    );
    call4(EN88_FN_800B86F0, (this + 0x484) as u32, 0, 0, 4);
    switch_state(this, EN88_WORD_80353A64);
    platform::write_u8(this + 0x38D, 0xFF);
    platform::write_u32(
        this + 0x614,
        platform::read_u32(this + 0x614) & 0xFFF3_FFFF,
    );
    platform::write_u32(
        this + 0x620,
        platform::read_u32(this + 0x620) & 0xFFF3_FFFF,
    );
    platform::write_u32(
        this + 0x630,
        platform::read_u32(this + 0x630) & 0xFFF3_FFFF,
    );
    platform::write_u32(
        this + 0x640,
        platform::read_u32(this + 0x640) & 0xFFF3_FFFF,
    );
}

/// Reports whether the slide attack is still running; once `+0x77C` reaches
/// three it registers the hit record instead.
///
/// # Original
/// - Ghidra: `FUN_80af9170` at `0x80AF9170` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9170_FUN_80af9170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; phase at `+0x77C`.
///
/// # Returns
/// `0x8003E6E0()` while the phase is below three, otherwise the
/// `0x800B8700` word.
///
/// # Side effects
/// In the late branch, registers and arms a fifteen-word record
/// (`{0, x, y - 4.0, z, 1.15 x 3, 0.0 x 8}`).
///
/// # Safety
/// `this` and the `+0x484` layer must be valid.
///
/// # Confidence
/// high - the phase test, every record value and the `0x3C` lifetime are
/// literal.
pub unsafe fn fn_80af9170(this: usize) -> u32 {
    // observed: `cmpwi r0,3` (signed); r3 is still `this` at the `bl`, and
    // `0x8003E6E0` reads it.
    if platform::read_i32(this + 0x77C) < 3 {
        return call1(EN88_FN_8003E6E0, this as u32);
    }
    let mut record = crate::platform::GuestLocal::new( [0u32; 15]);
    record[0] = 0;
    record[1] = platform::read_u32(this + 0xAC);
    record[2] = (read_f32(this + 0xB0) - read_f32(crate::platform::rel(EN88_FLOAT_80B31584))).to_bits();
    record[3] = platform::read_u32(this + 0xB4);
    for word in record.iter_mut().take(7).skip(4) {
        *word = platform::read_u32(crate::platform::rel(EN88_FLOAT_80B31594));
    }
    for word in record.iter_mut().skip(7) {
        *word = platform::read_u32(crate::platform::rel(EN88_FLOAT_80B3158C));
    }
    let result = call3(
        EN88_FN_800B8700,
        (this + 0x484) as u32,
        record.as_mut_ptr() as u32,
        1,
    );
    call4(
        EN88_FN_802DCA98,
        record.as_mut_ptr() as u32,
        crate::platform::rel(EN88_FN_80A0B5A0) as u32,
        0x3C,
        1,
    );
    result
}

/// State-descriptor normaliser of the following `0x800`-byte sibling; the
/// callback registered for the two `Saka_` records of
/// [`register_sakasa_togezo_states`].
///
/// # Original
/// - Ghidra: `FUN_80af9b40` at `0x80AF9B40` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9b40_FUN_80af9b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: state object; `0` is accepted and returned unchanged.
/// - `count`: positive selects the second-stage initialiser.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for a positive `count`,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live state object when non-zero.
///
/// # Confidence
/// high - the guard, the calls and the return are literal.
pub unsafe fn fn_80af9b40(this: u32, count: u32) -> u32 {
    if this != 0 {
        call2(FN_8015F800, this, 0);
        if (count as i32) > 0 {
            call1(FN_802B9280, this);
        }
    }
    this
}

/// Second normaliser copy, registered for the `Slid_` record of
/// [`register_sakasa_togezo_states`].
///
/// # Original
/// - Ghidra: `FUN_80af9ba0` at `0x80AF9BA0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9ba0_FUN_80af9ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: state object; `0` is accepted and returned unchanged.
/// - `count`: positive selects the second-stage initialiser.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for a positive `count`,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live state object when non-zero.
///
/// # Confidence
/// high - byte-identical to [`fn_80af9b40`]; the 4-byte size difference is
/// alignment padding only.
pub unsafe fn fn_80af9ba0(this: u32, count: u32) -> u32 {
    if this != 0 {
        call2(FN_8015F800, this, 0);
        if (count as i32) > 0 {
            call1(FN_802B9280, this);
        }
    }
    this
}

/// Returns the extra word installed on the `Slid_` state record.
///
/// # Original
/// - Ghidra: `FUN_80af9c00` at `0x80AF9C00` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9c00_FUN_80af9c00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80353A64`, the state word [`fn_80af8cd0`] dispatches.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the function only returns a constant.
///
/// # Confidence
/// high - the return value is literal.
pub unsafe fn fn_80af9c00() -> u32 {
    EN88_WORD_80353A64 as u32
}

/// Second `+0x30` chain walker, identical in shape to [`fn_80af8800`].
///
/// # Original
/// - Ghidra: `FUN_80af9cf0` at `0x80AF9CF0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9cf0_FUN_80af9cf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: node to start from; the first tested node is `+0x30`.
///
/// # Returns
/// The node at which the `vtable[+0x0C]` test returned non-zero.
///
/// # Side effects
/// Calls the `+0x0C` slot of each visited node's vtable.
///
/// # Safety
/// Every `+0x30` chain entry must be a live object with a readable vtable.
///
/// # Confidence
/// high - the five unrolled tests and the recursive tail are literal.
pub unsafe fn fn_80af9cf0(this: usize) -> usize {
    let mut current = this;
    for _ in 0..5 {
        let node = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(node) as usize;
        let test = platform::read_u32(vtable + 0xC) as usize;
        if call1(test, node as u32) != 0 {
            return current;
        }
        current = node;
    }
    platform::in_frame(crate::platform::rel(0x80AF_9CF0u32), || fn_80af9cf0(platform::read_u32(current + 0x30) as usize))
}

/// Second `:`-suffix name predicate, identical in shape to
/// [`fn_80af88e0`].
///
/// # Original
/// - Ghidra: `FUN_80af9dd0` at `0x80AF9DD0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9dd0_FUN_80af9dd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object with a `+0x00` vtable whose `+0x20` slot returns its name.
/// - `name`: C string to compare against.
///
/// # Returns
/// `true` when both suffixes are equal.
///
/// # Side effects
/// Two `strchr` and one `strcmp` call; no memory writes.
///
/// # Safety
/// Both names must be valid NUL-terminated strings.
///
/// # Confidence
/// high - the two scans and the comparison are literal.
pub unsafe fn fn_80af9dd0(this: usize, name: u32) -> bool {
    let colon = call2(EN88_FN_802E1C40, name, 0x3A);
    let expected = if colon != 0 { colon + 1 } else { name };
    let vtable = platform::read_u32(this) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own = call1(get_name, this as u32);
    let own_colon = call2(EN88_FN_802E1C40, own, 0x3A);
    call2(EN88_FN_802E1AB4, own_colon + 1, expected) == 0
}

/// Deleting-destructor forwarder; the first 48-byte thunk of the sibling
/// skeleton.
///
/// # Original
/// - Ghidra: `FUN_80af9e90` at `0x80AF9E90` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9e90_FUN_80af9e90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand must be valid; `interface_call` models
/// it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80af9e90(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`fn_80af9e90`].
///
/// # Original
/// - Ghidra: `FUN_80af9ec0` at `0x80AF9EC0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9ec0_FUN_80af9ec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand must be valid; `interface_call` models
/// it.
///
/// # Confidence
/// medium - byte-identical to [`fn_80af9e90`]; the hidden operand is not
/// modelled.
pub unsafe fn fn_80af9ec0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
