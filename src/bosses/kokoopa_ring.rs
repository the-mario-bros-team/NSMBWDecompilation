//! `daKokoopaRing_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Spawns the magic-attack effect and selects the default interface state when
/// `+0x530` is set.
///
/// # Original
/// `FUN_806b7a60`, `0x806b7a60`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b7a60_FUN_806b7a60.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `wendy` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_806b79e0`] and, when `+0x530` is non-zero, virtual `+0x18` on the
/// interface with state `0x8082C5C0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the gate and both calls are explicit.
pub unsafe fn fn_806b7a60(actor: usize) {
    // observed: the C drops the `this` argument of 0x806B79E0; it stays in r3.
    fn_806b79e0(actor);
    if platform::read_u32(actor + 0x530) != 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_C5C0));
    }
}

/// Refreshes the model and either retires the actor or runs the ring-burst
/// path.
///
/// # Original
/// `FUN_806b7ad0`, `0x806b7ad0`, 128 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b7ad0_FUN_806b7ad0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `wendy` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x60` virtual `+0x98`, queries the interface state, then either
/// calls `0x80162510(actor)` or `0x806B7690(actor)`.
///
/// # Safety
/// `actor` must be live; `0x806B7690` is GQR-rejected and stays an address.
///
/// # Confidence
/// high - the branch and both callees are explicit.
pub unsafe fn fn_806b7ad0(actor: usize) {
    // observed: the C prints no `this` for slot +0x98; it remains in r3.
    actor_method0(actor, 0x98);

    let interface = vmethod0(actor + 0x394, 0x2C) as usize;
    if vmethod1(interface, 0x14, crate::platform::rel(0x8082_C5C0)) == 0 {
        abi_call1!(0x8016_2510, actor);
    } else {
        // unknown: 0x806B7690 ends in a paired-single reconstruction.
        abi_call1!(crate::platform::rel(0x806B_7690), actor);
    }
}

/// Casts a downward probe and raises the impact effect and sound when close.
///
/// The ray starts at `{+0xAC, value, 6500.0}` and its returned distance must be
/// within `32.0` of the input height. The close flag is packed into bit 0 of the
/// effect argument with the player byte in bits 16-31, and the sound slot is
/// `7` normally and `6` while `+0x1040` is set.
///
/// # Original
/// - Ghidra: `FUN_806b7b70` at `0x806B7B70` (344 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b7b70_FUN_806b7b70.c`
///
/// # Arguments
/// * `this` - actor: probe origin `+0xAC`, player byte `+0x38F`, flag
///   `+0x1040`.
/// * `value` - probe height (arrives in `f1`: `fmr f31,f1`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits one `0x800929F0` effect, one `0x80078410` sound and one `0x80198FC0`
/// line.
///
/// # Safety
/// `this` must be a live actor and the three singletons `[0x80429EE8]`,
/// `[0x80429DD0]`, `[0x80429D60]` loaded.
///
/// # Confidence
/// medium - every operand, branch and store is literal; the upper bits of the
/// packed effect argument are not used by this body but their meaning is not
/// visible here.
pub unsafe fn fn_806b7b70(this: usize, value: f32) {
    let mut distance = crate::platform::GuestLocal::new( [0u32; 2]);
    let origin = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
        value.to_bits(),
        platform::read_u32(crate::platform::rel(0x807C_AB60)), // 6500.0
    ]);
    let hit = abi_call5!(
        0x8007_57B0,
        origin.as_ptr() as usize,
        distance.as_mut_ptr() as usize,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        1,
        0xFFFF_FFFFu32
    );
    let mut close = false;
    if hit != 0
        && value - platform::read_f32(distance.as_ptr() as usize)
            < platform::read_f32(crate::platform::rel(0x807C_AB64)) // 32.0
    {
        close = true;
    }
    let mut flag = 0u32;
    if crate::game::layouts::DaKokoopaRing::at(this as usize).unk_1040() == 0 && close {
        flag = 1;
    }

    let one = platform::read_f32(crate::platform::rel(0x807C_AB54)); // 1.0
    let colour = crate::platform::GuestLocal::new( [one, one, one]);
    // observed: `rlwimi r5,r0,1,31,31` merges exactly bit 0, so the flag is not
    // shifted; bits 16-31 carry the player byte.
    let packed = ((crate::game::layouts::DActor::at(this as usize).layer() as u32) << 16) | flag;
    abi_call5!(
        0x8009_29F0,
        platform::read_u32(0x8042_9EE8),
        origin.as_ptr() as usize,
        packed,
        0xFFFF_FFFFu32,
        colour.as_ptr() as usize
    );

    let slot = if crate::game::layouts::DaKokoopaRing::at(this as usize).unk_1040() != 0 {
        6
    } else {
        7
    };
    call_f32x2_u32x2(
        0x8007_8410,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        value,
        platform::read_u32(0x8042_9DD0),
        slot,
    );

    let mut line = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, line.as_mut_ptr() as usize, origin.as_ptr() as usize);
    abi_call5!(
        0x8019_8FC0,
        platform::read_u32(0x8042_9D60),
        0x282,
        line.as_ptr() as usize,
        (crate::game::layouts::DaKokoopaRing::at(this as usize).unk_1040() as i8) as i32 as u32,
        0
    );
}

