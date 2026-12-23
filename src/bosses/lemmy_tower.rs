//! `daEnBossLemmy_c`: 49 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::bosses::boss::{actor_method, object_method};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DEnBoss, DEnTorideKokoopa, DaEnBossLemmy};
use crate::game::bosses::*;


/// Rebinds the `chase` clip after a short `0x80C39410` setup, then chooses the
/// facing and enters the chase state.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c396e0`, address `0x80C396E0`, size 288 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c396e0_FUN_80c396e0.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation `+0x644`, the shared
///   `+0x80C39410` setup, facing byte `+0x348`, x bound `+0xE84` and timer
///   `+0x500`.
///
/// # Side effects
/// Captures the current clip value, binds `chase` (`0x80C663D0`), applies
/// blend `0x80C58604`, runs the still-untranslated setup `0x80C39410`,
/// restores the captured clip value through `0x80168FE0`, notifies the `+0x658`
/// sub-object with `0x8082CC44`, sets the facing from `+0xE84 < +0xAC`, zeroes
/// the three speeds from `0x80C5859C`, and copies the halfword at `0x80C662BC`
/// to `+0x500`.
///
/// # Safety
/// The animation and sub-object must be valid.
///
/// # Confidence
/// medium - all stores and branches are literal; the export prints the
/// `0x801680E0` rate call with no blend constant at this site.
pub unsafe fn da_en_boss_lemmy_initialize_state_chase_st(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_63D0), // observed: "chase"
    )]);
    let previous = call_f32_1(0x8016_8080, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32) as f64;
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8604)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    // 0x80C39410 returns the rate in f1 (an `lfs`), which 0x801680E0 takes.
    let rate = call_f32_1(crate::platform::rel(0x80C3_9410), actor as u32) as f64;
    call_f64_1(0x8016_80E0, rate, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32);
    call_f64_1(0x8016_8FE0, previous, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32);

    let sub = class_call1(actor, 0x658, actor as u32) as usize;
    if sub != 0 {
        class_call2(sub, 0xD4, sub as u32, crate::platform::rel(0x8082_CC44));
    }

    let speed = platform::read_u32(crate::platform::rel(0x80C5_859C));
    let facing = DaEnBossLemmy::at(actor).unk_e84() < DBaseActor::at(actor as usize).pos().x();
    DActor::at(actor as usize).set_facing(facing as u8);
    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(speed));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(speed));
    DEn::at(actor).set_timer_0(platform::read_u16(crate::platform::rel(0x80C6_62BC)));
}

/// State entry that binds the `wait` clip and enters state 1.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c39eb0`, address `0x80C39EB0`, size 200 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c39eb0_FUN_80c39eb0.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation `+0x644`, the `+0x658`
///   sub-object, timer `+0x500`, speed field `+0xF4` and state `+0x360`.
///
/// # Side effects
/// Binds `wait` (`0x80C66368`) with blend `0x80C5860C` and rate `0x80C585A0`,
/// notifies the sub-object with `0x8082CC04`, writes timer `10`, drops
/// `0x80C5859C` into `+0xF4` and advances to state 1.
///
/// # Safety
/// The animation and sub-object must be valid.
///
/// # Confidence
/// high - the clip string, notification and all three stores are literal.
pub unsafe fn da_en_boss_lemmy_initialize_state_stop(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_6368), // observed: "wait"
    )]);
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_860C)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_85A0)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let sub = class_call1(actor, 0x658, actor as u32) as usize;
    if sub != 0 {
        class_call2(sub, 0xD4, sub as u32, crate::platform::rel(0x8082_CC04));
    }

    DEn::at(actor).set_timer_0(10);
    DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_859C))));
    DActor::at(actor as usize).set_action_state(1);
}

/// State entry with a conditional clip rebind that starts the `+0x520`
/// facing-scaled turn.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3ae00`, address `0x80C3AE00`, size 332 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3ae00_FUN_80c3ae00.c`.
///
/// # Arguments
/// * `actor` - actor with the effect table `+0x760`, model `+0x604`,
///   animation `+0x644`, facing byte `+0x348`, `+0x658` sub-object and the
///   `+0x520` direction-scale slot.
///
/// # Side effects
/// When the effect table and its first word are non-zero, captures the clip
/// value, rebinds the current clip with blend `0x80C5860C`, restores the value
/// and applies rate `0x80C585A0`. Always zeroes the three speeds from
/// `0x80C5859C`, derives the facing from `0x80096240`, writes `+0x794 = 1`,
/// stores `direction * slot(+0x520)` at `+0x102`, and notifies the `+0x658`
/// sub-object with `0x8082CE04`.
///
/// # Safety
/// The effect table, animation and sub-object must be valid.
///
/// # Confidence
/// medium - the conditional bind, the facing table and the multiplies are
/// literal; the export prints the clip lookup with no name argument.
pub unsafe fn da_en_boss_lemmy_initialize_state_demo_wait(actor: usize) {
    let table = DaEnBossLemmy::at(actor).clip_table() as usize;
    if table != 0 && platform::read_u32(table) != 0 {
        let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, platform::read_u32(table))]);
        let previous = call_f32_1(0x8016_8080, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32) as f64;
        platform::call4(
            0x8016_51F0,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            clip_word.as_mut_ptr() as u32,
            0,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_860C)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
        call_f64_1(0x8016_8FE0, previous, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32);
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x80C5_85A0)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
    }

    let speed = platform::read_u32(crate::platform::rel(0x80C5_859C));
    DBaseActor::at(actor).speed().set_x(f32::from_bits(speed));
    DBaseActor::at(actor).speed().set_y(f32::from_bits(speed));
    DBaseActor::at(actor).speed().set_z(f32::from_bits(speed));

    let side = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor).set_facing(side);
    let scale = vcall1(actor + DaEnBossLemmy::OFFSET_VPTR, 0x520, actor as u32) as i16;
    let direction = platform::read_u8(0x8042_C1A0 + side as usize) as i8;
    DaEnBossLemmy::at(actor).set_unk_794(1);
    DBaseActor::at(actor).angle().set_y(((direction as i32 * scale as i32) as i16 as u16) as i16);

    let sub = class_call1(actor, 0x658, actor as u32) as usize;
    if sub != 0 {
        class_call2(sub, 0xD4, sub as u32, crate::platform::rel(0x8082_CE04));
    }
}

/// State entry that sets the horizontal speed and the `+0xF4` impulse from the
/// facing side and the current tier.
///
/// The tier comes from `(*(actor + 0x5F8))->vtable[+0x0C]` and `[+0x10]`: a
/// non-zero first tier uses `2.0`, a zero first tier uses `2.5` when the second
/// tier is zero and `2.0` otherwise. The signed direction byte at
/// `0x8042C1A0[+0x348]` is converted with the `0x43300000` idiom against the
/// bias at `0x80C585E0` and multiplied by the selected tier.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c399b0`, address `0x80C399B0`, size 236 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c399b0_FUN_80c399b0.c`.
///
/// # Arguments
/// * `actor` - actor with side byte `+0x348` and speed fields `+0xE8..+0xF4`.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xF0`, `+0xF4`, `+0x11C` and again `+0xEC`.
///
/// # Safety
/// The `+0x5F8` object must be live.
///
/// # Confidence
/// high - the tier branches, the direction byte and the bias address are
/// literal.
pub unsafe fn da_en_boss_lemmy_initialize_state_chase(actor: usize) {
    let tier_object = DEnBoss::at(actor).hit_points() as usize;
    let first = vcall0(tier_object, 0x0C);
    let mut factor = platform::read_f32(crate::platform::rel(0x80C6_62B0));

    if first == 0 {
        let second = vcall0(tier_object, 0x10);
        factor = platform::read_f32(crate::platform::rel(0x80C6_62B8));
        if second != 0 {
            factor = platform::read_f32(crate::platform::rel(0x80C6_62B4));
        }
    }

    let zero = platform::read_f32(crate::platform::rel(0x80C5_859C));
    let side = platform::read_u8(0x8042_C1A0 + DActor::at(actor as usize).facing() as usize) as i8;
    DBaseActor::at(actor as usize).speed().set_x(zero);
    DBaseActor::at(actor as usize).speed().set_y(zero);
    DBaseActor::at(actor as usize).speed().set_z(zero);
    let impulse = int_to_double(
        side as i32 as u32,
        read_f64(crate::platform::rel(0x80C5_85E0)),
    ) as f32;
    DBaseActor::at(actor as usize).speed_target().set_x(impulse * factor);
    DBaseActor::at(actor as usize).set_accel(platform::read_f32(crate::platform::rel(0x80C6_62C0)));
    DBaseActor::at(actor as usize).speed().set_y(zero);
}

