//! `daEnDpakkunBase_c`: 20 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


/// Deleting-destructor slot of the member at `+0x6D8`.
///
/// The shipped body does no member teardown at all: it releases the storage
/// through `0x802B9280` when the delete flag is positive and returns `this`.
/// This is vtable slot `+0x08` of `0x80304228`.
///
/// # Original
/// - Ghidra: `FUN_800282a0` at `0x800282A0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800282a0_FUN_800282a0.c`
///
/// # Arguments
/// - `this`: the member sub-object (may be null).
/// - `flag`: delete flag; `1` releases the storage, `0` only returns.
///
/// # Returns
/// `this`, as the C++ deleting-destructor ABI requires.
///
/// # Side effects
/// At most one `0x802B9280` release.
///
/// # Safety
/// `this` must be null or a live allocation from the same allocator.
///
/// # Confidence
/// high - the two compare/branch pairs and the release call are literal.
pub unsafe fn da_en_dpakkun_base_c_node_callback_destruct(this: usize, flag: i32) -> usize {
    if this != 0 && flag > 0 {
        platform::call1(FN_802B9280, p32(this));
    }
    this
}

/// Destructor body of the fire-pipe actor: tears down all seven members in
/// reverse construction order and optionally releases the storage.
///
/// `+0x600` (animation player), `+0x584` (model record), `+0x544` (animation
/// record), `+0x524` (layout buffer) are destroyed with flag `-1`, then the
/// shared base at `+0` through `0x80095130(this, 0)`. A positive `flag` finally
/// releases the object through `0x80162920`.
///
/// # Original
/// - Ghidra: `FUN_800282e0` at `0x800282E0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800282e0_FUN_800282e0.c`
///
/// # Arguments
/// - `this`: the actor (may be null).
/// - `flag`: delete flag; `> 0` releases the object after teardown.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Four member destructors, one base destructor and, on a positive flag, one
/// `0x80162920` release.
///
/// # Safety
/// `this` must be null or a live actor; every member must have been built by
/// [`da_en_dfpakkun_construct`].
///
/// # Confidence
/// high - the guard, the four `-1` flags and the call order are literal.
pub unsafe fn da_en_dpakkun_base_destruct(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(FN_8008C260, p32(this + 0x600), 0xFFFF_FFFF);
        // observed: the original tests the computed member address, so the
        // inner call is skipped only for the degenerate `this == -0x584`.
        if this + 0x584 != 0 {
            platform::call2(FN_80168D80, p32(this + 0x584), 0);
        }
        platform::call2(FN_80169D20, p32(this + 0x544), 0xFFFF_FFFF);
        platform::call2(FN_80069060, p32(this + 0x524), 0xFFFF_FFFF);
        platform::call2(FN_80095130, p32(this), 0);
        if flag > 0 {
            platform::call1(FN_80162920, p32(this));
        }
    }
    this
}

/// Clears the `+0x524` buffer, runs the class release slot, then detaches it.
///
/// `0x800690C0(+0x524, -1, 0x80377C48, 0, 0x20)` initialises the buffer,
/// virtual slot `+0x2D4` of the `+0x60` object is called with `this`, and
/// `0x8016A8E0(+0x524)` (reached through the `0x800690E0` one-instruction
/// branch) releases it. The body is the `+0x524` twin of [`da_bullet_allocate`],
/// which does the same for `+0x3D0` through slot `+0x140`.
///
/// # Original
/// - Ghidra: `FUN_8002cd10` at `0x8002CD10` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002cd10_FUN_8002cd10.c`
///
/// # Arguments
/// - `this`: burst scene with the buffer at `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the buffer, invokes one virtual method and detaches the buffer.
///
/// # Safety
/// `+0x60` must be a live object with a `+0x2D4` slot and `+0x524` a buffer
/// accepted by both callees.
///
/// # Confidence
/// medium - all calls, operands and the slot index are literal; the buffer's
/// role and the `DAT_80377C48` argument are unnamed.
pub unsafe fn da_en_dpakkun_base_allocate(this: usize) {
    platform::call5(
        FN_800690C0,
        p32(this + 0x524),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48 as usize),
        0,
        0x20,
    );
    let release = vtable_method(this, 0x60, 0x2D4);
    platform::call1(release, p32(this));
    platform::call1(THUNK_8016A8E0, p32(this + 0x524));
}

/// Loads `g3d/pakkun.brres` into `+0x540` and builds both model records.
///
/// Sequence, in original order:
/// 1. `0x800DF180(*(r13 - 0x5648) + 4, "pakkun", "g3d/pakkun.brres")` loads
///    the archive; the handle is stored to `+0x540`.
/// 2. `0x80239E30(+0x540, "pakkun")` resolves the model.
/// 3. `0x80169D90(+0x544, &model, +0x524, 0x820, 1, 0)` binds the model into
///    the primary record, then `0x80064BD0(+0x544)` applies it.
/// 4. `0x8023A0B0(+0x540, "dokan_attack")` resolves the clip.
/// 5. `0x801650D0(+0x584, &model, &animation, +0x524, 0)` binds model and clip
///    into the secondary record.
///
/// # Original
/// - Ghidra: `FUN_8002cd70` at `0x8002CD70` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002cd70_FUN_8002cd70.c`
///
/// # Arguments
/// - `this`: burst scene; archive `+0x540`, records `+0x544`/`+0x584`,
///   buffer `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads one BRRES archive, writes `+0x540` and fills both model records.
///
/// # Safety
/// `+0x524` must be the cleared buffer, the archive root at
/// `SDA_BASE - 0x5648` must be loaded, and both records must accept the
/// six-/five-operand bindings.
///
/// # Confidence
/// medium - every load, offset, immediate and call is literal; the inline
/// `.sdata` name `0x80427860` is passed by address (not a name-table pointer),
/// and the `0x820` flag word is identified only from its call shape.
pub unsafe fn da_en_dpakkun_base_create_mdl(this: usize) {
    let archive = platform::call3(
        FN_800DF180,
        platform::read_u32(G_SDA_5648_D).wrapping_add(4),
        p32(NAME_PAKKUN_D),
        p32(S_G3D_PAKKUN_BRRES_D),
    );
    crate::game::layouts::DaEnDpakkunBase::at(this as usize).set_unk_540(archive);

    let mut model = crate::platform::GuestLocal::new(platform::call2(FN_80239E30, p32(this + 0x540), p32(NAME_PAKKUN_D)));
    platform::call6(
        FN_80169D90,
        p32(this + 0x544),
        p32(model.as_mut_ptr() as usize),
        p32(this + 0x524),
        0x820,
        1,
        0,
    );
    platform::call1(FN_80064BD0, p32(this + 0x544));

    let mut animation = crate::platform::GuestLocal::new(platform::call2(FN_8023A0B0, p32(this + 0x540), p32(S_DOKAN_ATTACK_D)));
    platform::call5(
        FN_801650D0,
        p32(this + 0x584),
        p32(model.as_mut_ptr() as usize),
        p32(animation.as_mut_ptr() as usize),
        p32(this + 0x524),
        0,
    );
}