/// Initialises the `0x1048`-byte `wendy_ring` effect object.
///
/// # Original
/// - Ghidra: `FUN_806b7cd0` at `0x806B7CD0` (1704 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b7cd0_FUN_806b7cd0.c`
///
/// # Arguments
/// * `this` - object to initialise; at least `0x1048` bytes, with the class
///   vtable at `+0x60` and the two NW4R effect handles at `+0x1274`/`+0x1388`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the frame-rate cell `+0x100C`; five slot remainders at
/// `+0xCC0..+0xCD0`; 120 pose vectors at `+0x540` and their 120 weights at
/// `+0xAE0`; the ring direction at `+0xE8..+0xF0`; the flag byte `+0x348`; one
/// `0xA4`-byte record per `+0x53C` entry at `+0xCD4`; twelve counters at
/// `+0x1010..+0x103C`; `+0x1040` and `+0x1044`. Calls `0x806B7340`,
/// `0x806B7690`, `0x800E78E0` and the two `+0xA0` effect virtuals.
///
/// # Safety
/// `this` must be a live, writable `0x1048`-byte object carrying the vtable
/// groups named above.
///
/// # Confidence
/// medium - every guard, store, constant and call target is literal; the two
/// `psq_l ...,qr3,w1` conversions in block T depend on the main.dol GQR3 word
/// (no `mtspr GQRn` exists in `d_basesNP`). The `1/256` compensation multiplier
/// at `0x807CAB68` pins that descriptor to S16/scale 8, so both conversions are
/// written as `(s16)half / 256`.
pub unsafe fn fn_806b7cd0(this: usize) {
    // Block Q - `+0x100C` ends up 1.0 on all three paths. The two 1.0 cells are
    // distinct (`0x807CAB54` and `0x807CABD4`) but hold the same value, and both
    // `bl` sites pass `this` (r3 is never rewritten before them).
    let rate = if fn_806b7830(this) == 0 {
        platform::read_f32(crate::platform::rel(0x807C_AB54))
    } else if fn_806b7830(this) == 1 {
        platform::read_f32(crate::platform::rel(0x807C_ABD4))
    } else {
        platform::read_f32(crate::platform::rel(0x807C_AB54))
    };
    crate::game::layouts::DaKokoopaRing::at(this as usize).set_unk_100c(rate);

    // Block R - `(120 - period) % 120` for the five slot periods. The stream
    // uses the signed `% 120` idiom (`mulhw 0x88888889`, `srawi 6`, sign fix),
    // which is exact for these non-negative operands.
    let periods = [
        crate::platform::rel(0x807C_AB98usize),
        crate::platform::rel(0x807C_AB9C),
        crate::platform::rel(0x807C_ABA0),
        crate::platform::rel(0x807C_ABA4),
        crate::platform::rel(0x807C_ABA8),
    ];
    for (index, cell) in periods.iter().enumerate() {
        let period = platform::read_u32(*cell) as i32;
        platform::write_u32(this + 0xCC0 + index * 4, ((120 - period) % 120) as u32);
    }

    // Block S - fifteen unrolled groups of eight slots, i.e. 120 pose vectors
    // at `+0x540` (stride 12) and 120 copies of `+0x100C` at `+0xAE0`.
    let position = [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ];
    let weight = crate::game::layouts::DaKokoopaRing::at(this as usize).unk_100c();
    for slot in 0..120usize {
        let vector = this + 0x540 + slot * 12;
        platform::write_f32(vector, position[0]);
        platform::write_f32(vector + 4, position[1]);
        platform::write_f32(vector + 8, position[2]);
        platform::write_f32(this + 0xAE0 + slot * 4, weight);
    }

    // Block T - the ring direction. `fn_806b7800` returns 0 or 1 and indexes the
    // two-entry 1.2 float pair at `0x807CAB7C`.
    let variant = fn_806b7800(this) as usize;
    let radius = platform::read_f32(crate::platform::rel(0x807C_AB7C) + variant * 4);
    // observed: `rlwinm r0,r0,13,0,18` is `slwi r0,r0,13`, so only the low three
    // bits of `+0x1048` survive in the halfword that `sth`/`extsh` handle.
    let half = (crate::game::layouts::DaKokoopaRing::at(this as usize).unk_1048() << 13) as u16;
    let radians = (half as i16) as f32 * platform::read_f32(crate::platform::rel(0x807C_AB68));
    // inferred: 0x80237C40 is the cosine helper and 0x80237BD0 the sine helper
    // (they feed the x/z pair here and the z/x pair in fn_807669b0).
    let cosine = f32_of_f32(0x8023_7C40, radians);
    let sine = f32_of_f32(0x8023_7BD0, radians);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(radius * cosine);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(radius * sine);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(platform::read_f32(crate::platform::rel(0x807C_AB48)));
    // observed: `addi -0x4000` + `clrlwi 16` + `cmplwi 0x7fff` + `cntlzw` is the
    // halfword test `(u16)(half - 0x4000) <= 0x7FFF`.
    crate::game::layouts::DActor::at(this as usize).set_facing((half.wrapping_sub(0x4000) <= 0x7FFF) as u8);

    // Block U - one 0xA4-byte record per `+0x53C` entry, with the weight table at
    // `0x807CAB84` (0.75, 0.70, 0.42, 0.28, 0.20) scaled by 10.0.
    let records = crate::game::layouts::DaKokoopaRing::at(this as usize).unk_53c();
    for record in 0..records as usize {
        let base = this + 0xCD4 + record * 0xA4;
        abi_call3!(0x8008_C3E0, base, this, crate::platform::rel(0x807F_5D94u32));
        let table = platform::read_u32(this + 0xCC0 + record * 4) as usize;
        let scale =
            platform::read_f32(crate::platform::rel(0x807C_AB84) + record * 4) * platform::read_f32(crate::platform::rel(0x807C_ABCC));
        let value = platform::read_f32(this + 0xAE0 + table * 4) * scale;
        platform::write_f32(this + 0xCF8 + record * 0xA4, value);
        platform::write_f32(this + 0xCFC + record * 0xA4, value);
        abi_call1!(0x8008_C330, base);
    }

    // Block V - twelve counters. Three are copied raw from the `0x807F5DB8..`
    // block; the other nine go through the 0x43300000 signed-int ladder.
    crate::game::layouts::DaKokoopaRing::at(this as usize).set_unk_1010(platform::read_u32(crate::platform::rel(0x807F_5DB8)));
    crate::game::layouts::DaKokoopaRing::at(this as usize).set_unk_1020(platform::read_u32(crate::platform::rel(0x807F_5DC8)));
    crate::game::layouts::DaKokoopaRing::at(this as usize).set_unk_1030(platform::read_u32(crate::platform::rel(0x807F_5DD8)));
    let ladder = platform::read_f32(crate::platform::rel(0x807C_AB6C)); // 4096.0
    let weight = platform::read_f32(crate::platform::rel(0x807C_AB84)); // 0.75
    let sources = [
        crate::platform::rel(0x807F_5DBCusize),
        crate::platform::rel(0x807F_5DC0),
        crate::platform::rel(0x807F_5DC4),
        crate::platform::rel(0x807F_5DCC),
        crate::platform::rel(0x807F_5DD0),
        crate::platform::rel(0x807F_5DD4),
        crate::platform::rel(0x807F_5DDC),
        crate::platform::rel(0x807F_5DE0),
        crate::platform::rel(0x807F_5DE4),
    ];
    let targets = [
        0x1014usize, 0x1018, 0x101C, 0x1024, 0x1028, 0x102C, 0x1034, 0x1038, 0x103C,
    ];
    for index in 0..9 {
        // observed: `xoris 0x8000` with the 2^52 magic double at `0x807CAB70`
        // reads each raw word as a signed 32-bit integer; `/4096.0 * 4096.0` is
        // the stream's own round trip and `fctiwz` truncates toward zero.
        let raw = platform::read_u32(sources[index]) as i32 as f32;
        let scaled = raw / ladder * ladder * weight;
        platform::write_u32(this + targets[index], scaled as i32 as u32);
    }

    // Block W - collision registration, the mixed ground probe and the
    // per-entry emitter.
    abi_call5!(
        0x8006_D090,
        this + 0x1EC,
        this,
        this + 0x1020,
        this + 0x1010,
        this + 0x1030
    );
    let hit = call_f32x2_u32x2(
        0x8007_5270,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        0,
    );
    crate::game::layouts::DaKokoopaRing::at(this as usize).set_unk_1040((hit == 1) as u8);
    fn_806b7340(this);

    // Block X - the two ring effects. Each is a `+0xA0` virtual of a distinct
    // NW4R handle (`+0x1274` and `+0x1388`) receiving `f1 = +0xE0`,
    // `f2 = +0xDC`, the effect name, two zeros, the record written by
    // `0x800E78E0` and (first call only) the `{+0xDC, +0xE0, +0xE4}` vector.
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call4!(
        0x800E_78E0,
        record.as_mut_ptr() as usize,
        this + 0x3F0,
        crate::platform::rel(0x807F_5E00u32),
        0x8037_7DC8
    );
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).scale().x(),
        crate::game::layouts::DBaseActor::at(this as usize).scale().y(),
        crate::game::layouts::DBaseActor::at(this as usize).scale().z(),
    ]);
    let appear = ptr_at(ptr_at(this + 0x1274) + 0xA0);
    call_f32x2_u32x6(
        appear,
        position[1],
        position[0],
        (this + 0x1274) as u32,
        crate::platform::rel(0x807F_5E38),
        0,
        record.as_mut_ptr() as u32,
        0,
        position.as_mut_ptr() as u32,
    );
    let tail = ptr_at(ptr_at(this + 0x1388) + 0xA0);
    call_f32x2_u32x6(
        tail,
        position[1],
        position[0],
        (this + 0x1388) as u32,
        crate::platform::rel(0x807F_5E4C),
        0,
        record.as_mut_ptr() as u32,
        0,
        0,
    );

    // Block Y - `fn_806B7690` runs when any probe is non-zero: `bc 4,2` after
    // the first two calls branches on `!= 0`, and `bc 12,2` after the third
    // skips the call on `== 0`. The intuitive `q1 == 0 && q2 == 0 && q3 != 0`
    // reading would invert the last test, so the branches are transcribed.
    let first = abi_call2!(0x8006_FA40, this + 0x1EC, 0);
    if first != 0
        || abi_call2!(0x8006_EF40, this + 0x1EC, 0) != 0
        || abi_call1!(0x8006_DB30, this + 0x1EC) != 0
    {
        fn_806b7690(this);
    }

    // Block Z.
    crate::game::layouts::DaKokoopaRing::at(this as usize).set_unk_1044(0);
}