/// Tail-branches to the `main.dol` helper `0x800AE500`.
///
/// The raw text is one instruction, `b 0x800AE500`, so every register is
/// inherited from the caller. The `main.dol` inventory has no recovered body
/// for `0x800AE500`; the two other call sites in this module ([`da_en_boss_castle_iggy_finalize_state_demo_wait`]
/// and [`da_en_boss_castle_morton_finalize_state_demo_wait`]) are exported as argument-less calls, so it is modelled
/// as a no-argument call.
///
/// # Original
/// - Ghidra: `thunk_EXT_FUN_800ae500` at `0x80C3AF50` (4 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3af50_thunk_EXT_FUN_800ae500.c`
///
/// # Arguments
/// None modelled; the target's argument registers are inherited.
///
/// # Returns
/// Nothing modelled; the target's `r3` is passed through to the original
/// caller unchanged by the branch.
///
/// # Side effects
/// Whatever `0x800AE500` does; `// inferred:` both known call sites are effect
/// teardown/reset code.
///
/// # Safety
/// The caller must leave the register state that `0x800AE500` expects.
///
/// # Confidence
/// medium - the four-byte branch target is exact, but the callee body and its
/// argument list are absent from the `main.dol` inventory, so the call model
/// cannot be proven.
pub unsafe fn da_en_boss_lemmy_finalize_state_demo_wait() {
    platform::call0(0x800A_E500);
}

/// Tail-branches to the `main.dol` helper `0x800AE510`.
///
/// The raw text is one instruction, `b 0x800AE510`, so every register is
/// inherited from the caller. `0x800AE510` has no recovered body in the
/// `main.dol` inventory, so it is modelled as a no-argument call.
///
/// # Original
/// - Ghidra: `thunk_EXT_FUN_800ae510` at `0x80C3AF60` (4 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3af60_thunk_EXT_FUN_800ae510.c`
///
/// # Arguments
/// None modelled; the target's argument registers are inherited.
///
/// # Returns
/// Nothing modelled; the target's `r3` is passed through to the original
/// caller unchanged by the branch.
///
/// # Side effects
/// Whatever `0x800AE510` does.
///
/// # Safety
/// The caller must leave the register state that `0x800AE510` expects.
///
/// # Confidence
/// medium - the four-byte branch target is exact, but the callee body and its
/// argument list are absent from the `main.dol` inventory, so the call model
/// cannot be proven.
pub unsafe fn da_en_boss_lemmy_execute_state_demo_wait(this: u32) {
    // `b 0x800AE510`: a tail call with r3 unchanged.
    platform::call1(0x800A_E510, this);
}


// ---------------------------------------------------------------------------
// Larry actor constructor (0x80C37DF0) and castle spawn phase (0x80C23FD0)
// ---------------------------------------------------------------------------