/// Per-phase wrapper: resets the `+0x600` player on phase `2`, then updates.
///
/// The `+0x600` animation player is reset through `0x8008C2C0` **only** for
/// `phase == 2`; `0x80095480(this, phase)` runs unconditionally afterwards.
///
/// # Original
/// - Ghidra: `FUN_8002cf80` at `0x8002CF80` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002cf80_FUN_8002cf80.c`
///
/// # Arguments
/// - `this`: burst scene with the player at `+0x600`.
/// - `phase`: phase selector; only `2` takes the reset arm.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May reset the animation player and runs the shared scene update.
///
/// # Safety
/// `+0x600` must be a live animation player.
///
/// # Confidence
/// high - the comparison, the guard and both calls are literal.
pub unsafe fn da_en_dpakkun_base_post_execute(this: usize, phase: u32) {
    if phase == 2 {
        platform::call1(FN_8008C2C0_D, p32(this + 0x600));
    }
    platform::call2(FN_80095480_D, p32(this), phase);
}

/// Returns `1` when the scene is live but its `0x8035324C` query answers zero.
///
/// `0x800954A0(this)` gates the body: zero returns `0` without touching the
/// manager. Otherwise virtual slot `+0x28` of the `+0x394` member yields the
/// query object, whose slot `+0x14` is called with the static record
/// `0x8035324C`. The trailing `clz((-v | v) >> 31) >> 5` in the C is exactly
/// `v == 0`, so the result is `1` only when the query answered zero.
///
/// # Original
/// - Ghidra: `FUN_8002cfd0` at `0x8002CFD0` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002cfd0_FUN_8002cfd0.c`
///
/// # Arguments
/// - `this`: burst scene with the manager at `+0x394`.
///
/// # Returns
/// `1` when the query answered zero, `0` otherwise (and `0` when the gate
/// failed).
///
/// # Side effects
/// Two virtual calls.
///
/// # Safety
/// `+0x394` must be a live manager with slots `+0x28`/`+0x14`, and the object
/// returned by `+0x28` must carry a vtable with slot `+0x14`.
///
/// # Confidence
/// medium - the guards, slots and record address are literal; the meaning of
/// the returned flag is inferred from the `clz` normalisation, and Ghidra's
/// `FUN_800954a0()` prints no operand although `r3` still holds `this`.
pub unsafe fn da_en_dpakkun_base_pre_draw(this: usize) -> u32 {
    if platform::call1(FN_800954A0_D, p32(this)) == 0 {
        return 0;
    }
    let query = platform::call1(vtable_method(this, 0x394, 0x28), p32(this + 0x394)) as usize;
    let answer = platform::call2(vtable_method(query, 0, 0x14), p32(query), DAT_8035324C);
    (answer == 0) as u32
}