/// Samples the `wendy` ring trail once per frame.
///
/// Probes the stage surface under the boss, integrates the scaled velocity,
/// smooths the two spacing values, advances the five 120-entry cursors, exports
/// the five ring nodes and then runs the bounce, wall, contact and flush gates.
///
/// # Original
/// - Ghidra: `FUN_806b8380` at `0x806B8380` (1,500 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b8380_FUN_806b8380.c`
///
/// # Arguments
/// * `this` - `wendy` boss actor; position `+0xAC..+0xB4`, ring history
///   `+0x540`/`+0xAE0`, cursors `+0xCC0..+0xCD0`, nodes at `+0xCF0 + 164*i`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the position history, the five node records, the `+0x348` reversal
/// flag, the `+0x1008`/`+0x100C` spacings and the `+0x1040` contact byte; spawns
/// `Wm_we_ringhit` twice and plays sound `1358` through `0x80198FC0`.
///
/// # Safety
/// `this` must be a live boss actor whose `+0x3F0` model object and `+0x1604`
/// effect object are constructed; `0x80429E00` must be a live ceiling object.
///
/// # Confidence
/// medium - all arithmetic, table values and both action names are literal;
/// `0x8006CD40`, `0x8006CED0` and `0x800E78E0` are unclaimed and are called with
/// the shapes shown. The C stores `+0x100C`, not `+0x1008`, in the scalar
/// history.
pub unsafe fn fn_806b8380(this: usize) {
    let mut height = crate::platform::GuestLocal::new( platform::read_f32(crate::platform::rel(0x807C_AB48))); // observed: `float local_a0[0]`
    let probe = call_f32x2_u32x2(
        0x8007_5270,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        (height.as_mut_ptr() as *mut f32) as u32,
    );

    let saved = [
        crate::game::layouts::DBaseActor::at(this as usize).speed().x().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).speed().y().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).speed().z().to_bits(),
    ];
    let scale = if probe == 1 {
        platform::read_f32(crate::platform::rel(0x807C_ABD0))
    } else {
        platform::read_f32(crate::platform::rel(0x807C_AB54))
    };
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::DBaseActor::at(this as usize).speed().x() * scale);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(crate::game::layouts::DBaseActor::at(this as usize).speed().y() * scale);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(crate::game::layouts::DBaseActor::at(this as usize).speed().z() * scale);
    abi_call1!(0x8006_CD40, this);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(saved[0]));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(saved[1]));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(saved[2]));

    let mut target = crate::platform::GuestLocal::new( (platform::read_f32(crate::platform::rel(0x807C_AB54)) - crate::game::layouts::DaKokoopaRing::at(this as usize).unk_100c())
        * platform::read_f32(crate::platform::rel(0x807C_ABC4)));
    if probe == 1 {
        *target *= platform::read_f32(crate::platform::rel(0x807C_ABD0));
    }
    let spacing = call_f32_u32x2_f32(
        crate::platform::rel(0x8065_C210),
        platform::read_f32(crate::platform::rel(0x807C_ABBC)),
        (this + 0x1008) as u32,
        (target.as_mut_ptr() as *mut f32) as u32,
    );
    crate::game::layouts::DaKokoopaRing::at(this as usize).set_unk_1008(spacing);

    let mut blended = crate::platform::GuestLocal::new( crate::game::layouts::DaKokoopaRing::at(this as usize).unk_100c() + spacing);
    let normalised = call_f32_u32x2_f32(
        crate::platform::rel(0x8065_C210),
        platform::read_f32(crate::platform::rel(0x807C_ABC0)),
        (this + 0x100C) as u32,
        (blended.as_mut_ptr() as *mut f32) as u32,
    );
    for k in 0..5usize {
        let next = platform::read_u32(this + 0xCC0 + k * 4).wrapping_add(1);
        platform::write_u32(this + 0xCC0 + k * 4, next % 120);
    }
    crate::game::layouts::DaKokoopaRing::at(this as usize).set_unk_100c(normalised);

    let cursor0 = crate::game::layouts::DaKokoopaRing::at(this as usize).unk_cc0() as usize;
    let sample = this + 0x540 + cursor0 * 12;
    platform::write_u32(sample, crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits());
    platform::write_u32(sample + 4, crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits());
    platform::write_u32(sample + 8, crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits());
    platform::write_u32(this + 0xAE0 + cursor0 * 4, crate::game::layouts::DaKokoopaRing::at(this as usize).unk_100c().to_bits());

    let mut node = this;
    let mut cursor = this;
    let count = crate::game::layouts::DaKokoopaRing::at(this as usize).unk_53c() as usize;
    for i in 0..count {
        let index = platform::read_u32(cursor + 0xCC0) as usize;
        cursor += 4;
        let history = this + 0x540 + index * 12;
        let dx = platform::read_f32(history) - crate::game::layouts::DBaseActor::at(this as usize).pos().x();
        let dy = platform::read_f32(history + 4) - crate::game::layouts::DBaseActor::at(this as usize).pos().y();
        // observed: the z difference is computed into a stack slot but never
        // stored in the node record.
        let dz = platform::read_f32(history + 8) - crate::game::layouts::DBaseActor::at(this as usize).pos().z();
        platform::write_f32(node + 0xCF0, dx);
        platform::write_f32(node + 0xCF4, dy);
        let scaled = platform::read_f32(this + 0xAE0 + index * 4)
            * platform::read_f32(crate::platform::rel(0x807C_ABCC))
            * platform::read_f32(crate::platform::rel(0x807C_AB84) + i * 4);
        platform::write_f32(node + 0xCF8, scaled);
        platform::write_f32(node + 0xCFC, scaled);
        node += 0xA4;
        let _ = dz;
    }

    let ceiling_object = platform::read_u32(0x8042_9E00) as usize;
    let ceiling = platform::read_f32(ceiling_object + 0x3C);
    let vertical = crate::game::layouts::DBaseActor::at(this as usize).speed().y();
    let bounced = (vertical > platform::read_f32(crate::platform::rel(0x807C_AB48))
        && abi_call2!(0x8006_EF40, this + 0x1EC, 0) != 0)
        || (vertical > platform::read_f32(crate::platform::rel(0x807C_AB48))
            && (ceiling - platform::read_f32(crate::platform::rel(0x807C_AB4C))) <= crate::game::layouts::DBaseActor::at(this as usize).pos().y())
        || (vertical < platform::read_f32(crate::platform::rel(0x807C_AB48))
            && abi_call1!(0x8006_DB30, this + 0x1EC) != 0);
    if bounced {
        let negated = -crate::game::layouts::DBaseActor::at(this as usize).speed().y();
        let next = crate::game::layouts::DaKokoopaRing::at(this as usize).unk_1008() + platform::read_f32(crate::platform::rel(0x807C_ABB8));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(negated);
        crate::game::layouts::DaKokoopaRing::at(this as usize).set_unk_1008(next);
        let mut offset = crate::game::layouts::DaKokoopaRing::at(this as usize).unk_cf8();
        if platform::read_f32(crate::platform::rel(0x807C_AB48)) <= negated {
            offset = -offset;
        }
        let mut position = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
            (offset + crate::game::layouts::DBaseActor::at(this as usize).pos().y()).to_bits(),
            platform::read_u32(crate::platform::rel(0x807C_AB5C)),
        ]);
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x807F_5E5Cu32),
            0,
            position.as_mut_ptr(),
            0,
            0
        );
        let mut matrix = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(0x8006_CED0, matrix.as_mut_ptr(), this);
        let mut snapshot = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(0x8006_A4B0, snapshot.as_mut_ptr(), matrix.as_mut_ptr());
        abi_call5!(
            0x8019_8FC0,
            platform::read_u32(0x8042_9D60),
            0x54E,
            snapshot.as_mut_ptr(),
            crate::game::layouts::DaKokoopaRing::at(this as usize).unk_1040() as u32,
            0
        );
    }

    let wall = abi_call2!(0x8006_FA40, this + 0x1EC, 0);
    if wall != 0 {
        let old = crate::game::layouts::DBaseActor::at(this as usize).speed().x();
        let next = crate::game::layouts::DaKokoopaRing::at(this as usize).unk_1008() + platform::read_f32(crate::platform::rel(0x807C_ABB8));
        crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).facing() ^ 1);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-old);
        crate::game::layouts::DaKokoopaRing::at(this as usize).set_unk_1008(next);
        let mut offset = crate::game::layouts::DaKokoopaRing::at(this as usize).unk_cf8();
        if platform::read_f32(crate::platform::rel(0x807C_AB48)) <= -old {
            offset = -offset;
        }
        let mut position = crate::platform::GuestLocal::new( [
            (offset + crate::game::layouts::DBaseActor::at(this as usize).pos().x()).to_bits(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits(),
            platform::read_u32(crate::platform::rel(0x807C_AB5C)),
        ]);
        // observed: the C reuses `Wm_we_ringhit` here; the ringkira string is
        // only used by the virtual call below.
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x807F_5E5Cu32),
            0,
            position.as_mut_ptr(),
            0,
            0
        );
        let mut matrix = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(0x8006_CED0, matrix.as_mut_ptr(), this);
        let mut snapshot = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(0x8006_A4B0, snapshot.as_mut_ptr(), matrix.as_mut_ptr());
        abi_call5!(
            0x8019_8FC0,
            platform::read_u32(0x8042_9D60),
            0x54E,
            snapshot.as_mut_ptr(),
            crate::game::layouts::DaKokoopaRing::at(this as usize).unk_1040() as u32,
            0
        );
    }

    if crate::game::layouts::DaKokoopaRing::at(this as usize).unk_1040() == 0 && probe == 1 {
        crate::game::layouts::DaKokoopaRing::at(this as usize).set_unk_1040(1);
        fn_806b7b70(this, *height);
    } else if crate::game::layouts::DaKokoopaRing::at(this as usize).unk_1040() != 0 && probe == 0 {
        crate::game::layouts::DaKokoopaRing::at(this as usize).set_unk_1040(0);
        let surface = call_f32x2_u32x2(
            0x8007_5270,
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            ceiling - platform::read_f32(ceiling_object + 0x44),
            crate::game::layouts::DActor::at(this as usize).layer() as u32,
            (height.as_mut_ptr() as *mut f32) as u32,
        );
        if surface == 1 {
            fn_806b7b70(this, *height);
        }
    }

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call4!(
        0x800E_78E0,
        matrix.as_mut_ptr(),
        this + 0x3F0,
        crate::platform::rel(0x807F_5E00u32),
        0x8037_7DC8
    );
    let vtable = crate::game::layouts::DaKokoopaRing::at(this as usize).unk_1604() as usize;
    abi_call6!(
        platform::read_u32(vtable + 0xA0) as usize,
        this + 0x1604,
        crate::platform::rel(0x807F_5E6Cu32),
        0,
        matrix.as_mut_ptr(),
        0,
        0
    );

    if crate::game::layouts::DBaseActor::at(this as usize).pos().x() < platform::read_f32(crate::platform::rel(0x807C_AB78))
        || (fn_806b7860(this) == 0 && (crate::game::layouts::DaKokoopaRing::at(this as usize).unk_1044() as i32) > 999)
    {
        fn_806b7690(this);
    }
}