/// Creates and initializes the Larry actor.
///
/// The actor is the incoming `r3`. The constructor snapshots the spawn
/// position into `+0xE78..+0xE80`, derives two alternate positions into
/// `+0xE84/+0xE88` from `0x80C58594`/`0x80C58598`, and fills the eleven-word
/// state block at `+0xE8C..+0xEB4` with `0x80C5859C`. It then sets the common
/// motion fields, chooses the initial heading from the table at `0x8042C1A4`,
/// stores the clip-name table at `+0x750..+0x760`, writes the scale pair at
/// `+0x840/+0x844`, installs the sub-objects and their constants, and finishes
/// with class slots `+0x654`/`+0x658`, and the tail returns `1`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c37df0`, address `0x80C37DF0`, size 620 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37df0_FUN_80c37df0.c`.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the actor from
///   the incoming `r3` (`lfs f5,0xAC(r3)`) and the tail `li r3,1` is the
///   return value.
///
/// # Arguments
/// * `actor` - the actor; the incoming `r3`.
///
/// # Side effects
/// Allocates an actor and writes its full initial state, including the clip
/// pointer table (`jump_st`, `throw_st`, `damage`) and `Wm_le_shelltail`.
///
/// # Safety
/// `actor` must be a writable actor of at least `0xAF4` bytes.
///
/// # Confidence
/// medium - every store, table address and call is exact; the field roles are
/// inferred from the surrounding Larry registrars and clip names, and the
/// `0x8042BB08/0C` and `0x80C6632C..38` words are opaque constants.
pub unsafe fn init_lemmy_actor_80c37df0(actor: usize) -> u32 {

    let marker = platform::read_u32(crate::platform::rel(0x80C5_859C));
    let x = DBaseActor::at(actor).pos().x();
    let y = DBaseActor::at(actor).pos().y();
    let z = DBaseActor::at(actor).pos().z().to_bits();

    DaEnBossLemmy::at(actor).set_start_x(x);
    DaEnBossLemmy::at(actor).set_start_y(y);
    DaEnBossLemmy::at(actor).set_start_z(z);
    DaEnBossLemmy::at(actor).set_unk_e84(x - platform::read_f32(crate::platform::rel(0x80C5_8594)));
    DaEnBossLemmy::at(actor).set_unk_e88(platform::read_f32(crate::platform::rel(0x80C5_8598)) + y);

    DaEnBossLemmy::at(actor).set_unk_e8c(marker);
    DaEnBossLemmy::at(actor).set_unk_e98(marker);
    DaEnBossLemmy::at(actor).set_unk_e94(marker);
    DaEnBossLemmy::at(actor).set_unk_ea0(marker);
    DaEnBossLemmy::at(actor).set_unk_e9c(marker);
    DaEnBossLemmy::at(actor).set_unk_ea8(marker);
    DaEnBossLemmy::at(actor).set_unk_ea4(marker);
    DaEnBossLemmy::at(actor).set_unk_eb4(marker);
    DaEnBossLemmy::at(actor).set_unk_eb0(marker);
    DaEnBossLemmy::at(actor).set_unk_eac(marker);
    DaEnBossLemmy::at(actor).set_unk_eb8(0);

    platform::call2(0x8016_A000, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DaEnBossLemmy::OFFSET_MODEL_CALLBACK) as u32);

    let base = platform::read_u32(crate::platform::rel(0x80C5_859C));
    let light = platform::read_u32(crate::platform::rel(0x80C5_85A0));
    let mid = platform::read_u32(crate::platform::rel(0x80C5_85A4));
    let other = platform::read_u32(crate::platform::rel(0x80C5_85A8));
    let tail = platform::read_u32(crate::platform::rel(0x80C5_85AC));
    let table_a = platform::read_u32(0x8042_BB08);
    let table_b = platform::read_u32(0x8042_BB0C);

    DBaseActor::at(actor).scale().set_x(f32::from_bits(light));
    DBaseActor::at(actor).scale().set_y(f32::from_bits(light));
    DBaseActor::at(actor).scale().set_z(f32::from_bits(light));
    DActor::at(actor).visible_offset().set_x(f32::from_bits(base));
    DActor::at(actor).visible_offset().set_y(f32::from_bits(mid));
    DActor::at(actor).visible_size().set_x(f32::from_bits(other));
    DActor::at(actor).visible_size().set_y(f32::from_bits(mid));
    DActor::at(actor).unk_328().set_x(f32::from_bits(table_a));
    DActor::at(actor).unk_328().set_y(f32::from_bits(table_b));
    DBaseActor::at(actor).center_offset().set_x(f32::from_bits(base));
    DBaseActor::at(actor).center_offset().set_y(f32::from_bits(tail));
    DBaseActor::at(actor).center_offset().set_z(f32::from_bits(base));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor).set_facing(facing);
    DBaseActor::at(actor).angle().set_y(platform::read_u16(0x8042_C1A4 + facing as usize * 2) as i16);

    platform::call0(0x800B_30C0);

    let slope = read_f64(crate::platform::rel(0x80C5_85B0));
    let offset = read_f64(crate::platform::rel(0x80C5_85B8));
    let factor = platform::read_f32(crate::platform::rel(0x80C6_6300)) as f64;
    let scaled = slope * factor - offset;

    platform::write_f32(actor + DEnTorideKokoopa::OFFSET_MOVE_LIMIT, scaled as f32);
    DaEnBossLemmy::at(actor).set_unk_750(crate::platform::rel(0x80C6_5F40)); // &PTR_DAT_80c65f40
    DEnTorideKokoopa::at(actor).set_unk_754(crate::platform::rel(0x80C6_5F60)); // &PTR_s_jump_st...
    DEnTorideKokoopa::at(actor).set_unk_758(crate::platform::rel(0x80C6_5FD4)); // &PTR_s_throw_st...
    DEnTorideKokoopa::at(actor).set_unk_75c(crate::platform::rel(0x80C6_6038)); // &PTR_s_damage...
    DaEnBossLemmy::at(actor).set_clip_table(crate::platform::rel(0x80C6_60D0)); // &PTR_DAT_80c660d0
    platform::write_f32(actor + DEnTorideKokoopa::OFFSET_MOVE_LIMIT + 0x4, -scaled as f32);

    platform::call3(
        0x8008_C3E0,
        (actor + DActor::OFFSET_CC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_851C),
    );
    platform::write_u32(actor + DActor::OFFSET_CC + 0x1c, platform::read_u32(crate::platform::rel(0x80C6_632C)));
    platform::write_u32(actor + DActor::OFFSET_CC + 0x20, platform::read_u32(crate::platform::rel(0x80C6_6330)));
    platform::write_u32(actor + DActor::OFFSET_CC + 0x24, platform::read_u32(crate::platform::rel(0x80C6_6334)));
    platform::write_u32(actor + DActor::OFFSET_CC + 0x28, platform::read_u32(crate::platform::rel(0x80C6_6338)));
    platform::call1(0x8008_C330, (actor + DActor::OFFSET_CC) as u32);

    platform::call5(
        0x8006_D090,
        (actor + DActor::OFFSET_BC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_84D0),
        crate::platform::rel(0x80C5_84C0),
        crate::platform::rel(0x80C5_84E8),
    );
    platform::call5(
        0x8007_57B0,
        (actor + DBaseActor::OFFSET_POS) as u32,
        (actor + DaEnBossLemmy::OFFSET_UNK_E90) as u32,
        0,
        1,
        0xFFFF_FFFF,
    );

    DBaseActor::at(actor).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_85C0))));

    let created = vcall2(actor + DaEnBossLemmy::OFFSET_VPTR, 0x654, actor as u32, 0);
    DaEnBossLemmy::at(actor).set_unk_e74(created);

    let child = vcall1(actor + DaEnBossLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
    let child_fn = actor_method(child, 0x288);
    let child_value = crate::platform::guest_fn!(child_fn, fn(u32) -> f32)(child as u32) as f64;

    DEnTorideKokoopa::at(actor).set_effect_names(crate::platform::rel(0x80C5_8540)); // s_Wm_le_shelltail
    DaEnBossLemmy::at(actor).set_unk_e6c(crate::platform::rel(0x80C6_6238));
    DEnTorideKokoopa::at(actor).set_shell_node(0);
    DBaseActor::at(actor).pos().set_y(DBaseActor::at(actor).pos().y()
            + (platform::read_f32(crate::platform::rel(0x80C5_85C4)) as f64 * child_value) as f32);
    DEnTorideKokoopa::at(actor).set_root_node(0);

    1
}

/// Allocates `0xFF0` bytes and constructs the `0xFF0`-byte base phase object.
///
/// `// inferred:` the class vtable `0x80C663E0` is the same base vtable the
/// wave-10 `0x1138` constructor installs before switching to its derived
/// vtable, so this is the base-class allocator of that phase-object family.
/// The constructor installs the class vtable `0x80C663E0`, clears `+0xE74`,
/// stores the secondary vtable `0x80C66A50` at `+0xEBC`, points `+0xEC0` back to
/// the actor, initializes the `+0xEC4` controller, clears the six state words
/// `+0xFD8..+0xFE8` and overwrites the controller's first word with the vtable
/// `0x80310ED8`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c37cb0`, address `0x80C37CB0`, size 164 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37cb0_FUN_80c37cb0.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocation, base-constructor call, one controller initialization and nine
/// stores.
///
/// # Safety
/// The runtime allocator must be ready and the controller helper must be valid.
///
/// # Confidence
/// high - every store and constant is literal.
pub unsafe fn da_en_boss_lemmy_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0xFF0) as usize;
    if this != 0 {
        platform::call1(0x800A_88A0, this as u32);
        platform::write_u32(this + DaEnBossLemmy::OFFSET_VPTR, crate::platform::rel(0x80C6_63E0));
        DaEnBossLemmy::at(this).set_unk_e74(0);
        platform::write_u32(this + DaEnBossLemmy::OFFSET_MODEL_CALLBACK, crate::platform::rel(0x80C6_6A50));
        DaEnBossLemmy::at(this).set_self_ptr(this as u32);
        platform::call1(0x802D_7AA0, (this + DaEnBossLemmy::OFFSET_EFFECT) as u32);
        DaEnBossLemmy::at(this).set_unk_fd8(0);
        DaEnBossLemmy::at(this).set_unk_fdc(0);
        DaEnBossLemmy::at(this).set_unk_fe0(0);
        DaEnBossLemmy::at(this).set_unk_fe1(0);
        DaEnBossLemmy::at(this).set_unk_fe4(0);
        DaEnBossLemmy::at(this).set_unk_fe8(0);
        platform::write_u32(this + DaEnBossLemmy::OFFSET_EFFECT, 0x8031_0ED8);
    }
    this
}