/// Builds the full sprite transform, lifted by `16.0` or `8.0` on the manager
/// flag.
///
/// Sequence (observed):
/// 1. copy the position `+0xAC..+0xB4` and the signed angles `+0x100..+0x104`
///    to the stack; `0x80064AF0(position, angles, 1)` normalises the triple;
/// 2. `0x801C0BD0(x, y, z, +0x7C)` writes the translation;
/// 3. virtual `+0x28` of the `+0x394` manager yields the query object, whose
///    `+0x14` slot is called with `0x8035334C`; a non-zero answer selects the
///    `8.0` lift, zero the `16.0` lift;
/// 4. the third angle `+0x104` is written through `0x8016EEF0`;
/// 5. a matrix translated by `(0, +lift, 0)` is concatenated onto `+0x7C`;
/// 6. the signed halfword `+0x6D4` is written through `0x8016EEF0`;
/// 7. a matrix translated by `(0, -lift, 0)` is concatenated;
/// 8. the first angle `+0x100` goes through `0x8016ECB0`, the second `+0x102`
///    through `0x8016EDD0`;
/// 9. the sprite at `+0x544` is bound to `+0x7C` and `+0xDC` and reset, and
///    `0x8002D260(this)` finishes the slot binds.
///
/// # Original
/// - Ghidra: `FUN_8002d0c0` at `0x8002D0C0` (404 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002d0c0_FUN_8002d0c0.c`
///
/// # Arguments
/// - `this`: burst scene with position `+0xAC`, angles `+0x100`, sprite record
///   `+0x7C`, emitter `+0x544`, manager `+0x394` and the `+0x6D4` halfword.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Normalises the angle triple on the stack, emits two translation matrices,
/// writes four angles and rebinds the sprite record.
///
/// # Safety
/// `+0x7C` must be a live sprite record, `+0x544` a live emitter and `+0x394`
/// a manager whose `+0x28`/`+0x14` chain is valid.
///
/// # Confidence
/// medium - every load, store, matrix and call is literal, including the
/// `16.0`/`8.0` selection; the NW4R helper roles and the meaning of the
/// manager flag are inferred from their call shapes.
pub unsafe fn da_en_dpakkun_base_calc_mdl(this: usize) {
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
    platform::call3(FN_80064AF0, p32(position_ptr), p32(angles_ptr), 1);

    call_3f_1u(
        FN_801C0BD0,
        position[0],
        position[1],
        position[2],
        p32(this + 0x7C),
    );

    let query = platform::call1(vtable_method(this, 0x394, 0x28), p32(this + 0x394)) as usize;
    let answer = platform::call2(vtable_method(query, 0, 0x14), p32(query), W204_RECORD_5334C);
    let zero = read_f32(F32_SDA2_ZERO_7C70_D);
    let lift = if answer != 0 {
        read_f32(F32_SDA2_8_7C68_D)
    } else {
        read_f32(F32_SDA2_16_7C6C_D)
    };

    let mut third = crate::platform::GuestLocal::new([angles[2]]);
    platform::call2(
        FN_8016EEF0,
        p32(this + 0x7C),
        p32(third.as_mut_ptr() as usize),
    );

    let mut up = crate::platform::GuestLocal::new([0u32; 12]);
    call_3f_1u(
        FN_801C0BD0,
        zero,
        lift,
        zero,
        p32(up.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540,
        p32(this + 0x7C),
        p32(up.as_mut_ptr() as usize),
        p32(this + 0x7C),
    );

    let mut extra = crate::platform::GuestLocal::new([crate::game::layouts::DaEnDpakkunBase::at(this as usize).unk_6d4()]);
    platform::call2(
        FN_8016EEF0,
        p32(this + 0x7C),
        p32(extra.as_mut_ptr() as usize),
    );

    let mut down = crate::platform::GuestLocal::new([0u32; 12]);
    call_3f_1u(
        FN_801C0BD0,
        zero,
        -lift,
        zero,
        p32(down.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540,
        p32(this + 0x7C),
        p32(down.as_mut_ptr() as usize),
        p32(this + 0x7C),
    );

    let mut first = crate::platform::GuestLocal::new([angles[0]]);
    platform::call2(
        FN_8016ECB0,
        p32(this + 0x7C),
        p32(first.as_mut_ptr() as usize),
    );
    let mut second = crate::platform::GuestLocal::new([angles[1]]);
    platform::call2(
        FN_8016EDD0,
        p32(this + 0x7C),
        p32(second.as_mut_ptr() as usize),
    );

    platform::call2(FN_8016A170, p32(this + 0x544), p32(this + 0x7C));
    platform::call2(FN_8016A150, p32(this + 0x544), p32(this + 0xDC));
    platform::call2(FN_8016A1A0, p32(this + 0x544), 0);
    platform::call1(FN_8002D260_D, p32(this));
}

/// Contact/damage body of the burst scene.
///
/// `+0x6AC` is the one-shot latch: a non-zero value returns `1` immediately.
/// Bit 15 of the `+0x04` flags word selects the sound arm `0x80097E50` (also
/// returning `1`). Otherwise, with the contact's player object at
/// `*(contact + 4)`:
/// * the stack vector `{+0xAC + +0xD0, +0xB0 + +0xD4, +0xB4}` is built (and
///   never read back - see the note below);
/// * virtual `+0x6C` of the player's `+0x60` class returns the class-name
///   pointer; when its first byte is below `4`, the impact script `0x800E20A0`
///   runs with `0.0`, `6.0`, the effect-manager word, `this`, the `+0x510`
///   effect handle and the class byte;
/// * `0x80197F00` posts sound `0x17B` at `+0xAC`;
/// * the side flag is `1` exactly when the player's `+0xE8` is above `0.0`
///   (the C's `clz` inversion), and `0x80066630` binds the `+0xD0` offset
///   vector with `(side, 1, 0)`;
/// * `0x8002DB10(this, player)` starts the burst.
///
/// # Original
/// - Ghidra: `FUN_8002d480` at `0x8002D480` (348 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002d480_FUN_8002d480.c`
///
/// # Arguments
/// - `this`: burst scene; latch `+0x6AC`, flags `+0x04`, position `+0xAC`,
///   offsets `+0xD0`, effect handle `+0x510`.
/// - `_unused`: the export's second word; only forwarded to `0x80097E50` as
///   `r4`, never read here.
/// - `contact`: collision record whose `+0x04` word is the player object.
///
/// # Returns
/// `1` in every path.
///
/// # Side effects
/// May post one sound, run the impact script, bind a collision record and
/// start the burst through `0x8002DB10`.
///
/// # Safety
/// `contact` and the player object must be live; the manager words at
/// `0x8042A050` / `0x80429D5C` / `0x80429D40` must be initialised.
///
/// # Confidence
/// medium - every guard, offset, immediate and call is literal; the three-float
/// vector built at `0x8002D4D0..0x8002D500` is written to the stack and never
/// read again (dead stores kept as `_position`), and the roles of the manager
/// words are inferred from their callees.
pub unsafe fn da_en_dpakkun_base_hit_callback_fire(this: usize, _unused: u32, contact: usize) -> u32 {
    if crate::game::layouts::DaEnDpakkunBase::at(this as usize).unk_6ac() != 0 {
        return 1;
    }
    if (crate::game::layouts::FBase::at(this as usize).params() >> 15) & 1 != 0 {
        // observed: `r3..r5` still hold `this`, the unused word and `contact`.
        platform::call3(FN_80097E50_D, p32(this), _unused, p32(contact));
        return 1;
    }

    let player = platform::read_u32(contact + 0x4) as usize;

    // observed: the three floats are added and stored to the stack before the
    // virtual call, but no later instruction reads them.
    let _position = [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ];

    let class_ptr = platform::call1(vtable_method(player, 0x60, 0x6C), p32(player)) as usize;
    let class = platform::read_u8(class_ptr);
    if class < 4 {
        let handle = platform::call1(FN_8009F6D0_D, p32(this + 0x510));
        w205d_call_2f_4u(
            FN_800E20A0_D,
            read_f32(F32_SDA2_ZERO_63F8_D) as f64,
            read_f32(F32_SDA2_6_63F4_D) as f64,
            platform::read_u32(G_SDA_5630_D),
            p32(this),
            handle,
            // observed 0x8002D510 `extsb r29,r29` + 0x8002D53C `mr r6,r29`.
            class as i8 as i32 as u32,
        );
    }

    let mut sound = crate::platform::GuestLocal::new([0u32; 2]);
    platform::call2(
        FN_8006A4B0,
        p32(sound.as_mut_ptr() as usize),
        p32(this + 0xAC),
    );
    platform::call4(
        FN_80197F00_D,
        platform::read_u32(G_SDA_5924_D),
        0x17B,
        p32(sound.as_mut_ptr() as usize),
        0,
    );

    // observed 0x8002D56C..0x8002D58C: `cror 2,1,2` folds `v >= 0`, and the
    // `cntlzw>>5` of the extracted bit is 1 only when that is false.
    let side = (!(read_f32(player + 0xE8) >= read_f32(F32_SDA2_ZERO_7C70_D))) as u32;
    let mut offset = crate::platform::GuestLocal::new([0.0f32; 3]);
    platform::call2(
        FN_8006CED0,
        p32(offset.as_mut_ptr() as usize),
        p32(this),
    );
    platform::call5(
        FN_80066630_D,
        platform::read_u32(G_SDA_5940_D),
        p32(offset.as_mut_ptr() as usize),
        side,
        1,
        0,
    );

    platform::in_frame(0x8002_DB10u32, || da_en_dpakkun_base_kill(this, player));
    1
}

/// Returns `1` when any of the four player slots passes both probes.
///
/// For `slot = 0..=3` the body asks `0x8005F900(slot)` and, only when that
/// answered non-zero, `0x8004DD00(that answer)`; either probe answering zero
/// advances the slot. The loop stops with `0` once `slot > 3`, so the result is
/// `1` exactly when one slot passes both probes.
///
/// # Original
/// - Ghidra: `FUN_8002dab0` at `0x8002DAB0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002dab0_FUN_8002dab0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` on the first slot that passes both probes, `0` when all four fail.
///
/// # Side effects
/// Up to eight player-table queries; no writes.
///
/// # Safety
/// The player table behind both probes must be initialised.
///
/// # Confidence
/// high - the loop bound, both `cmpi`/`beq` pairs and the two forwarded
/// registers are literal; Ghidra prints `FUN_8004dd00()` with no operand
/// although `r3` holds the first probe's answer.
pub unsafe fn da_en_dpakkun_base_is_player_demo() -> u32 {
    let mut slot = 0u32;
    loop {
        let first = platform::call1(FN_8005F900, slot);
        if first != 0 {
            let second = platform::call1(FN_8004DD00_D, first);
            if second != 0 {
                return 1;
            }
        }
        slot += 1;
        if slot > 3 {
            return 0;
        }
    }
}

/// Starts the burst death of one player contact.
///
/// The latch `+0x6AC` is set first; virtual `+0x6C` of the player's `+0x60`
/// class then returns the class-name pointer, and when its first byte is below
/// `4` the per-slot counter at `*(r13 - 0x56D0)` is incremented through
/// `0x800CEA20`. The body then posts sound `0x1AA` at `+0xAC`, builds the
/// `+0xD0` offset vector with `0x8006CED0`, spawns `"Wm_en_burst_m"` through
/// `0x8016C890`, and finishes with `0x8002DE80(this, player)`.
///
/// # Original
/// - Ghidra: `FUN_8002db10` at `0x8002DB10` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002db10_FUN_8002db10.c`
///
/// # Arguments
/// - `this`: burst scene; latch `+0x6AC`, position `+0xAC`, offsets `+0xD0`.
/// - `player`: contact player object whose `+0x60` class carries slot `+0x6C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the latch, may increment one player counter, posts a sound, spawns the
/// effect and stamps the scene through `0x8002DE80`.
///
/// # Safety
/// `player` must be a live object with a `+0x6C` class slot; the counter block
/// at `0x80429FB0`, the sound object at `0x80429D5C` and the effect system must
/// be initialised.
///
/// # Confidence
/// medium - every store, guard, id and call is literal; Ghidra prints
/// `FUN_800cea20(global)` with one operand although `r4` still holds the class
/// byte, which the callee reads as its slot index.
pub unsafe fn da_en_dpakkun_base_kill(this: usize, player: usize) {
    crate::game::layouts::DaEnDpakkunBase::at(this as usize).set_unk_6ac(1);

    let class_ptr = platform::call1(vtable_method(player, 0x60, 0x6C), p32(player)) as usize;
    let class = platform::read_u8(class_ptr);
    if class < 4 {
        platform::call2(
            FN_800CEA20_D,
            platform::read_u32(G_SDA_56D0_D),
            class as u32,
        );
    }

    let mut sound = crate::platform::GuestLocal::new([0u32; 2]);
    platform::call2(
        FN_8006A4B0,
        p32(sound.as_mut_ptr() as usize),
        p32(this + 0xAC),
    );
    platform::call4(
        FN_80197F00_D,
        platform::read_u32(G_SDA_5924_D),
        0x1AA,
        p32(sound.as_mut_ptr() as usize),
        0,
    );

    let mut position = crate::platform::GuestLocal::new([0.0f32; 3]);
    platform::call2(
        FN_8006CED0,
        p32(position.as_mut_ptr() as usize),
        p32(this),
    );
    platform::call5(
        FN_8016C890,
        S_WM_EN_BURST_M_D as u32,
        0,
        p32(position.as_mut_ptr() as usize),
        0,
        0,
    );

    platform::call2(FN_8002DE80_D, p32(this), p32(player));
}

/// Tests whether the layout position of `this` overlaps the rectangle record
/// behind `SDA_BASE - 0x5880`.
///
/// The two `f32` produced by `0x8006CED0` are the layout position. The
/// per-player half-extents at [`TABLE_CORNER_OFFSETS_E`] build four corner
/// points `(x +/- dx, y +/- dy)`; the body returns `1` as soon as one corner
/// lies inside the rectangle `[left, right) x (top, bottom]`, where
/// `right = left + (+0x40)` and `top = bottom - (+0x44)`.
///
/// The offset table is BSS and is seeded on first entry: players 0/1 use
/// `(12, 20)`, players 2/3 use `(20, 12)` - the values stored in the SDA2
/// floats `r2 - 0x7C48`/`r2 - 0x7C44`.
///
/// # Original
/// - Ghidra: `FUN_8002dcb0` at `0x8002DCB0` (460 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002dcb0_FUN_8002dcb0.c`
///
/// # Arguments
/// - `this`: scene record; reads `+0x6A8` (player index used as table index)
///   and passes itself to `0x8006CED0`.
///
/// # Returns
/// `1` when any corner is inside the rectangle, `0` otherwise.
///
/// # Side effects
/// On the first call (guarded by `SDA_BASE - 0x5A18`) writes eight floats to
/// [`TABLE_CORNER_OFFSETS_E`] and latches the flag byte; always writes the
/// three-`f32` stack buffer consumed by `0x8006CED0`.
///
/// # Safety
/// `this` must be readable at `+0x6A8`, `SDA_BASE - 0x5880` must hold a
/// readable record, and the table at `0x803533C0` must be writable.
///
/// # Confidence
/// high - the initialisation stores, the `rlwinm` index scaling, the four
/// `fcmpo` corner tests and the `li r3,1`/`li r3,0` result are all literal. The
/// corner coordinates are reconstructed as `!(x < left || right <= x ||
/// bottom < y || y <= top)` so the short-circuit order and the NaN behaviour of
/// the original survive.
pub unsafe fn da_en_dpakkun_base_check_quake_death(this: usize) -> u32 {
    if platform::read_u8(G_SDA_5A18_E) == 0 {
        let x_off = read_f32(F32_SDA2_12_E);
        let y_off = read_f32(F32_SDA2_20_E);
        write_f32(TABLE_CORNER_OFFSETS_E, x_off);
        write_f32(TABLE_CORNER_OFFSETS_E + 0x04, y_off);
        write_f32(TABLE_CORNER_OFFSETS_E + 0x08, x_off);
        write_f32(TABLE_CORNER_OFFSETS_E + 0x0C, y_off);
        write_f32(TABLE_CORNER_OFFSETS_E + 0x10, y_off);
        write_f32(TABLE_CORNER_OFFSETS_E + 0x14, x_off);
        write_f32(TABLE_CORNER_OFFSETS_E + 0x18, y_off);
        write_f32(TABLE_CORNER_OFFSETS_E + 0x1C, x_off);
        platform::write_u8(G_SDA_5A18_E, 1);
    }

    let mut position = crate::platform::GuestLocal::new([0.0f32; 3]);
    let position_ptr = position.as_mut_ptr() as usize;
    platform::call2(FN_8006CED0, p32(position_ptr), p32(this));

    let player = crate::game::layouts::DaEnDpakkunBase::at(this as usize).unk_6a8() as usize;
    let offset_x = read_f32(TABLE_CORNER_OFFSETS_E + player * 8);
    let offset_y = read_f32(TABLE_CORNER_OFFSETS_E + player * 8 + 4);

    let x_plus = position[0] + offset_x;
    let x_minus = position[0] - offset_x;
    let y_plus = position[1] + offset_y;
    let y_minus = position[1] - offset_y;

    let bounds = platform::read_u32(G_SDA_5880_E) as usize;
    let left = read_f32(bounds + 0x38);
    let bottom = read_f32(bounds + 0x3C);
    let right = left + read_f32(bounds + 0x40);
    let top = bottom - read_f32(bounds + 0x44);

    let inside = |x: f32, y: f32| -> bool {
        !(x < left || right <= x || bottom < y || y <= top)
    };

    if inside(x_plus, y_plus)
        || inside(x_plus, y_minus)
        || inside(x_minus, y_plus)
        || inside(x_minus, y_minus)
    {
        1
    } else {
        0
    }
}

/// Stamps the scene's layout-animation parameters from the static block at
/// [`DAT_802EE538_E`]: four `0.0f`, the record pointer `0x8035338C`, two `-1`
/// words, the owner byte and the constant `0xFF`.
///
/// # Original
/// - Ghidra: `FUN_8002de80` at `0x8002DE80` (164 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002de80_FUN_8002de80.c`
///
/// # Arguments
/// - `this`: scene record; `+0x348` is the owner/player byte copied to
///   `+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x6AC` (word `1`), `+0x432` (byte `1`), the four floats
/// `+0x414..+0x420`, the three words `+0x424..+0x42C`, and the two bytes
/// `+0x430`/`+0x431`. The tail of the shipped body also re-stores three loaded
/// words and one byte into its own dead stack slots; those stores are omitted.
///
/// # Safety
/// `this` must be writable from `+0x414` through `+0x432` and readable at
/// `+0x348`. The static block at `0x802EE538` must be readable.
///
/// # Confidence
/// high - the seven `lwz`s from `0x802EE538`, the four `lfs` conversions to
/// floats, the `stw`/`stfs`/`stb` field order and `lbz r0,0x25(r1)` (byte 16..23
/// of the word at `0x802EE554`) map one-to-one.
pub unsafe fn da_en_dpakkun_base_set_death_info_vanish(this: usize) {
    crate::game::layouts::DaEnDpakkunBase::at(this as usize).set_unk_6ac(1);
    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);

    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(read_f32(DAT_802EE538_E));
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(read_f32(DAT_802EE538_E + 0x04));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(read_f32(DAT_802EE538_E + 0x08));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(read_f32(DAT_802EE538_E + 0x0C));

    crate::game::layouts::DEn::at(this as usize).set_death_state(platform::read_u32(DAT_802EE538_E + 0x10));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(platform::read_u32(DAT_802EE538_E + 0x14));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(platform::read_u32(DAT_802EE538_E + 0x18));

    crate::game::layouts::DEn::at(this as usize).set_death_variant(crate::game::layouts::DActor::at(this as usize).facing());
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot((platform::read_u32(DAT_802EE538_E + 0x1C) >> 16) as u8);
}

/// Runs virtual slot `+0x2D8` of the member at `+0x60`, then virtual slot
/// `+0x98` of the same member with `this`, and clears two counters.
///
/// # Original
/// - Ghidra: `FUN_8002e250` at `0x8002E250` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002e250_FUN_8002e250.c`
///
/// # Arguments
/// - `this`: scene record; `+0x60` holds the vtable pointer of the animated
///   member.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls on the `+0x60` member, then `+0x274 = 0` (word) and
/// `+0x102 = 0` (halfword).
///
/// # Safety
/// `this + 0x60` must hold a readable vtable and both slots must point at code
/// with the observed ABI.
///
/// # Confidence
/// high - both call sites keep `this` in `r3` (`lwz r12,0x60(r3)` before the
/// first `bcctr`, `mr r3,r31` before the second), so each method receives
/// `this`; Ghidra prints the first one with an empty parameter list. The two
/// zero stores are `stw r0,0x274(r31)` and `sth r0,0x102(r31)`.
pub unsafe fn da_en_dpakkun_base_initialize_state_die_vanish(this: usize) {
    platform::call1(vtable_method(this, 0x60, 0x2D8), p32(this));
    platform::call1(vtable_method(this, 0x60, 0x98), p32(this));
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_88(0);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
}

/// Per-frame update: runs virtual slot `+0x1C` of the `+0x544` member, the two
/// transform updates `0x8006CDE0`/`0x800955F0`, then advances the two signed
/// halfword animators from the SDA2 `s16` tables.
///
/// `+0x6D4` is always incremented by `TABLE_S16_6D4_E[+0x459]` (`+/-3072`);
/// `+0x102` is decremented by `TABLE_S16_102_E[+0x459]` (`+256` when the owner
/// byte `+0x348` equals `+0x459`, `-256` otherwise). Finally `0x80097170` is
/// called with the SDA2 `1.0f` and the vector at `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_8002e440` at `0x8002E440` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002e440_FUN_8002e440.c`
///
/// # Arguments
/// - `this`: scene record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three virtual/static calls, two halfword updates at `+0x6D4`/`+0x102` and
/// the `0x80097170` position update on `+0xAC`.
///
/// # Safety
/// `this + 0x544` must hold a readable vtable; the SDA2 tables must be readable
/// and `+0xAC..+0xB4` writable.
///
/// # Confidence
/// high - `lha`/`lhax` loads, `add`/`subf` and `sth` stores are literal. Ghidra
/// types the last argument of `0x80097170` as a `double`; the shipped
/// instruction is `lfs r1, -0x7C74(r2)` (a single-precision `1.0f`), so the
/// call is modelled with [`call_f32_2u`]. The second index is computed by
/// `rlwinm r0,r5,1,23,30`, which equals `2 * u` for a `u8`.
pub unsafe fn da_en_dpakkun_base_execute_state_die_ice_break(this: usize) {
    platform::call1(vtable_method(this, 0x544, 0x1C), p32(this + 0x544));
    platform::call1(FN_8006CDE0, p32(this));
    platform::call1(FN_800955F0, p32(this));

    let index = crate::game::layouts::DEn::at(this as usize).unk_459() as usize;

    let step_6d4 = platform::read_u16(TABLE_S16_6D4_E + index * 2) as i16;
    let animator = crate::game::layouts::DaEnDpakkunBase::at(this as usize).unk_6d4() as i16;
    crate::game::layouts::DaEnDpakkunBase::at(this as usize).set_unk_6d4(animator.wrapping_add(step_6d4) as u16);

    let step_102 = platform::read_u16(TABLE_S16_102_E + index * 2) as i16;
    let current = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16;
    if crate::game::layouts::DActor::at(this as usize).facing() as usize == index {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((current.wrapping_sub(step_102) as u16) as i16);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((current.wrapping_add(step_102) as u16) as i16);
    }

    call_f32_2u(
        FN_80097170_E,
        read_f32(F32_SDA2_ONE_7C74_E),
        p32(this),
        p32(this + 0xAC),
    );
}

/// Releases a scene record: `0x8015F800(this, 0)`, then frees it through
/// `0x802B9280` when the caller's flag is strictly positive.
///
/// # Original
/// - Ghidra: `FUN_8002ec10` at `0x8002EC10` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ec10_FUN_8002ec10.c`
///
/// # Arguments
/// - `this`: record to release; may be null.
/// - `flag`: destroy flag; `> 0` also frees the storage.
///
/// # Returns
/// `this`, unchanged, so the caller can chain the release.
///
/// # Side effects
/// Destroys the embedded sub-object and may free `this`.
///
/// # Safety
/// A non-null `this` must be a live record accepted by `0x8015F800`.
///
/// # Confidence
/// high - `cmpi cr0,3,r3,0` / `beq` / `li r4,0` / `bl 0x8015f800` /
/// `cmpi cr0,31,r31,0` / `ble` / `bl 0x802b9280` / `mr r3,r30` reproduce the
/// body. The second `beq cr0` at `0x8002EC34` re-tests the already-non-zero
/// first comparison, so it is never taken and does not add a parameter.
pub unsafe fn s_f_state_virtual_id_da_en_dpakkun_base_destruct(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(FN_8015F800, p32(this), 0);
        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Descends the `+0x30` child chain while virtual slot `+0x0C` of the *next*
/// child returns zero, and returns the last node that was current when the
/// probe succeeded.
///
/// The shipped body unrolls five levels and then recurses on `+0x30`; that is
/// exactly a loop, because every unrolled level performs
/// `child = *(node + 0x30); probe(child); node = child`.
///
/// # Original
/// - Ghidra: `FUN_8002ed50` at `0x8002ED50` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ed50_FUN_8002ed50.c`
///
/// # Arguments
/// - `this`: first node of the chain; never probed itself.
///
/// # Returns
/// The node whose `+0x30` child reported non-zero, or the terminal result of
/// the recursion when five levels produced zero.
///
/// # Side effects
/// One virtual call and one word load per level; no writes.
///
/// # Safety
/// Every visited node must have a readable `+0x30` word and the child must hold
/// a readable vtable with a valid `+0x0C` slot.
///
/// # Confidence
/// high - `lwz r3,0x30(r3)` / `lwz r12,0x0(r3)` / `lwz r12,0xc(r12)` /
/// `bcctr` / `cmpi` / `beq` / `lwz r31,0x30(r31)` repeat five times and end in
/// `lwz r3,0x30(r31)` / `bl 0x8002ed50` / `mr r31,r3`. The child is passed in
/// `r3`, so the probe receives the child itself (Ghidra prints an empty
/// parameter list).
pub unsafe fn s_f_state_virtual_id_da_en_dpakkun_base_super_id(this: usize) -> usize {
    let mut node = this;
    loop {
        let child = platform::read_u32(node + 0x30) as usize;
        if platform::call1(vtable_method(child, 0, 0x0C), p32(child)) != 0 {
            return node;
        }
        node = child;
    }
}

/// Compares the tail of `this`'s name after the first `:` with the tail of
/// `key` after its first `:`.
///
/// # Original
/// - Ghidra: `FUN_8002ee30` at `0x8002EE30` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ee30_FUN_8002ee30.c`
///
/// # Arguments
/// - `this`: object whose virtual slot `+0x20` returns the name string.
/// - `key`: reference name string.
///
/// # Returns
/// `true` when `0x802E1AB4` reports the two tails equal.
///
/// # Side effects
/// One virtual call and two string scans; no writes.
///
/// # Safety
/// `this` must hold a readable vtable with a valid `+0x20` slot, and `key` must
/// be a valid NUL-terminated string.
///
/// # Confidence
/// high - `li r4,58` / `bl 0x802e1c40` / `cmpi` / `addi r31,r3,1` /
/// `lwz r12,0x20(r12)` / `mr r3,r30` / `bl 0x802e1c40` / `addi r3,r3,1` /
/// `bl 0x802e1ab4` / `cmpi` map one-to-one.
///
/// # Note
/// When `0x802E1C40` finds no separator in the name the result is `0`, and the
/// original still forms `0 + 1` as the comparison pointer; the reconstruction
/// keeps that arithmetic rather than guarding it.
pub unsafe fn s_f_state_id_da_en_dpakkun_base_is_same_name(this: usize, key: u32) -> bool {
    let hit = platform::call2(FN_802E1C40, key, 0x3A);
    let key_tail = if hit != 0 { hit.wrapping_add(1) } else { key };

    let name = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(FN_802E1C40, name, 0x3A);

    platform::call2(FN_802E1AB4, tail.wrapping_add(1), key_tail) == 0
}

/// Forwards `(b, b, a)` to the unresolved dispatch stub `0x802DCBFC`, with the
/// embedded interface at `a + 0x18` in `r12`.
///
/// # Original
/// - Ghidra: `FUN_8002eef0` at `0x8002EEF0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002eef0_FUN_8002eef0.c`
///
/// # Arguments
/// - `a`: source operand, object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the dispatch stub performs.
///
/// # Safety
/// The callee dereferences `a + 0x18` as an interface table.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` / `bl 0x802dcbfc` /
/// `ori r0,r0,0` (padding) map one-to-one. This is a byte-identical duplicate of
/// [`s_f_state_id_da_en_dfpakkun_execute_state`], hence also of the `r12` selector convention used there.
pub unsafe fn s_f_state_id_da_en_dpakkun_base_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Forwards `(b, b, a)` to the unresolved dispatch stub `0x802DCBFC`, with the
/// embedded interface at `a + 0x24` in `r12`.
///
/// # Original
/// - Ghidra: `FUN_8002ef20` at `0x8002EF20` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ef20_FUN_8002ef20.c`
///
/// # Arguments
/// - `a`: source operand, object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the dispatch stub performs.
///
/// # Safety
/// The callee dereferences `a + 0x24` as an interface table.
///
/// # Confidence
/// high - identical to [`s_f_state_id_da_en_dpakkun_base_execute_state`] with `addi r12,r5,0x24` instead of
/// `0x18`; byte-identical duplicate of [`s_f_state_id_da_en_dfpakkun_finalize_state`].
pub unsafe fn s_f_state_id_da_en_dpakkun_base_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}

/// Finishes the burst-sprite transform of the `+0x544` part object.
///
/// Sequence (observed), all five slot binds on the same scratch matrix:
/// 1. `0x80168400(+0x544)` resets/opens the animation record;
/// 2. `0x80168180(+0x544, 7, &node)` reads slot 7 and `0x8016F130(&node,
///    +0x5C4)` copies it out;
/// 3. `0x80168180(+0x544, 6, &node)` rebuilds the scratch from slot 6 and
///    `0x8016F130(&node, +0x5D0)` copies the untranslated result out;
/// 4. `0x801C0BD0(0.0, 6.0, 0.0, &offset)` builds the `+6.0` y translation,
///    `0x801C0540(&node, &offset, &node)` concatenates it onto the slot-6
///    matrix, and `0x8016F130(&node, +0x5F4)` copies the lifted result out;
/// 5. `+0x5DC`/`+0x5E0`/`+0x5E4` receive the `+0x5F4` triple verbatim except
///    that `z` loses `48.0` (`fsubs f0,f1,f0` against `r2 - 0x7C60`);
/// 6. `0x80168180(+0x544, 5, &node)` reads slot 5 and `0x8016F130(&node,
///    +0x5E8)` copies it out.
///
/// The five outputs `+0x5C4`, `+0x5D0`, `+0x5DC`, `+0x5E8`, `+0x5F4` are
/// 12-byte neighbours, so they are five three-float records of one pose block.
/// This is the tail of [`da_en_dpakkun_base_calc_mdl`], which reaches it through
/// `FN_8002D260_D` after binding `+0x544` to `+0x7C`/`+0xDC`.
///
/// # Original
/// - Ghidra: `FUN_8002d260` at `0x8002D260` (212 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002d260_FUN_8002d260.c`
/// - observed: the `blr` is at `0x8002D330` and the next entry starts at
///   `0x8002D340`, so the extent is `0xD4` (212) bytes with four words of
///   padding - the `functions.tsv` size is exact.
/// - observed: the two scratch blocks are `0x30` bytes each (`0x38(r1)` and
///   `0x8(r1)`); the export sizes them `52`/`48` because it counts the frame,
///   not the writes.
/// - observed: the translation triple is `(f1, f2, f3) = (0.0, 6.0, 0.0)`:
///   `lfs f1,-0x7c70(r2)` / `lfs f2,-0x7c64(r2)` / `fmr f3,f1`.
///
/// # Arguments
/// - `this`: burst scene; part object at `+0x544`, pose block
///   `+0x5C4..+0x5FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs one animation reset, five node reads, one matrix concatenation and five
/// record copies; writes `+0x5C4..+0x5FC`.
///
/// # Safety
/// `+0x544` must be a live part object whose nodes `5`, `6` and `7` exist, and
/// `this + 0x5C4 .. this + 0x600` must be writable.
///
/// # Confidence
/// high - every load, store, constant, node index and call order is literal.
/// The `0x80168180`/`0x8016F130` roles (read one node's matrix into a scratch
/// block / copy it to a 12-byte record) are the ones the sibling bodies
/// `0x8002F730` and `0x80033650` already use, and `0x801C0BD0`/`0x801C0540`
/// are the same translation/concat pair as in [`da_en_dpakkun_base_calc_mdl`]. The meaning of
/// the `48.0` shortening is not identified.
pub unsafe fn da_en_dpakkun_base_calc_jnt(this: usize) {
    platform::call1(FN_80168400_D, p32(this + 0x544));

    let mut node = crate::platform::GuestLocal::new([0u32; 12]);
    let node_ptr = p32(node.as_mut_ptr() as usize);

    platform::call3(FN_80168180, p32(this + 0x544), 7, node_ptr);
    platform::call2(FN_8016F130_D, node_ptr, p32(this + 0x5C4));

    platform::call3(FN_80168180, p32(this + 0x544), 6, node_ptr);
    platform::call2(FN_8016F130_D, node_ptr, p32(this + 0x5D0));

    let zero = read_f32(F32_SDA2_ZERO_7C70_D);
    let mut offset = crate::platform::GuestLocal::new([0u32; 12]);
    let offset_ptr = p32(offset.as_mut_ptr() as usize);
    call_3f_1u(
        FN_801C0BD0,
        zero,
        read_f32(F32_SDA2_6_7C64_F222),
        zero,
        offset_ptr,
    );
    platform::call3(FN_801C0540, node_ptr, offset_ptr, node_ptr);

    platform::call2(FN_8016F130_D, node_ptr, p32(this + 0x5F4));

    // observed: a verbatim triple copy with the `z` component shortened by
    // `48.0` (`fsubs f0,f1,f0`), not a matrix operation.
    crate::game::layouts::DaEnDpakkunBase::at(this as usize).set_unk_5dc(crate::game::layouts::DaEnDpakkunBase::at(this as usize).unk_5f4());
    crate::game::layouts::DaEnDpakkunBase::at(this as usize).set_unk_5e0(crate::game::layouts::DaEnDpakkunBase::at(this as usize).unk_5f8());
    crate::game::layouts::DaEnDpakkunBase::at(this as usize).set_unk_5e4(crate::game::layouts::DaEnDpakkunBase::at(this as usize).unk_5fc() - read_f32(F32_SDA2_48_7C60_F222));

    platform::call3(FN_80168180, p32(this + 0x544), 5, node_ptr);
    platform::call2(FN_8016F130_D, node_ptr, p32(this + 0x5E8));
}