/// Collision response: tests the `+0x5F8` query, applies the impact to the
/// other actor and starts the recoil.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c38c30`, address `0x80C38C30`, size 340 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c38c30_FUN_80c38c30.c`.
///
/// # Arguments
/// * `actor` - the boss actor: query object `+0x5F8`, timer `+0x84C`, model
///   switch `+0x67C`, model `+0x79C`, target selector `+0x770` and the 16-bit
///   countdown `+0xEB8`.
/// * `other` - the colliding actor, whose class slot `+0x6C` returns a byte
///   pointer.
///
/// # Side effects
/// Writes timer `0x3C`. When the query succeeds it runs `0x80C38FC0`, applies
/// an `0x801662F0` model switch, calls class slot `+0x98`, runs the position
/// helper `0x8008C380` and, if `*other.class[+0x6C] < 4`, calls the impact
/// script `0x800E20A0` with `5`. It then resolves the current target, calls
/// `0x80162510`, sends notifications `0x80358404` and `0x8082CDC8`, and clears
/// `+0xEB8`.
///
/// # Safety
/// Both actors and the two objects they expose must be live.
///
/// # Confidence
/// medium - the control flow and stores are literal; `0x80C38FC0` keeps its
/// raw address and the meaning of the `5` impact id is inferred.
pub unsafe fn da_en_boss_lemmy_set_fire_damage(actor: usize, other: usize) {
    DEnTorideKokoopa::at(actor).set_unk_84c(0x3C);

    let query_object = DEnBoss::at(actor).hit_points() as usize;
    if vcall0(query_object, 0x18) != 0 {
        platform::call1(crate::platform::rel(0x80C3_8FC0), actor as u32);
        call_f64_2(
            0x8016_62F0,
            platform::read_f32(crate::platform::rel(0x80C5_859C)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_MAT_CLR_ANIM) as u32,
            1,
        );
        vcall1(actor + DaEnBossLemmy::OFFSET_VPTR, 0x98, actor as u32);
        platform::call1(0x8008_C380, (actor + DEnTorideKokoopa::OFFSET_COLLISION) as u32);

        let flags = class_call1(other, 0x6C, other as u32) as usize;
        if platform::read_u8(flags) < 4 {
            // observed: r6 keeps the sign-extended kind byte.
            call_ff_uuuu(
                0x800E_20A0,
                platform::read_f32(0x8042_CC88) as f64,
                platform::read_f32(0x8042_CC8C) as f64,
                platform::read_u32(0x8042_A050),
                actor as u32,
                5,
                platform::read_u8(flags) as i8 as i32 as u32,
            );
        }

        let mut target = 0usize;
        if DEnTorideKokoopa::at(actor).base_id() != 0 {
            target = platform::call1(0x8016_2D00, DEnTorideKokoopa::at(actor).base_id()) as usize;
        }
        if target != 0 {
            // observed 0x80C38D10: `r3` still holds the `0x80162D00` result.
            platform::call1(0x8016_2510, target as u32);
        }

        class_call2(actor, 0xD4, actor as u32, 0x8035_8404);
        let sub = class_call1(actor, 0x658, actor as u32) as usize;
        if sub != 0 {
            class_call2(sub, 0xD4, sub as u32, crate::platform::rel(0x8082_CDC8));
        }
        DaEnBossLemmy::at(actor).set_unk_eb8(0);
    }
}

/// Turns the actor toward the partner in `+0x764` by two angle units.
///
/// The turn direction is selected by the side byte at `+0x348`: a zero side
/// turns negative when the partner is to the left, a non-zero side turns
/// positive when the partner is to the right. The result is applied through
/// `0x8015F4F0(actor + 0xEB8, delta, 0x1000)`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c38900`, address `0x80C38900`, size 152 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c38900_FUN_80c38900.c`.
///
/// # Arguments
/// * `actor` - actor with partner id `+0x764`, side byte `+0x348` and angle
///   accumulator `+0xEB8`.
///
/// # Side effects
/// One partner lookup and one angle write.
///
/// # Safety
/// The partner lookup `0x8005F900` must return a live object.
///
/// # Confidence
/// high - the two halfword constants were read from the analysis image
/// (`0x80C662D0 = 0x4000`, `0x80C662D2 = 0x1000`) and the branches are literal.
pub unsafe fn step_angle_toward_player_side_80c38900(actor: usize) {
    let partner = platform::call1(
        0x8005_F900,
        DEnTorideKokoopa::at(actor).look_player_no(),
    ) as usize;

    let mut delta = 0i32;
    if DActor::at(actor).facing() == 0 {
        if DBaseActor::at(partner).pos().x() < DBaseActor::at(actor).pos().x() {
            delta = -(read_i16(crate::platform::rel(0x80C6_62D0)) as i32);
        }
    } else if DBaseActor::at(actor).pos().x() < DBaseActor::at(partner).pos().x() {
        delta = read_i16(crate::platform::rel(0x80C6_62D0)) as i32;
    }

    platform::call3(
        0x8015_F4F0,
        (actor + DaEnBossLemmy::OFFSET_UNK_EB8) as u32,
        delta as u32,
        read_i16(crate::platform::rel(0x80C6_62D2)) as i32 as u32,
    );
}

// ---------------------------------------------------------------------------
// Wave 15 - collision queries, damage relay and aim/travel helpers
// (0x80C22580..0x80C473F0)
// ---------------------------------------------------------------------------

/// Tests whether the actor's controller currently matches one of two clip
/// names and is allowed to act.
///
/// The body returns `0` when `+0x5F4` is non-zero, when the first name test
/// fails, when the byte at `+0x1EA` is zero, or when bit 1 of `+0x794` is set.
/// Otherwise it repeats the lookup with the second name `0x80C6FC74` and
/// returns `1` only when that lookup is zero (the `countLeadingZeros` idiom
/// implements `== 0`).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c390b0`, address `0x80C390B0`, size 228 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c390b0_FUN_80c390b0.c`.
///
/// # Arguments
/// * `actor` - actor with controller object `+0x394` and gate fields
///   `+0x1EA`, `+0x5F4`, `+0x794`.
///
/// # Returns
/// `1` when the second name matches and all gates pass, otherwise `0`.
///
/// # Side effects
/// Up to three virtual calls; no stores.
///
/// # Safety
/// The `+0x394` controller and its returned name object must be live.
///
/// # Confidence
/// high - both name pointers and the bit test are literal; the `+0x28` slot is
/// called once without an argument and once with `actor + 0x394`, exactly as
/// printed by the export.
pub unsafe fn da_en_boss_lemmy_is_quake_damage(actor: usize) -> u32 {
    if DEnBoss::at(actor).quake_taken() != 0 {
        return 0;
    }

    let first_object = vcall0(actor + DActorMultiState::OFFSET_STATE_MGR, 0x28) as usize;
    let first = vcall2(first_object, 0x14, first_object as u32, crate::platform::rel(0x80C6_FCF4));
    if first != 0 {
        return 0;
    }
    if platform::read_u8(actor + DActor::OFFSET_CC + 0xa2) == 0 {
        return 0;
    }
    if (DaEnBossLemmy::at(actor).unk_794() & 2) != 0 {
        return 0;
    }

    let second_object = vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x28, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32) as usize;
    let second = vcall2(second_object, 0x14, second_object as u32, crate::platform::rel(0x80C6_FC74));
    let folded = ((second as i32).wrapping_neg() | second as i32) as u32;
    (folded >> 31).leading_zeros() >> 5
}

/// Returns the damage multiplier for the current controller tier.
///
/// A non-zero first tier returns `1.1`; a zero first tier returns `1.5` when
/// the second tier is zero and `1.25` otherwise.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c39410`, address `0x80C39410`, size 132 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c39410_FUN_80c39410.c`.
///
/// # Arguments
/// * `actor` - actor whose tier object lives at `+0x5F8`.
///
/// # Returns
/// The multiplier as `f64` (the export promotes the three `f32` constants).
///
/// # Side effects
/// Two virtual calls.
///
/// # Safety
/// The `+0x5F8` object must be live.
///
/// # Confidence
/// high - the branch structure and all three constants are literal.
pub unsafe fn get_anim_rate_by_hit_points_80c39410(actor: usize) -> f64 {
    let tier_object = DEnBoss::at(actor).hit_points() as usize;
    if vcall0(tier_object, 0x0C) != 0 {
        return platform::read_f32(crate::platform::rel(0x80C5_85EC)) as f64;
    }
    if vcall0(tier_object, 0x10) == 0 {
        return platform::read_f32(crate::platform::rel(0x80C5_85F4)) as f64;
    }
    platform::read_f32(crate::platform::rel(0x80C5_85F0)) as f64
}

/// Moves the animation progress at `+0x644` toward a target by one step.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c39380`, address `0x80C39380`, size 140 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c39380_FUN_80c39380.c`.
///
/// # Arguments
/// * `target` - requested progress value.
/// * `actor` - actor with the animation controller at `+0x644`.
///
/// # Side effects
/// Reads the current value with `0x801680C0`, clamps it to within the `0.05`
/// step at `0x80C585E8`, and writes the result with `0x801680E0`.
///
/// # Safety
/// `actor` must be live and `+0x644` must be an animation object.
///
/// # Confidence
/// high - the three-branch clamp is exact.
pub unsafe fn step_anim_rate_toward_target_80c39380(target: f64, actor: usize) {
    let current = call_f32_1(0x8016_80C0, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32) as f64;
    let step = platform::read_f32(crate::platform::rel(0x80C5_85E8)) as f64; // 0.05
    let result;

    // Tested as in the listing (`current > target`, then `current < target`),
    // so a NaN keeps `current`.
    if !(current > target) {
        result = if current < target {
            let upper = ((current + step) as f32) as f64;
            if target < upper {
                target
            } else {
                upper
            }
        } else {
            current
        };
    } else {
        let lower = ((current - step) as f32) as f64;
        result = if lower < target { target } else { lower };
    }

    call_f64_1(0x8016_80E0, result, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32);
}

/// Plays the exit sound and notifies the phase object, then clears the
/// `+0xEB8` counter and ticks the `+0xEC4` sub-object.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c38b50`, address `0x80C38B50`, size 112 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c38b50_FUN_80c38b50.c`.
///
/// # Arguments
/// * `actor` - actor with the class vtable at `+0x60`, the counter at `+0xEB8`
///   and the sub-object at `+0xEC4`.
///
/// # Side effects
/// Calls `0x800A9190`, sends `0x8082CDC8` to the object returned by class slot
/// `+0x658`, zeroes the 16-bit counter, and calls [`forward_to_vcall1_80c38fc0`].
///
/// # Safety
/// The class vtable and the sub-object must be valid.
///
/// # Confidence
/// high - the call order, the two stores and the descriptor argument are
/// literal.
pub unsafe fn change_linked_state_and_reset_80c38b50(actor: usize, r4: u32) {
    // r3 and the caller's r4 reach 0x800A9190 unchanged.
    platform::call2(0x800A_9190, actor as u32, r4);
    let phase = vcall1(actor + DaEnBossLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
    if phase != 0 {
        vcall2(phase + 0x60, 0xD4, phase as u32, crate::platform::rel(0x8082_CDC8));
    }
    DaEnBossLemmy::at(actor).set_unk_eb8(0);
    forward_to_vcall1_80c38fc0(actor);
}

/// Ticks the `+0xEC4` sub-object first, then clears the `+0xEB8` counter and
/// notifies the phase object.
///
/// This is the mirror order of [`change_linked_state_and_reset_80c38b50`]; the pair is used when a state
/// is left through a different base hook.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c38bc0`, address `0x80C38BC0`, size 112 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c38bc0_FUN_80c38bc0.c`.
///
/// # Arguments
/// * `actor` - actor with the class vtable at `+0x60`, the counter at `+0xEB8`
///   and the sub-object at `+0xEC4`.
///
/// # Side effects
/// Calls `0x800A9280`, [`forward_to_vcall1_80c38fc0`], zeroes the counter and sends
/// `0x8082CDC8` to the class slot `+0x658` object.
///
/// # Safety
/// The class vtable and the sub-object must be valid.
///
/// # Confidence
/// high - the order is the only difference from [`change_linked_state_and_reset_80c38b50`] and every call
/// is literal.
pub unsafe fn change_linked_actor_state_80c38bc0(actor: usize, r4: u32) {
    // r3 and the caller's r4 reach 0x800A9280 unchanged.
    platform::call2(0x800A_9280, actor as u32, r4);
    forward_to_vcall1_80c38fc0(actor);
    DaEnBossLemmy::at(actor).set_unk_eb8(0);
    let phase = vcall1(actor + DaEnBossLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
    if phase != 0 {
        vcall2(phase + 0x60, 0xD4, phase as u32, crate::platform::rel(0x8082_CDC8));
    }
}

/// Ticks the `+0xEC4` sub-object and notifies the phase object without
/// touching the `+0xEB8` counter.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c38ee0`, address `0x80C38EE0`, size 104 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c38ee0_FUN_80c38ee0.c`.
///
/// # Arguments
/// * `actor` - actor with the class vtable at `+0x60` and the sub-object at
///   `+0xEC4`.
///
/// # Side effects
/// Calls `0x800A99D0`, [`forward_to_vcall1_80c38fc0`], then sends `0x8082CDC8` to the class
/// slot `+0x658` object when it exists.
///
/// # Safety
/// The class vtable and the sub-object must be valid.
///
/// # Confidence
/// high - the three calls and the optional notification are literal.
pub unsafe fn da_en_boss_lemmy_set_quake_damage(actor: usize) {
    platform::call1(0x800A_99D0, actor as u32);
    forward_to_vcall1_80c38fc0(actor);
    let phase = vcall1(actor + DaEnBossLemmy::OFFSET_VPTR, 0x658, actor as u32) as usize;
    if phase != 0 {
        vcall2(phase + 0x60, 0xD4, phase as u32, crate::platform::rel(0x8082_CDC8));
    }
}

/// Ticks the sub-object embedded at `+0xEC4`.
///
/// The export prints the call with no argument; `// inferred:` the receiver is
/// the sub-object address itself, because the same `+0xEC4` block is set up and
/// torn down as an embedded object with its own vtable in [`destroy_boss_object_80c06c90`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c38fc0`, address `0x80C38FC0`, size 16 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c38fc0_FUN_80c38fc0.c`.
///
/// # Arguments
/// * `actor` - object whose `+0xEC4` is the embedded sub-object.
///
/// # Side effects
/// One virtual call through slot `+0x10` of the sub-object vtable.
///
/// # Safety
/// `+0xEC4` must hold a readable vtable pointer and the slot must be valid
/// code.
///
/// # Confidence
/// medium - the slot and receiver shape are literal; the receiver follows the
/// embedded-object convention used by [`branch_by_state_query_80c477b0`] and [`play_sounds_by_state_80c43fd0`].
pub unsafe fn forward_to_vcall1_80c38fc0(actor: usize) {
    vcall1(actor + DaEnBossLemmy::OFFSET_EFFECT, 0x10, (actor + DaEnBossLemmy::OFFSET_EFFECT) as u32);
}

/// Starts the `Wm_le_magicattack_st` state through the `+0xEC4` controller.
///
/// Slot `+0xA0` of the controller at `+0xEC4` receives the controller, the
/// state name `0x80C663B0`, `0`, the `+0x774` payload pointer and two zeros.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c38fd0`, address `0x80C38FD0`, size 44 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c38fd0_FUN_80c38fd0.c`.
///
/// # Arguments
/// * `this` - actor with the controller at `+0xEC4` and payload at `+0x774`.
///
/// # Side effects
/// One six-argument virtual call.
///
/// # Safety
/// The controller at `+0xEC4` must hold a valid vtable.
///
/// # Confidence
/// medium - the slot, string and five arguments are literal; Ghidra could not
/// recover the jump table and reports the indirect call as a call.
pub unsafe fn emit_magicattack_effect_80c38fd0(this: usize) {
    let controller = this + DaEnBossLemmy::OFFSET_EFFECT;
    let function = object_method(controller, 0xA0);
    platform::call6(
        function,
        controller as u32,
        crate::platform::rel(0x80C6_63B0),
        0,
        (this + DEnTorideKokoopa::OFFSET_BLITZ_POS) as u32,
        0,
        0,
    );
}

/// Resolves five `+0x30` links and recurses on the sixth.
///
/// See [`find_pending_chain_node_80c18390`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d3a0`, address `0x80C3D3A0`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d3a0_FUN_80c3d3a0.c`.
///
/// # Arguments
/// * `node` - first object of the chain.
///
/// # Returns
/// The first object whose probe returned nonzero, or the recursive result.
///
/// # Side effects
/// Five virtual calls per body; one recursive body when all probes fail.
///
/// # Safety
/// Every `+0x30` link must be readable and hold a valid vtable pointer.
///
/// # Confidence
/// high - the body matches the translated [`find_pending_chain_node_80c18390`] after relocation.
pub unsafe fn find_pending_chain_node_80c3d3a0(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = platform::read_u32(current + 0x30) as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C3_D3A0u32), || find_pending_chain_node_80c3d3a0(platform::read_u32(current + 0x30) as usize))
    }
}

/// Enters the `Wm_le_magicattack_st` state through the `+0xEC4` controller.
///
/// The controller vtable slot `+0xA0` receives the controller pointer, the
/// state name `0x80C663B0`, the actor window `+0x774`, and three zero words.
/// This is a tail call; the export's "could not recover jumptable" warning
/// refers to the indirect dispatch, not to missing code.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c39000`, address `0x80C39000`, size 44 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c39000_FUN_80c39000.c`.
///
/// # Arguments
/// * `this` - actor with the `+0xEC4` controller and the `+0x774` window.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One six-argument virtual call.
///
/// # Safety
/// The controller at `+0xEC4` must be live and expose a valid slot `+0xA0`.
///
/// # Confidence
/// high - the string address, slot and all six arguments are literal.
pub unsafe fn emit_magicattack_effect_80c39000(this: usize) {
    vcall6(
        this + DaEnBossLemmy::OFFSET_EFFECT,
        0xA0,
        (this + DaEnBossLemmy::OFFSET_EFFECT) as u32,
        crate::platform::rel(0x80C6_63B0),
        0,
        (this + DEnTorideKokoopa::OFFSET_BLITZ_POS) as u32,
        0,
        0,
    );
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// Same shape as [`compare_name_suffix_80c18470`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d480`, address `0x80C3D480`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d480_FUN_80c3d480.c`.
///
/// # Confidence
/// medium - byte-identical to [`compare_name_suffix_80c37b90`] after relocation; the two string
/// helpers are named from their calling shape only.
pub unsafe fn compare_name_suffix_80c3d480(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

/// Destroys one state object through `0x8015F800`, then releases it if asked.
///
/// Same shape as [`destroy_state_object_80c09d20`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d190`, address `0x80C3D190`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d190_FUN_80c3d190.c`.
///
/// # Arguments
/// * `this` - state object to destroy; may be null.
/// * `free_it` - when positive, also release the block.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800`; may call the allocator release `0x802B9280`.
///
/// # Safety
/// `this` must be null or an object accepted by `0x8015F800`.
///
/// # Confidence
/// high - byte-identical to [`destroy_state_object_80c09d20`] after relocation.
pub unsafe fn destroy_state_object_80c3d190(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of a destructor-adapter pair that sits `0x60`
/// bytes before the `0x1118`-byte actor constructor [`da_en_boss_ludwig_c_class_init`]; the
/// second half [`call_interface_slot_24_80c3d570`] is `0x30` bytes further on.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d540`, address `0x80C3D540`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d540_FUN_80c3d540.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x18`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// Same hidden-`r12` this-adjust convention as `game::bases::call_interface_slot_18_806512f0`.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_18_80c3d540(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of a destructor-adapter pair that sits `0x60`
/// bytes before the `0x1118`-byte actor constructor [`da_en_boss_ludwig_c_class_init`]; the first
/// half [`call_interface_slot_18_80c3d540`] is `0x30` bytes earlier.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d570`, address `0x80C3D570`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d570_FUN_80c3d570.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x24`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// Same hidden-`r12` this-adjust convention as `game::bases::call_interface_slot_18_806512f0`.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_24_80c3d570(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- Wave 32, cluster 1: the 0x80C3D1F0 factory run ------------------------
//
// Thirteen 12-byte bodies at 0x80C3D1F0..0x80C3D2B0, one contiguous run
// between the 92-byte runner destroy_state_object_80c3d190 and the handler family that starts
// at find_pending_chain_node_80c3d3a0. Every body is the same three instructions (`lis r3,0` /
// `addi r3,r3,0` / `blr`); the immediates are filled by REL relocations, so
// the export shows one constant return each. The raw text of all thirteen
// bodies was checked in work/rels/d_en_bossNP.rel and is byte-identical apart
// from the relocation slots.
//
// Nine of the thirteen words also occur in the wave-31 run at 0x80C1C2E0.
// The constants are therefore shared state descriptors, not per-class ids.
// Neither a decompiled caller nor a data relocation in this module names this
// run, so the owning registrar stays unknown; the entries are translated
// body-for-body only.

/// Returns the opaque state word `0x80358804`.
///
/// `// inferred:` state-id factory and the first entry of the contiguous
/// `0x80C3D1F0` run; see the section note above for the shared body shape and
/// the unresolved owner. The same word is returned by [`return_data_80358804_80c1c2e0`], so it
/// cannot identify this run's class on its own.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d1f0`, address `0x80C3D1F0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d1f0_FUN_80c3d1f0.c`.
///
/// # Returns
/// `0x80358804`, an opaque `main.dol`-range word that the exports never
/// dereference.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return and the raw text is
/// `lis`/`addi`/`blr`.
pub unsafe fn return_data_80358804_80c3d1f0() -> u32 {
    0x8035_8804
}

/// Returns the opaque state word `0x803587C4`.
///
/// `// inferred:` second entry of the `0x80C3D1F0` run (see
/// [`return_data_80358804_80c3d1f0`]); the same word also appears in the wave-31 run.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d200`, address `0x80C3D200`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d200_FUN_80c3d200.c`.
///
/// # Returns
/// `0x803587C4`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803587c4_80c3d200() -> u32 {
    0x8035_87C4
}

/// Returns the opaque state word `0x80358784`.
///
/// `// inferred:` third entry of the `0x80C3D1F0` run (see
/// [`return_data_80358804_80c3d1f0`]); the same word also appears in the wave-31 run.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d210`, address `0x80C3D210`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d210_FUN_80c3d210.c`.
///
/// # Returns
/// `0x80358784`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358784_80c3d210() -> u32 {
    0x8035_8784
}

/// Returns the opaque state word `0x80358744`.
///
/// `// inferred:` fourth entry of the `0x80C3D1F0` run (see
/// [`return_data_80358804_80c3d1f0`]); the same word also appears in the wave-31 run.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d220`, address `0x80C3D220`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d220_FUN_80c3d220.c`.
///
/// # Returns
/// `0x80358744`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358744_80c3d220() -> u32 {
    0x8035_8744
}

/// Returns the opaque state word `0x80358704`.
///
/// `// inferred:` fifth entry of the `0x80C3D1F0` run (see
/// [`return_data_80358804_80c3d1f0`]); the same word also appears in the wave-31 run.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d230`, address `0x80C3D230`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d230_FUN_80c3d230.c`.
///
/// # Returns
/// `0x80358704`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358704_80c3d230() -> u32 {
    0x8035_8704
}

/// Returns the opaque state word `0x803586C4`.
///
/// `// inferred:` sixth entry of the `0x80C3D1F0` run (see
/// [`return_data_80358804_80c3d1f0`]). This word is unique to the run among the translated
/// factory tables, but that does not name an owner.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d240`, address `0x80C3D240`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d240_FUN_80c3d240.c`.
///
/// # Returns
/// `0x803586C4`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803586c4_80c3d240() -> u32 {
    0x8035_86C4
}

/// Returns the opaque state word `0x803576F4`.
///
/// `// inferred:` seventh entry of the `0x80C3D1F0` run (see
/// [`return_data_80358804_80c3d1f0`]); the same word also closes the wave-31 run at
/// [`return_data_803576f4_80c1c3a0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d250`, address `0x80C3D250`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d250_FUN_80c3d250.c`.
///
/// # Returns
/// `0x803576F4`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803576f4_80c3d250() -> u32 {
    0x8035_76F4
}

/// Returns the opaque state word `0x803585C4`.
///
/// `// inferred:` eighth entry of the `0x80C3D1F0` run (see
/// [`return_data_80358804_80c3d1f0`]). This word does not occur in the earlier translated
/// factory runs.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d260`, address `0x80C3D260`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d260_FUN_80c3d260.c`.
///
/// # Returns
/// `0x803585C4`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803585c4_80c3d260() -> u32 {
    0x8035_85C4
}

/// Returns the opaque state word `0x80358584`.
///
/// `// inferred:` ninth entry of the `0x80C3D1F0` run (see
/// [`return_data_80358804_80c3d1f0`]). This word does not occur in the earlier translated
/// factory runs.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d270`, address `0x80C3D270`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d270_FUN_80c3d270.c`.
///
/// # Returns
/// `0x80358584`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358584_80c3d270() -> u32 {
    0x8035_8584
}

/// Returns the opaque state word `0x80358384`.
///
/// `// inferred:` tenth entry of the `0x80C3D1F0` run (see
/// [`return_data_80358804_80c3d1f0`]). This word does not occur in the earlier translated
/// factory runs.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d280`, address `0x80C3D280`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d280_FUN_80c3d280.c`.
///
/// # Returns
/// `0x80358384`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358384_80c3d280() -> u32 {
    0x8035_8384
}

/// Returns the opaque state word `0x80358344`.
///
/// `// inferred:` eleventh entry of the `0x80C3D1F0` run (see
/// [`return_data_80358804_80c3d1f0`]); the same word also appears in the wave-31 run at
/// [`return_data_80358344_80c1c390`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d290`, address `0x80C3D290`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d290_FUN_80c3d290.c`.
///
/// # Returns
/// `0x80358344`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358344_80c3d290() -> u32 {
    0x8035_8344
}

/// Returns the opaque state word `0x80358304`.
///
/// `// inferred:` twelfth entry of the `0x80C3D1F0` run (see
/// [`return_data_80358804_80c3d1f0`]); the same word also appears in the wave-31 run at
/// [`return_data_80358304_80c1c380`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d2a0`, address `0x80C3D2A0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d2a0_FUN_80c3d2a0.c`.
///
/// # Returns
/// `0x80358304`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358304_80c3d2a0() -> u32 {
    0x8035_8304
}

/// Returns the opaque state word `0x803582C4`.
///
/// `// inferred:` thirteenth and last entry of the `0x80C3D1F0` run (see
/// [`return_data_80358804_80c3d1f0`]). The next function starts `0xF0` bytes later at
/// `0x80C3D3A0`, which confirms the run boundary.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d2b0`, address `0x80C3D2B0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d2b0_FUN_80c3d2b0.c`.
///
/// # Returns
/// `0x803582C4`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803582c4_80c3d2b0() -> u32 {
    0x8035_82C4
}

// --- Wave 32, cluster 2: the 0x80C37D60 factory run ------------------------
//
// Nine 12-byte bodies at 0x80C37D60..0x80C37DE0, one contiguous run between
// the 164-byte helper da_en_boss_lemmy_c_class_init and the 620-byte Larry actor constructor
// init_lemmy_actor_80c37df0. Every body is the same three instructions (`lis r3,0` /
// `addi r3,r3,0` / `blr`), and the raw text of all nine was checked in
// work/rels/d_en_bossNP.rel.
//
// All nine return 0x80377A04, the shared word already returned by the nine
// Morton entries of wave 28. Because the value is identical everywhere, this
// run cannot be split by return value, and no decompiled caller or data
// relocation in this module names it. The adjacent Larry constructor suggests
// a Larry-family table but does not prove it, so ownership stays unknown and
// only the bodies are translated.

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` state-id factory and the first entry of the contiguous
/// `0x80C37D60` run; see the section note above. Every entry in the run
/// returns this same word, which is also the word used by the nine Morton
/// entries of wave 28.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c37d60`, address `0x80C37D60`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37d60_FUN_80c37d60.c`.
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word that the exports never
/// dereference.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return and the raw text is
/// `lis`/`addi`/`blr`.
pub unsafe fn return_data_80377a04_80c37d60() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` second entry of the `0x80C37D60` run (see [`return_data_80377a04_80c37d60`]);
/// the body is identical to the first entry.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c37d70`, address `0x80C37D70`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37d70_FUN_80c37d70.c`.
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c37d70() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` third entry of the `0x80C37D60` run (see [`return_data_80377a04_80c37d60`]);
/// the body is identical to the first entry.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c37d80`, address `0x80C37D80`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37d80_FUN_80c37d80.c`.
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c37d80() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` fourth entry of the `0x80C37D60` run (see [`return_data_80377a04_80c37d60`]);
/// the body is identical to the first entry.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c37d90`, address `0x80C37D90`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37d90_FUN_80c37d90.c`.
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c37d90() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` fifth entry of the `0x80C37D60` run (see [`return_data_80377a04_80c37d60`]);
/// the body is identical to the first entry.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c37da0`, address `0x80C37DA0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37da0_FUN_80c37da0.c`.
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c37da0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` sixth entry of the `0x80C37D60` run (see [`return_data_80377a04_80c37d60`]);
/// the body is identical to the first entry.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c37db0`, address `0x80C37DB0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37db0_FUN_80c37db0.c`.
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c37db0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` seventh entry of the `0x80C37D60` run (see
/// [`return_data_80377a04_80c37d60`]); the body is identical to the first entry.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c37dc0`, address `0x80C37DC0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37dc0_FUN_80c37dc0.c`.
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c37dc0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` eighth entry of the `0x80C37D60` run (see
/// [`return_data_80377a04_80c37d60`]); the body is identical to the first entry.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c37dd0`, address `0x80C37DD0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37dd0_FUN_80c37dd0.c`.
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c37dd0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` ninth and last entry of the `0x80C37D60` run (see
/// [`return_data_80377a04_80c37d60`]). The next function is the Larry actor constructor
/// [`init_lemmy_actor_80c37df0`], `0x10` bytes later, which fixes the run boundary.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c37de0`, address `0x80C37DE0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37de0_FUN_80c37de0.c`.
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c37de0() -> u32 {
    0x8037_7A04
}

// --- Wave 34: the 0x80C38230 virtual-dispatch wrapper -----------------------
//
// Unlike the twelve-byte factories around it, this 48-byte body is a real
// two-step indirect call: it loads the object at `this + 0x394`, reads that
// object's `+0x10` slot, calls it, and returns `1` unconditionally. It sits
// between the four factories at `0x80C349B0..0x80C349E0` and the seventeen
// factories at `0x80C3D620..0x80C3D720`, so it belongs to the same
// `0x80C30000` region.

/// Calls the `+0x10` slot of the object stored at `this + 0x394` and reports success.
///
/// `// inferred:` this is a one-shot virtual dispatch wrapper: the owner slot
/// `+0x394` and the callee slot `+0x10` are literal in the export, and the
/// unconditional `return 1` is the wrapper's result, not the callee's.
///
/// # Original
/// - Ghidra: `FUN_80c38230` at `0x80C38230` (48 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c38230_FUN_80c38230.c`
///
/// # Arguments
/// - `param_1`: actor base. Only `+0x394` is read.
///
/// # Returns
/// Always `1`. The callee's return value is discarded.
///
/// # Side effects
/// One indirect call through the owner object's `+0x10` slot. Whatever the
/// callee does is observable; this wrapper itself writes no memory.
///
/// # Safety
/// `param_1 + 0x394` must be readable and must hold a readable object whose
/// `+0x10` word is the address of a callable function that accepts the owner
/// pointer in `r3`. The export prints no argument list for the indirect call;
/// the receiver is `// inferred:` from the load sequence and is the only value
/// live in `r3`.
///
/// # Confidence
/// medium - both offsets and the constant `1` are exact, but the callee's
/// argument list is not printed by the export, so the receiver is inferred.
pub unsafe fn dispatch_owner_slot_80c38230(param_1: usize) -> u32 {
    // observed: `(**(code **)(*(int *)(param_1 + 0x394) + 0x10))();`
    let owner = platform::read_u32(param_1 + 0x394) as usize;
    let slot = platform::read_u32(owner + 0x10) as usize;
    // observed: `lwzu r12,0x394(r3)` leaves r3 = param_1 + 0x394 (the object
    // whose vtable `owner` is) for the call.
    platform::call1(slot, (param_1 + 0x394) as u32);
    // observed: `return 1;`
    1
}

/// Copies four floats into `+0x164..+0x170`, then binds three descriptors.
///
/// `// observed:` the four words at `0x80C6632C..0x80C66338` are loaded and
/// stored to `+0x164/+0x168/+0x16C/+0x170`; the function then sets
/// `r3 = this + 0x1EC`, keeps `r4 = this`, loads `r5 = 0x80C584D0`,
/// `r6 = 0x80C584C0`, `r7 = 0x80C584E8` and tail-branches to `0x8006D090`.
/// The `main.dol` export of `0x8006D090` stores its third, fourth and fifth
/// arguments at `+0x08/+0x0C/+0x10` of its first argument, so the three words
/// are bound into the record at `+0x1EC`.
///
/// # Original
/// - Ghidra: `FUN_80c389b0` at `0x80C389B0` (72 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c389b0_FUN_80c389b0.c`
///
/// # Arguments
/// * `this` - owner actor; `+0x164..+0x170` and `+0x1EC` are written.
///
/// # Returns
/// Nothing. The tail branch leaves the callee's `r3` in place.
///
/// # Side effects
/// Four float stores, then
/// `0x8006D090(this + 0x1EC, this, 0x80C584D0, 0x80C584C0, 0x80C584E8)`,
/// which also links the record back to `this` through `+0x14..+0x1C`.
///
/// # Safety
/// `this + 0x164..+0x174` and the `+0x1EC` record must be writable, and `this`
/// must be a live actor with the class pointer at `+0x60`.
///
/// # Confidence
/// high - every instruction of the 72-byte slab decodes, and the five-argument
/// callee signature is printed by the `main.dol` export.
pub unsafe fn copy_floats_and_bind_80c389b0(this: usize) {
    // observed: r8 = 0x80C662B0; lfs 0x7C/0x80/0x84/0x88(r8), then four stfs
    // to this+0x164/+0x168/+0x16C/+0x170.
    platform::write_f32(this + DActor::OFFSET_CC + 0x1c, platform::read_f32(crate::platform::rel(0x80C6_632C)));
    platform::write_f32(this + DActor::OFFSET_CC + 0x20, platform::read_f32(crate::platform::rel(0x80C6_6330)));
    platform::write_f32(this + DActor::OFFSET_CC + 0x24, platform::read_f32(crate::platform::rel(0x80C6_6334)));
    platform::write_f32(this + DActor::OFFSET_CC + 0x28, platform::read_f32(crate::platform::rel(0x80C6_6338)));

    // observed: addi r3,r3,0x1EC; b 0x8006D090 with r4 = this and
    // r5/r6/r7 = 0x80C584D0/0x80C584C0/0x80C584E8 (r7 base 0x80C584C0).
    platform::call5(
        0x8006_D090,
        (this + DActor::OFFSET_BC) as u32,
        this as u32,
        crate::platform::rel(0x80C5_84D0),
        crate::platform::rel(0x80C5_84C0),
        crate::platform::rel(0x80C5_84E8),
    );
}

/// Copies four floats into `+0x164..+0x170`, then binds three descriptors.
///
/// Byte-for-byte sibling of [`copy_floats_and_bind_80c389b0`] with the next four floats of the
/// same table (`0x80C6633C..0x80C66348`) and the next three descriptors of the
/// same block: `r5 = 0x80C58500`, `r6 = 0x80C584F4`, `r7 = 0x80C58510`.
///
/// # Original
/// - Ghidra: `FUN_80c38a00` at `0x80C38A00` (72 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c38a00_FUN_80c38a00.c`
///
/// # Arguments
/// * `this` - owner actor; `+0x164..+0x170` and `+0x1EC` are written.
///
/// # Returns
/// Nothing. The tail branch leaves the callee's `r3` in place.
///
/// # Side effects
/// Four float stores, then
/// `0x8006D090(this + 0x1EC, this, 0x80C58500, 0x80C584F4, 0x80C58510)`.
///
/// # Safety
/// Same requirements as [`copy_floats_and_bind_80c389b0`].
///
/// # Confidence
/// high - the raw text is the same instruction sequence as `0x80C389B0` with
/// different `lfs` offsets and descriptor addresses, all decoded literally.
pub unsafe fn copy_floats_and_bind_80c38a00(this: usize) {
    // observed: r8 = 0x80C662B0; lfs 0x8C/0x90/0x94/0x98(r8).
    platform::write_f32(this + DActor::OFFSET_CC + 0x1c, platform::read_f32(crate::platform::rel(0x80C6_633C)));
    platform::write_f32(this + DActor::OFFSET_CC + 0x20, platform::read_f32(crate::platform::rel(0x80C6_6340)));
    platform::write_f32(this + DActor::OFFSET_CC + 0x24, platform::read_f32(crate::platform::rel(0x80C6_6344)));
    platform::write_f32(this + DActor::OFFSET_CC + 0x28, platform::read_f32(crate::platform::rel(0x80C6_6348)));

    // observed: r7 base 0x80C584C0 (0x80C60000 - 0x7B40);
    // r5 = base+0x40, r6 = base+0x34, r7 = base+0x50.
    platform::call5(
        0x8006_D090,
        (this + DActor::OFFSET_BC) as u32,
        this as u32,
        crate::platform::rel(0x80C5_8500),
        crate::platform::rel(0x80C5_84F4),
        crate::platform::rel(0x80C5_8510),
    );
}
