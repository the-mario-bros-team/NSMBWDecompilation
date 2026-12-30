//! `daJrClownForPlayer_c`: 37 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Rec806a4410Target, Rec806a44a0Sub, Rec806a44a0Target, Rec806a5ee0Object, RecDaJrClownForPlayerPlayerEnterOther, RecDaJrClownForPlayerRider, RecJrClownForPlayerSlot3b4};
use crate::game::layouts::{DActor, DBaseActor, DEn, DaJrClownForPlayer};
use crate::bosses::boss::actor_method;
use crate::game::bases::*;


/// Initialises a `0xFD0`-byte object in place and installs `0x807F2868`.
///
/// # Original
/// `FUN_806A2E00`, `0x806a2e00`, 116 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a2e00_FUN_806a2e00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - writable object storage allocated by [`da_jr_clown_for_player_c_class_init`].
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls the actor base constructor `0x800A2D20`; writes the vtable
/// `0x807F2868` at `+0x60`; initialises `0x8007F7A0` at `+0xD78` and
/// `0x802D7AA0` at `+0xEAC`; then writes the interface vtable `0x807F2C20`
/// at `+0xFC0` and the self-pointer at `+0xFC4`.
///
/// # Safety
/// `actor` must point to a whole writable object and the helper
/// constructors must be initialised.
///
/// # Confidence
/// high - every store and both helper calls are explicit; the class name is
/// `// unknown:`.
pub unsafe fn da_jr_clown_for_player_construct(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800A2D20.
    abi_call1!(0x800A_2D20, actor);
    platform::write_u32(actor + DaJrClownForPlayer::OFFSET_VPTR, crate::platform::rel(0x807F_2868));
    abi_call1!(0x8007_F7A0, actor + DaJrClownForPlayer::OFFSET_BG_COLLISION);
    abi_call1!(0x802D_7AA0, actor + DaJrClownForPlayer::OFFSET_EFFECT);
    DaJrClownForPlayer::at(actor).set_effect(crate::platform::rel(0x807E_2740));
    DaJrClownForPlayer::at(actor).set_unk_fc0(crate::platform::rel(0x807F_2C20));
    DaJrClownForPlayer::at(actor).set_unk_fc4(actor as u32);
    actor
}

/// Destroys the rider actor and optionally releases its storage.
///
/// # Original
/// - Ghidra: `FUN_806a2ec0` at `0x806A2EC0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a2ec0_FUN_806a2ec0.c`
///
/// # Arguments
/// * `this` - object to tear down, or zero.
/// * `free` - positive when the caller owns the storage and expects
///   `0x80162920` to release it.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Releases the `0x802D7AA0` block at `+0xEAC`, the `0x8007F7A0` timer at
/// `+0xD78`, and the actor base through `0x800A2F40`.
///
/// # Safety
/// `this` must be zero or a live object of the class built by
/// [`da_jr_clown_for_player_construct`].
///
/// # Confidence
/// high - the three releases, the free guard and the return are explicit.
pub unsafe fn da_jr_clown_for_player_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        if (this as u32).wrapping_add(0xEAC) != 0 {
            abi_call2!(0x802D_7B20, this + DaJrClownForPlayer::OFFSET_EFFECT, 0);
        }
        abi_call2!(
            0x8007_F810,
            this + DaJrClownForPlayer::OFFSET_BG_COLLISION,
            0xFFFF_FFFF
        );
        abi_call2!(0x800A_2F40, this, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Starts the rider actor: seeds the saved position, motion record, timer
/// callback and mode flags.
///
/// # Original
/// - Ghidra: `FUN_806a3100` at `0x806A3100` (572 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3100_FUN_806a3100.c`
///
/// # Arguments
/// * `this` - live `0xFD0`-byte rider actor.
///
/// # Returns
/// `1`, the C's constant.
///
/// # Side effects
/// Copies the position to `+0x750`, sets the three facing words to `1.0`,
/// publishes the radius through the `+0x314` virtual into `0x807F2764` and
/// `0x807F2768`, rebuilds the animation state at `+0x148`, registers
/// [`handle_player_contact_806a2ca0`] as the `0x8007FB80` frame callback over `+0xD78`, fills the
/// fixed-point motion record `+0xD54..+0xD74` (with `0x8006D090`), clears the
/// `+0xE8C..+0xEA8` flags, dispatches the `+0x330` virtual and points `+0x200`
/// at the actor's own position.
///
/// # Safety
/// `this` must be live and its `+0x60` vtable must provide `+0x314` and
/// `+0x330`; the sound/animation and collision helpers must be initialised.
///
/// # Confidence
/// medium - every store and call is literal; `0x800A3430` is printed with no
/// arguments, so whether it receives `this` is `// unknown:`.
pub unsafe fn init_player_clown_car_806a3100(this: usize) -> u32 {
    // unknown: 0x800A3430 takes no visible arguments in the export; it is a
    // base-class start-up hook and may read `this` from r3.
    platform::call1(0x800A_3430, this as u32);

    DaJrClownForPlayer::at(this).set_center_x(f32::from_bits(DBaseActor::at(this as usize).pos().x().to_bits()));
    DaJrClownForPlayer::at(this).set_unk_754(DBaseActor::at(this as usize).pos().y().to_bits());
    DaJrClownForPlayer::at(this).set_unk_758(DBaseActor::at(this as usize).pos().z().to_bits());

    let unit = platform::read_u32(crate::platform::rel(0x807C_A2E4)); // 1.0f
    DBaseActor::at(this as usize).scale().set_x(f32::from_bits(unit));
    DBaseActor::at(this as usize).scale().set_y(f32::from_bits(unit));
    DBaseActor::at(this as usize).scale().set_z(f32::from_bits(unit));

    let radius = actor_method0_f32(this, 0x314);
    platform::write_u32(crate::platform::rel(0x807F_2764), radius.to_bits());
    let radius_again = actor_method0_f32(this, 0x314);
    platform::write_u32(crate::platform::rel(0x807F_2768), radius_again.to_bits());

    abi_call3!(0x8008_C3E0, this + DActor::OFFSET_CC, this, crate::platform::rel(0x807F_275Cu32));
    DActor::at(this as usize).cc().set_unk_9e(1);
    DActor::at(this as usize).cc().set_unk_a0(DActor::at(this as usize).layer());
    abi_call1!(0x8008_C330, this + DActor::OFFSET_CC);

    let rate = actor_method0_f32(this, 0x314);
    call_f32x3_u32x7(
        0x8007_FB80,
        0.0,
        0.0,
        rate * platform::read_f32(crate::platform::rel(0x807C_A370)),
        (this + DaJrClownForPlayer::OFFSET_BG_COLLISION) as u32,
        this as u32,
        crate::platform::rel(0x806A_2CA0),
        0,
        0,
        1,
        DActor::at(this as usize).layer() as u32,
    );
    abi_call1!(0x8007_F900, this + DaJrClownForPlayer::OFFSET_BG_COLLISION);

    DaJrClownForPlayer::at(this).set_unk_d54(0);
    DaJrClownForPlayer::at(this).set_unk_d58(0xFFFF_FFF0);

    let first = actor_method0_f32(this, 0x314);
    DaJrClownForPlayer::at(this).set_unk_d60(0);
    DaJrClownForPlayer::at(this).set_unk_d64(0);
    DaJrClownForPlayer::at(this).set_unk_d5c((first as i32).wrapping_shl(12) as u32);

    let third = actor_method0_f32(this, 0x314);
    DaJrClownForPlayer::at(this).set_unk_d6c(0);
    let offset = platform::read_f32(crate::platform::rel(0x807C_A37C)) + third; // 2.0f + radius
    DaJrClownForPlayer::at(this).set_unk_d68((offset as i32)
            .wrapping_mul(-0x1000)
            .wrapping_add(0x1000) as u32);

    let last = actor_method0_f32(this, 0x314);
    DaJrClownForPlayer::at(this).set_unk_d74(0);
    DaJrClownForPlayer::at(this).set_unk_d70((last as i32).wrapping_shl(12) as u32);

    abi_call5!(
        0x8006_D090,
        this + DActor::OFFSET_BC,
        this,
        this + DaJrClownForPlayer::OFFSET_UNK_D60,
        this + DaJrClownForPlayer::OFFSET_UNK_D54,
        this + DaJrClownForPlayer::OFFSET_UNK_D6C
    );

    DaJrClownForPlayer::at(this).set_unk_d49(1);
    DaJrClownForPlayer::at(this).set_unk_d4a(0);
    DaJrClownForPlayer::at(this).set_unk_d4c(0);
    DaJrClownForPlayer::at(this).set_unk_e94(1);
    DaJrClownForPlayer::at(this).set_unk_e8c(0);
    DaJrClownForPlayer::at(this).set_unk_e95(0);
    DaJrClownForPlayer::at(this).set_unk_e98(0);
    DaJrClownForPlayer::at(this).set_unk_e9c(0);
    DaJrClownForPlayer::at(this).set_unk_ea0(0);
    DaJrClownForPlayer::at(this).set_unk_ea4(DBaseActor::at(this as usize).pos().y().to_bits());
    DaJrClownForPlayer::at(this).set_unk_ea8(1);
    DBaseActor::at(this as usize).angle().set_y((0) as i16);
    actor_method0(this, 0x330);
    DActor::at(this as usize).bc().set_unk_14((this + DBaseActor::OFFSET_POS) as u32);
    1
}

/// Plays the rider's hit reaction when an attacking player touches it.
///
/// # Original
/// - Ghidra: `FUN_806a33e0` at `0x806A33E0` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a33e0_FUN_806a33e0.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted actor `+0x738`.
/// * `mode` - event kind; only `2` is handled specially.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For mode `2`: when the interface tag `0x8082BA88` matches and the mounted
/// actor does not already contain `this`, plays sound `0x2A7` with the mounted
/// actor's character byte and switches `this` to state `0x8082BA08`.
/// Always forwards the event to `0x80095480`.
///
/// # Safety
/// `this` must be live, `+0x394` a valid interface object and `+0x738` zero or
/// a live mounted actor.
///
/// # Confidence
/// medium - the guards, calls and string constants are literal; the roles of
/// `0x80056CF0`-family queries and `0x8082BA88`/`0x8082BA08` are `// inferred:`
/// state descriptors.
pub unsafe fn da_jr_clown_for_player_post_execute(this: usize, mode: u32) {
    if mode == 2 {
        let interface = vmethod0(this + DaJrClownForPlayer::OFFSET_UNK_394, 0x28) as usize;
        if vmethod1(interface, 0x18, crate::platform::rel(0x8082_BA88)) != 0 {
            let rider = DaJrClownForPlayer::at(this).rider() as usize;
            if rider != 0 {
                let contains = ptr_at(ptr_at(rider + 0x60) + 0x3B4);
                if abi_call2!(contains, rider, this) == 0 {
                    // observed: the character byte is read from the mounted
                    // actor's own name/type virtual.
                    let code = platform::read_u8(actor_method0(rider, 0x6C) as usize) as i8 as i32 as u32;
                    let voice = abi_call1!(0x8006_9530, code as u32);
                    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
                    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
                    abi_call4!(
                        0x8019_8C30,
                        platform::read_u32(0x8042_9D60),
                        0x2A7,
                        sample.as_mut_ptr() as u32,
                        voice
                    );
                    let switch = actor_method(this, 0xD4);
                    abi_call2!(switch, this, crate::platform::rel(0x8082_BA08u32));
                }
            }
        }
    }
    abi_call2!(0x8009_5480, this, mode);
}

/// Copies the per-character radius and heading of a rider slot.
///
/// # Original
/// - Ghidra: `FUN_806a3570` at `0x806A3570` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3570_FUN_806a3570.c`
///
/// # Arguments
/// * `this` - live rider actor.
/// * `slot` - character index into the main.dol table at `0x8042C1A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Switches to state `0x80357E9C`, writes `character * 0x2000` to `+0xD4C` and
/// `character * 2.0` to `+0xE8`.
///
/// # Safety
/// `slot` must index the character table; `this` must be live.
///
/// # Confidence
/// high - the table read, both stores and the state descriptor are literal.
pub unsafe fn set_angle_and_speed_by_direction_806a3570(this: usize, slot: u32) {
    let switch = actor_method(this, 0xD4);
    abi_call2!(switch, this, 0x8035_7E9C);

    // observed: the table entry is a signed byte, scaled through the 2^52
    // conversion constant before the float store.
    let character = platform::read_u8(0x8042_C1A0 + slot as usize) as i8;
    DaJrClownForPlayer::at(this).set_unk_d4c((character as i32).wrapping_shl(13) as u16);
    DBaseActor::at(this as usize).speed().set_x(character as f32 * platform::read_f32(crate::platform::rel(0x807C_A2FC))); // 2.0f
}

/// Mounts an actor on the rider's back and plays the `getin` sequence.
///
/// # Original
/// - Ghidra: `FUN_806a3700` at `0x806A3700` (608 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3700_FUN_806a3700.c`
///
/// # Arguments
/// * `this` - live rider actor; the mount flag is `+0xE94` and the mounted
///   pointer is `+0x738`.
/// * `other` - the actor to mount; its variant word `+0x14D4` selects one of
///   four `Wm_jr_*stepon` effects.
///
/// # Returns
/// `1` when the mount ran, `0` when `this` was already mounted (`+0xE94`
/// clear).
///
/// # Side effects
/// Binds the `getin` animation at `+0x584` to the model `+0x544`, plays effect
/// `0x8016C890` with position `(+0xAC, +0xB0, 5500.0)`, queues sounds `0x59F`,
/// `0x2A6` and `0x5B4` (the first two with the mounted actor's character
/// byte), starts animation `2` on the mounted actor, clears the
/// `+0xE95..+0xEA0` counters and calls `0x800D8BB0`.
///
/// # Safety
/// Both actors must be live; `+0x14D4` must index the four-entry name table.
///
/// # Confidence
/// medium - the export begins with the `0x802DCD74` save thunk, which hides
/// both arguments; `this`/`other` are restored from the field roles
/// (`+0x738` receives the second pointer), and every remaining call and store
/// is literal.
pub unsafe fn da_jr_clown_for_player_player_enter(this: usize, other: usize) -> u32 {
    // observed: 0x802DCD74 is the register-save thunk; it returns the two
    // caller-saved pointers in r3 (this) and r4 (other).
    if DaJrClownForPlayer::at(this).unk_e94() == 0 {
        return 0;
    }

    DaJrClownForPlayer::at(this).set_rider(other as u32);
    let attach = ptr_at((RecDaJrClownForPlayerPlayerEnterOther::at(other).unk_60() as usize) + vslot::DA_PL_BASE_SET_RIDE_JR_CROWN);
    abi_call2!(attach, other, this);
    let rider = DaJrClownForPlayer::at(this).rider() as usize;
    DaJrClownForPlayer::at(this).set_unk_d4a(RecDaJrClownForPlayerRider::at(rider).unk_102());

    let switch = actor_method(this, 0xD4);
    abi_call2!(switch, this, 0x8035_7E5C);

    let variant = actor_method(this, 0x3B4);
    abi_call2!(
        variant,
        this,
        RecDaJrClownForPlayerPlayerEnterOther::at(other).unk_14d4()
    );
    DaJrClownForPlayer::at(this).set_unk_e94(0);

    let mut animation = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, this + DaJrClownForPlayer::OFFSET_RES_FILE, crate::platform::rel(0x807F_27E8u32))]);
    abi_call4!(
        0x8016_51F0,
        this + DaJrClownForPlayer::OFFSET_CHR_ANIM,
        this + DaJrClownForPlayer::OFFSET_UNK_544,
        animation.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(0x8016_9F80, 0.0, (this + DaJrClownForPlayer::OFFSET_UNK_544) as u32, (this + DaJrClownForPlayer::OFFSET_CHR_ANIM) as u32);
    call_f32_u32(0x8016_80E0, 1.0, (this + DaJrClownForPlayer::OFFSET_CHR_ANIM) as u32);

    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this as usize).pos().x(),
        DBaseActor::at(this as usize).pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_A3D8)), // 5500.0f
    ]);
    // observed: four string pointers at 0x807CA3C8..0x807CA3D4, selected by
    // the mounted actor's variant word.
    let effect = platform::read_u32(crate::platform::rel(0x807C_A3C8) + RecDaJrClownForPlayerPlayerEnterOther::at(other).unk_14d4() as usize * 4);
    abi_call5!(
        0x8016_C890,
        effect,
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_7F00,
        platform::read_u32(0x8042_9D5C),
        0x59F,
        sample.as_mut_ptr() as u32,
        0
    );

    let code = platform::read_u8(actor_method0(rider, 0x6C) as usize) as i8 as i32 as u32;
    let voice = abi_call1!(0x8006_9530, code as u32);
    let mut sample2 = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample2.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x2A6,
        sample2.as_mut_ptr() as u32,
        voice
    );

    let mut sample3 = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample3.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x5B4,
        sample3.as_mut_ptr() as u32,
        0
    );

    DaJrClownForPlayer::at(this).set_unk_e95(0);
    DaJrClownForPlayer::at(this).set_unk_e98(0);
    DaJrClownForPlayer::at(this).set_unk_e9c(0);
    DaJrClownForPlayer::at(this).set_unk_ea0(0);

    let start = platform::read_u8(actor_method0(rider, 0x6C) as usize);
    abi_call2!(0x800B_3600, start as u32, 2);
    let effect_code = platform::read_u8(actor_method0(rider, 0x6C) as usize);
    abi_call5!(
        0x800D_8BB0,
        platform::read_u32(0x8042_A008),
        effect_code as u32,
        7,
        0,
        0
    );
    1
}

/// Dismounts the mounted actor after switching `this` to state `0x80357E9C`.
///
/// # Original
/// - Ghidra: `FUN_806a3960` at `0x806A3960` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3960_FUN_806a3960.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`.
/// * `other` - forwarded to [`da_jr_clown_for_player_player_enter`] after the detach.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the two speed words `+0x114`/`+0x11C`, stops animation `2` on the
/// mounted actor (`0x800B3750`, `0x3C` ticks), queues sound `0x2A7`, clears
/// `+0x738`, sets the mount flag `+0xE94`, and re-runs [`da_jr_clown_for_player_player_enter`].
///
/// # Safety
/// `this` must be live and `+0x738` must hold a live mounted actor.
///
/// # Confidence
/// high - every store, sound id and call is literal; only the animation role
/// of `0x800B3750` is `// inferred:`.
pub unsafe fn dismount_rider_806a3960(this: usize, other: usize) {
    DBaseActor::at(this as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A390))));
    DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A390))));

    let rider = DaJrClownForPlayer::at(this).rider() as usize;
    let code = platform::read_u8(actor_method0(rider, 0x6C) as usize) as i8 as i32 as u32;
    abi_call3!(0x800B_3750, code as u32, 2, 0x3C);

    let rider = DaJrClownForPlayer::at(this).rider() as usize;
    let code = platform::read_u8(actor_method0(rider, 0x6C) as usize) as i8 as i32 as u32;
    let voice = abi_call1!(0x8006_9530, code as u32);
    let sound = platform::read_u32(0x8042_9D60);
    let sample = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        sound,
        0x2A7,
        sample.as_mut_ptr() as u32,
        voice
    );

    DaJrClownForPlayer::at(this).set_rider(0);
    DaJrClownForPlayer::at(this).set_unk_e94(1);
    platform::in_frame(crate::platform::rel(0x806A_3700u32), || da_jr_clown_for_player_player_enter(this, other));
}

/// Rebuilds the mounted actor's orientation matrix from the rider's facing.
///
/// # Original
/// - Ghidra: `FUN_806a3a50` at `0x806A3A50` (392 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3a50_FUN_806a3a50.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`, matrix `+0xE5C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the runtime basis block `0x80424594..0x804245B4`, asks `0x800A42B0`
/// for a matrix in the `0x3C`-byte slot at `r1+0x50`, normalises its second
/// column (words 1, 5 and 9) with `0x80170980`, offsets it by half of the
/// `0x80424594` vector, normalises again, writes nine words at
/// `+0xE5C..+0xE84` and hands the block to the mounted actor's `+0x3B8`
/// virtual.
///
/// # Safety
/// `this` must be live with a mounted actor; `0x800A42B0` must fill at least
/// the ten words it is read back for (the frame leaves `0x3C` bytes at
/// `r1+0x50`).
///
/// # Confidence
/// medium - every load, product and store is literal; the `0x80424594` block
/// is main.dol BSS, so its values are runtime-set and only the offset/basis
/// split is `// inferred:`.
pub unsafe fn rebuild_mounted_orientation_806a3a50(this: usize) {
    let basis = [
        platform::read_f32(0x8042_45AC),
        platform::read_f32(0x8042_45B0),
        platform::read_f32(0x8042_45B4),
    ];

    // 64-byte matrix (`auStack_40`); the three used lanes sit at word 1, 5
    // and 9 of the buffer (`lfs` at `r1+0x54`, `r1+0x64`, `r1+0x74` off the
    // `r1+0x50` buffer at `0x806A3A90..0x806A3A9C`).
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 16]);
    abi_call2!(0x800A_42B0, matrix.as_mut_ptr() as u32, this);
    let mut axis = crate::platform::GuestLocal::new( [
        f32::from_bits(matrix[1]),
        f32::from_bits(matrix[5]),
        f32::from_bits(matrix[9]),
    ]);

    // unknown: 0x80170980 normalises a three-float vector in place.
    abi_call1!(0x8017_0980, axis.as_mut_ptr() as u32);
    let half = platform::read_f32(crate::platform::rel(0x807C_A3DC)); // 0.5f
    axis[0] += platform::read_f32(0x8042_4594) * half;
    axis[1] += platform::read_f32(0x8042_4598) * half;
    axis[2] += platform::read_f32(0x8042_459C) * half;
    abi_call1!(0x8017_0980, axis.as_mut_ptr() as u32);

    DaJrClownForPlayer::at(this).set_cross_z(axis[0] * basis[1] - axis[1] * basis[0]);
    DaJrClownForPlayer::at(this).set_cross_x(axis[1] * basis[2] - axis[2] * basis[1]);
    DaJrClownForPlayer::at(this).set_cross_y(axis[2] * basis[0] - axis[0] * basis[2]);
    DaJrClownForPlayer::at(this).set_axis_x(axis[0]);
    DaJrClownForPlayer::at(this).set_axis_y(axis[1]);
    DaJrClownForPlayer::at(this).set_axis_z(axis[2]);
    DaJrClownForPlayer::at(this).set_basis_x(basis[0]);
    DaJrClownForPlayer::at(this).set_basis_y(basis[1]);
    DaJrClownForPlayer::at(this).set_basis_z(basis[2]);

    let rider = DaJrClownForPlayer::at(this).rider() as usize;
    let accept = ptr_at(ptr_at(rider + 0x60) + 0x3B8);
    abi_call2!(accept, rider, this + DaJrClownForPlayer::OFFSET_CROSS_X);
}

/// Keeps the rider within 224 units of its saved start position.
///
/// # Original
/// - Ghidra: `FUN_806a3be0` at `0x806A3BE0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3be0_FUN_806a3be0.c`
///
/// # Arguments
/// * `this` - live rider actor; saved start `+0x750`, current x `+0xAC`, speed
///   `+0xE8`, radius from the `+0x314` virtual.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the position leaves the `+/-224` band, clamps `+0xAC` back to the near
/// edge and sets the speed `+0xE8` to `-0.5`.
///
/// # Safety
/// `this` must be live and its vtable must provide `+0x314`.
///
/// # Confidence
/// high - the two-sided test, the `224.0` band, the `-0.5` speed and all three
/// virtual calls are literal.
pub unsafe fn clamp_x_to_center_range_806a3be0(this: usize) {
    let radius = platform::read_f32(crate::platform::rel(0x807C_A3E0)); // 224.0f
    let high = DaJrClownForPlayer::at(this).center_x() + radius;
    let low = DaJrClownForPlayer::at(this).center_x() - radius;
    let body = DBaseActor::at(this);
    let first = actor_method0_f32(this, 0x314);
    if body.pos().x() < low + first {
        let inset = actor_method0_f32(this, 0x314);
        body.speed().set_x(platform::read_f32(crate::platform::rel(0x807C_A3DC)));
        body.pos().set_x(low + inset);
    } else {
        let second = actor_method0_f32(this, 0x314);
        if high - second < body.pos().x() {
            let inset = actor_method0_f32(this, 0x314);
            body.speed().set_x(platform::read_f32(crate::platform::rel(0x807C_A3E4)));
            body.pos().set_x(high - inset);
        }
    }
}

/// Stops the mounted actor's animation and pushes it downwards.
///
/// # Original
/// - Ghidra: `FUN_806a3cd0` at `0x806A3CD0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3cd0_FUN_806a3cd0.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When mounted: calls the mounted actor's `+0x3FC` virtual with
/// `(6.0, 0.0, actor, 0, 2, 0)` and stops its animation `2` for `0x3C` ticks.
///
/// # Safety
/// `this` must be live and `+0x738` zero or a live mounted actor.
///
/// # Confidence
/// high - the null guard, the mixed float/int argument list and the animation
/// call are literal.
pub unsafe fn push_rider_down_806a3cd0(this: usize) {
    let rider = DaJrClownForPlayer::at(this).rider() as usize;
    if rider == 0 {
        return;
    }
    let push = ptr_at(ptr_at(rider + 0x60) + 0x3FC);
    call_f32x2_u32x4(push, 6.0, 0.0, rider as u32, 0, 2, 0);
    let code = platform::read_u8(actor_method0(rider, 0x6C) as usize) as i8 as i32 as u32;
    abi_call3!(0x800B_3750, code as u32, 2, 0x3C);
}

/// Reports whether the rider may be knocked off: it is mounted, not already
/// jumping, has been ridden and has waited at least `0x5B` ticks.
///
/// # Original
/// - Ghidra: `FUN_806a3d60` at `0x806A3D60` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3d60_FUN_806a3d60.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`, flags
///   `+0xE95`/`+0xE98`.
///
/// # Returns
/// `1` when all four conditions hold, else `0`.
///
/// # Safety
/// `this` must be live and its vtable must provide `+0x2D4`.
///
/// # Confidence
/// high - the four guard terms and the `0x5B` threshold are literal.
pub unsafe fn check_rider_and_timer_ready_806a3d60(this: usize) -> u32 {
    if DaJrClownForPlayer::at(this).rider() == 0
        || actor_method0(this, 0x2D4) != 0
        || DaJrClownForPlayer::at(this).unk_e95() == 0
        || (DaJrClownForPlayer::at(this).unk_e98() as i32) < 0x5B
    {
        0
    } else {
        1
    }
}

/// Reports whether the rider has been mounted for more than one counter tick.
///
/// # Original
/// - Ghidra: `FUN_806a3dd0` at `0x806A3DD0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a3dd0_FUN_806a3dd0.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`, counter `+0xEA0`.
///
/// # Returns
/// `1` when mounted and the counter is greater than one, else `0`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both loads and the comparison are literal.
pub unsafe fn check_rider_mounted_count_806a3dd0(this: usize) -> u32 {
    if DaJrClownForPlayer::at(this).rider() != 0 && (DaJrClownForPlayer::at(this).unk_ea0() as i32) > 1 {
        1
    } else {
        0
    }
}

/// Rebuilds the `ply_change` animation with a caller-chosen playback rate.
///
/// # Original
/// - Ghidra: `FUN_806a4030` at `0x806A4030` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a4030_FUN_806a4030.c`
///
/// # Arguments
/// * `this` - live rider actor; model `+0x540`, transform `+0x544`.
/// * `mode` - rate selector: `0` -> `1.0`, `1` -> `2.0`, `2` -> `4.0`,
///   `3` -> `3.0`, anything else -> `0.0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks up the `ply_change` pane, binds it at `+0x5E8`/`+0x5EC`, sets the
/// playback rate and clears the start frame.
///
/// # Safety
/// `this` must be live and the layout at `+0x540` must be loaded.
///
/// # Confidence
/// high - the four rate constants and both animation writes are literal.
pub unsafe fn da_jr_clown_for_player_set_player_emblem(this: usize, mode: i32) {
    let mut animation = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A200, this + DaJrClownForPlayer::OFFSET_RES_FILE, crate::platform::rel(0x807F_27F0u32))]);
    DaJrClownForPlayer::at(this).set_unk_5e8(animation[0]);
    abi_call5!(
        0x8016_6BD0,
        this + DaJrClownForPlayer::OFFSET_TEX_PAT_ANIM,
        this + DaJrClownForPlayer::OFFSET_UNK_544,
        animation.as_mut_ptr() as u32,
        0,
        1
    );

    let rate = match mode {
        0 => 1.0,
        1 => 2.0,
        2 => 4.0,
        3 => 3.0,
        _ => 0.0,
    };
    call_f32_u32x2(0x8016_6EF0, rate, (this + DaJrClownForPlayer::OFFSET_TEX_PAT_ANIM) as u32, 0);
    call_f32_u32x2(0x8016_6F10, 0.0, (this + DaJrClownForPlayer::OFFSET_TEX_PAT_ANIM) as u32, 0);
}

/// Scans the profile-`299`, `0x129` and `0xD` actor lists for anything the
/// rider overlaps.
///
/// # Original
/// - Ghidra: `FUN_806a4110` at `0x806A4110` (420 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a4110_FUN_806a4110.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`, facing `+0xE8`.
///
/// # Returns
/// `1` as soon as any candidate overlaps the rider box, else `0`.
///
/// # Side effects
/// Walks three `0x80162D50` actor chains. The first two compare each actor's
/// position raised by its own `+0x314` radius; the third (`0xD`) compares raw
/// positions and skips the mounted actor.
///
/// # Safety
/// The actor lists must be initialised; each candidate must be live.
///
/// # Confidence
/// medium - the three list ids, the radius adjustment and the box call are
/// literal; the profile ids are `// inferred:` to be the player/actor classes.
pub unsafe fn scan_overlap_actor_lists_806a4110(this: usize) -> u32 {
    let mut actor = abi_call2!(0x8016_2D50, 299, 0) as usize;
    while actor != 0 {
        if actor != this {
            // observed 0x806A4144..0x806A416C: the position is copied before the call.
            let (x, y, z) = (
                DBaseActor::at(actor).pos().x(),
                DBaseActor::at(actor).pos().y(),
                DBaseActor::at(actor).pos().z(),
            );
            let radius = actor_method0_f32(actor, 0x314);
            let point = crate::platform::GuestLocal::new( [x, y - radius, z]);
            if test_point_overlap_box_806a42c0(this, point.as_ptr() as usize, actor + DBaseActor::OFFSET_SPEED) != 0 {
                return 1;
            }
        }
        actor = abi_call2!(0x8016_2D50, 299, actor) as usize;
    }

    let special = abi_call2!(0x8016_2D50, 0x129, 0) as usize;
    if special != 0 {
        // observed 0x806A41CC..0x806A41F0: the position is copied before the call.
        let (x, y, z) = (
            DBaseActor::at(special).pos().x(),
            DBaseActor::at(special).pos().y(),
            DBaseActor::at(special).pos().z(),
        );
        let radius = actor_method0_f32(special, 0x314);
        let point = crate::platform::GuestLocal::new( [x, y - radius, z]);
        if test_point_overlap_box_806a42c0(this, point.as_ptr() as usize, special + DBaseActor::OFFSET_SPEED) != 0 {
            return 1;
        }
    }

    let mut other = abi_call2!(0x8016_2D50, 0xD, 0) as usize;
    loop {
        if other == 0 {
            return 0;
        }
        if other != DaJrClownForPlayer::at(this).rider() as usize {
            let point = crate::platform::GuestLocal::new( [
                DBaseActor::at(other).pos().x(),
                DBaseActor::at(other).pos().y(),
                DBaseActor::at(other).pos().z(),
            ]);
            if test_point_overlap_box_806a42c0(this, point.as_ptr() as usize, other + DBaseActor::OFFSET_SPEED) != 0 {
                return 1;
            }
        }
        other = abi_call2!(0x8016_2D50, 0xD, other) as usize;
    }
}

/// Tests a world point against the rider's overlap box.
///
/// # Original
/// - Ghidra: `FUN_806a42c0` at `0x806A42C0` (328 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a42c0_FUN_806a42c0.c`
///
/// # Arguments
/// * `this` - live rider actor; centre `+0xAC`/`+0xB0`, facing `+0xE8`/`+0xEC`.
/// * `point` - three `f32` at `x`, `y`, `z`; only `x`/`y` are tested.
/// * `angles` - two `f32` at `x`, `y`; the facing vector of the candidate.
///
/// # Returns
/// `1` when the point falls inside the box, else `0`.
///
/// # Side effects
/// None; reads only.
///
/// # Safety
/// `point` and `angles` must be readable for 12 and 8 bytes.
///
/// # Confidence
/// high - the four half-extent tests, the `20.0` slope scale, the `36.0`
/// height and the `24.0` width are literal.
pub unsafe fn test_point_overlap_box_806a42c0(this: usize, point: usize, angles: usize) -> u32 {
    let scale = platform::read_f32(crate::platform::rel(0x807C_A348)); // 20.0f
    let dy = DBaseActor::at(this as usize).speed().y() - platform::read_f32(angles + 4);
    let dx = DBaseActor::at(this as usize).speed().x() - platform::read_f32(angles);

    // observed: each term is the signed part of the slope offset, clamped to
    // zero on the other side so it only grows the box.
    let low_y = (dy * scale).min(0.0);
    let high_y = (dy * scale).max(0.0);
    let low_x = (dx * scale).min(0.0);
    let high_x = (dx * scale).max(0.0);

    let y = platform::read_f32(point + 4);
    let x = platform::read_f32(point);
    let base_y = DBaseActor::at(this as usize).pos().y();
    let base_x = DBaseActor::at(this as usize).pos().x();
    let edge = platform::read_f32(crate::platform::rel(0x807C_A344)) * platform::read_f32(crate::platform::rel(0x807C_A3DC)); // 24.0 * 0.5

    if y <= base_y + platform::read_f32(crate::platform::rel(0x807C_A340)) + low_y
        || base_y + platform::read_f32(crate::platform::rel(0x807C_A33C)) + high_y <= y
        || x <= (base_x - edge) + low_x
        || base_x + edge + high_x <= x
    {
        0
    } else {
        1
    }
}

/// Advances the mounted actor's state when the rider is standing on it.
///
/// # Original
/// - Ghidra: `FUN_806a4410` at `0x806A4410` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a4410_FUN_806a4410.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`; the mounted object
///   holds its state holder at `+0xDE8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the holder `+0xDE8`, selects the sub-object at `+4`, and maps its
/// state word `+0x154` from `0x9F` to `0x15`, or from `0x15` to `0x14` when
/// `0x80169020(holder + 0x28)` reports completion.
///
/// # Safety
/// The mounted actor and its holder chain must be live.
///
/// # Confidence
/// medium - the chain, the three state ids and both virtual calls are literal;
/// the meaning of state `0x15`/`0x14`/`0x9F` is `// inferred:`.
pub unsafe fn advance_mounted_state_806a4410(this: usize) {
    let rider = DaJrClownForPlayer::at(this).rider() as usize;
    let holder = RecDaJrClownForPlayerRider::at(rider).unk_de8() as usize;
    let target = platform::read_u32(holder + 4) as usize;
    let state = Rec806a4410Target::at(target).unk_154() as i32;

    if state == 0x9F {
        let set_state = ptr_at((RecDaJrClownForPlayerRider::at(rider).unk_60() as usize) + vslot::DA_PL_BASE_SET_RIDE_JR_CROWN_ANM);
        abi_call2!(set_state, rider, 0x15);
    } else if state == 0x15 && abi_call1!(0x8016_9020, target + Rec806a4410Target::OFFSET_UNK_28) != 0 {
        let set_state = ptr_at((RecDaJrClownForPlayerRider::at(rider).unk_60() as usize) + vslot::DA_PL_BASE_SET_RIDE_JR_CROWN_ANM);
        abi_call2!(set_state, rider, 0x14);
    }
}

/// Releases the mounted actor's grip after the stand state completes.
///
/// # Original
/// - Ghidra: `FUN_806a44a0` at `0x806A44A0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a44a0_FUN_806a44a0.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`; the mounted object
///   holds its state holder at `+0xDE8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// From state `0x14` it moves the mounted actor to `0x15`, subtracts `1.0`
/// from the sub-object's `+0x50` through virtual `+0x84`, and sets virtual
/// `+0x8C` to `-1.0`; from completed state `0x15` it moves back to `0x9F`.
///
/// # Safety
/// The mounted actor and its holder chain must be live and the sub-object must
/// expose the `+0x84`/`+0x8C` methods.
///
/// # Confidence
/// medium - both state transitions and the two float writes are literal; the
/// dropped `this` register of the two virtuals is restored from the call site.
pub unsafe fn cycle_rider_motion_ids_806a44a0(this: usize) {
    let rider = DaJrClownForPlayer::at(this).rider() as usize;
    let holder = RecDaJrClownForPlayerRider::at(rider).unk_de8() as usize;
    let target = platform::read_u32(holder + 4) as usize;
    let state = Rec806a44a0Target::at(target).unk_154() as i32;

    if state == 0x14 {
        let set_state = ptr_at((RecDaJrClownForPlayerRider::at(rider).unk_60() as usize) + vslot::DA_PL_BASE_SET_RIDE_JR_CROWN_ANM);
        abi_call2!(set_state, rider, 0x15);

        let sub = platform::read_u32(holder + 4) as usize;
        // observed: Ghidra prints these two calls without `this`; the
        // instruction stream passes the sub-object in r3.
        let raise = ptr_at((Rec806a44a0Sub::at(sub).unk_0() as usize) + 0x84);
        call_f32_u32(raise, Rec806a44a0Sub::at(sub).unk_50() - 1.0, sub as u32);
        let sway = ptr_at((Rec806a44a0Sub::at(sub).unk_0() as usize) + 0x8C);
        call_f32_u32(sway, -1.0, sub as u32);
    } else if state == 0x15
        && abi_call1!(0x8016_9020, platform::read_u32(holder + 4) as usize + 0x28) != 0
    {
        let set_state = ptr_at((RecDaJrClownForPlayerRider::at(rider).unk_60() as usize) + vslot::DA_PL_BASE_SET_RIDE_JR_CROWN_ANM);
        abi_call2!(set_state, rider, 0x9F);
    }
}

/// Drops the mounted actor without the sound/effect sequence.
///
/// # Original
/// - Ghidra: `FUN_806a4c20` at `0x806A4C20` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a4c20_FUN_806a4c20.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the two speed words `+0x114`/`+0x11C`, stops the mounted actor's
/// animation `2` for `0x3C` ticks, clears `+0x738` and sets the mount flag
/// `+0xE94`.
///
/// # Safety
/// `this` must be live and `+0x738` a live mounted actor.
///
/// # Confidence
/// high - the two clears, the animation stop and both flag writes are literal.
pub unsafe fn da_jr_clown_for_player_initialize_state_drone(this: usize) {
    DBaseActor::at(this as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A390))));
    DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A390))));

    let rider = DaJrClownForPlayer::at(this).rider() as usize;
    let code = platform::read_u8(actor_method0(rider, 0x6C) as usize) as i8 as i32 as u32;
    abi_call3!(0x800B_3750, code as u32, 2, 0x3C);

    DaJrClownForPlayer::at(this).set_rider(0);
    DaJrClownForPlayer::at(this).set_unk_e94(1);
}

/// Resets the rider into its starting "off" state.
///
/// # Original
/// - Ghidra: `FUN_806a5340` at `0x806A5340` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a5340_FUN_806a5340.c`
///
/// # Arguments
/// * `this` - live rider actor; mounted pointer `+0x738`, timer `+0xD78`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x11C` to `0.0` and `+0x114` to `-0.4`, raises the `+0xE8C` flag,
/// stops the `+0xD78` timer, clears `+0xE94`/`+0xEA8`, sets the state word
/// `+0x360` to `1`, sends tag `0x94` to the mounted actor through
/// `0x80056CB0` and writes `0x78` to `+0x500`.
///
/// # Safety
/// `this` must be live; a mounted actor is optional.
///
/// # Confidence
/// medium - every store is literal; the roles of the `0x94` message and the
/// `+0x500` counter are `// inferred:`.
pub unsafe fn da_jr_clown_for_player_initialize_state_end_demo(this: usize) {
    DBaseActor::at(this as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A390))));
    DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A3F8)))); // -0.4f
    DaJrClownForPlayer::at(this).set_unk_e8c(1);
    abi_call1!(0x8007_F950, this + DaJrClownForPlayer::OFFSET_BG_COLLISION);
    DaJrClownForPlayer::at(this).set_unk_e94(0);
    DActor::at(this as usize).set_action_state(1);
    let rider = DaJrClownForPlayer::at(this).rider() as usize;
    if rider != 0 {
        abi_call2!(0x8005_6CB0, rider, 0x94);
    }
    DaJrClownForPlayer::at(this).set_unk_ea8(0);
    DEn::at(this as usize).set_timer_0(0x78);
}

/// Advances the two-state carried-object update.
///
/// # Original
/// - Ghidra: `FUN_806a53e0` at `0x806A53E0` (964 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a53e0_FUN_806a53e0.c`
///
/// # Arguments
/// * `this` - carried actor: carried body `+0x738`, state word `+0x360`,
///   vertical speed `+0xEC`, scale trio `+0xE8..+0xF0`, pose inputs
///   `+0xD4A`/`+0x500`, twelve-float copy `+0xE5C..+0xE88`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Refreshes the matrix, clamps `+0xEC` to `[0, 3]`, copies two per-view angle
/// pairs through `0x8015F470`, and runs the `state == 1` / `state == 2` arms,
/// which post `0x8082B984` through virtual `+0xD4` and step `+0x360`.
///
/// # Safety
/// `this` must be a live carried actor; `+0x544`, `+0x60` and the optional
/// carried body at `+0x738` must hold valid vtables.
///
/// # Confidence
/// high - every store and callee argument is literal. The export's
/// `unaff_GQR0` head/tail blocks are the documented `f31` spill noise
/// (`docs/REL_ELF_MAPPING.md`); the only `psq` pair is that save/restore.
pub unsafe fn da_jr_clown_for_player_execute_state_end_demo(this: usize) {
    vmethod0(this + DaJrClownForPlayer::OFFSET_UNK_544, 0x1C);

    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, 0) != 0
        && platform::read_f32(crate::platform::rel(0x807C_A390)) < DBaseActor::at(this as usize).speed().y()
    {
        DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_A390)));
    }

    actor_method0(this, 0x33C);
    actor_method0(this, 0x340);
    abi_call1!(0x8006_CD90, this);
    abi_call1!(0x8006_CDE0, this);

    let limit = platform::read_f32(crate::platform::rel(0x807C_A2F8));
    if limit < DBaseActor::at(this as usize).speed().y() {
        DBaseActor::at(this as usize).speed().set_y(limit);
    }
    abi_call1!(0x8009_55F0, this);

    // observed: the two view slots return their angle in `f1`; `+0x350` is
    // evaluated first and kept in `f31`, then `+0x34C` becomes `f1`.
    let first_extra = actor_method0_f32(this, 0x350);
    let first = actor_method0_f32(this, 0x34C);
    call_f32x2_u32(0x8015_F470, first, first_extra, (this + DBaseActor::OFFSET_GRAVITY) as u32);

    let second_extra = actor_method0_f32(this, 0x358);
    let second = actor_method0_f32(this, 0x354);
    call_f32x2_u32(0x8015_F470, second, second_extra, (this + DBaseActor::OFFSET_ACCEL) as u32);

    actor_method0(this, 0x344);

    if DaJrClownForPlayer::at(this).rider() != 0 {
        abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE + 0x2, 0, 0x600);
    }

    match DActor::at(this as usize).action_state() as i32 {
        1 => {
            if DaJrClownForPlayer::at(this).rider() != 0 {
                let mut values = crate::platform::GuestLocal::new( [0u32; 12]);
                abi_call2!(0x800A_42B0, values.as_mut_ptr() as u32, this);
                let mut index = 0;
                while index < 12 {
                    platform::write_u32(this + DaJrClownForPlayer::OFFSET_CROSS_X + index * 4, values[index]);
                    index += 1;
                }
                let mut tag = crate::platform::GuestLocal::new( DaJrClownForPlayer::at(this).unk_d4a());
                abi_call2!(
                    0x8016_EDD0,
                    this + DaJrClownForPlayer::OFFSET_CROSS_X,
                    ((tag.as_mut_ptr() as *mut u16)) as u32
                );
                let body = DaJrClownForPlayer::at(this).rider() as usize;
                let method = ptr_at((RecDaJrClownForPlayerRider::at(body).unk_60() as usize) + vslot::DA_PL_BASE_SET_RIDE_JR_CROWN_MTX);
                abi_call2!(method, body, (this + DaJrClownForPlayer::OFFSET_CROSS_X) as u32);
            }

            if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) == 0 {
                if DaJrClownForPlayer::at(this).rider() != 0 {
                    abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE + 0x2, 0, 0x100);
                }
            } else if DBaseActor::at(this as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_A390)) {
                let scaled = DBaseActor::at(this as usize).speed().x() * platform::read_f32(crate::platform::rel(0x807C_A3FC));
                DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_A390)));
                DBaseActor::at(this as usize).speed().set_x(scaled);
                DaJrClownForPlayer::at(this).set_unk_744(0);
                DaJrClownForPlayer::at(this).set_unk_740(DaJrClownForPlayer::at(this).unk_740() * platform::read_f32(crate::platform::rel(0x807C_A3E8)));
                abi_call1!(crate::platform::rel(0x806A_3CD0), this);
                DActor::at(this as usize).set_action_state(((DActor::at(this as usize).action_state() as i32) + 1) as u32);
            }

            if DEn::at(this as usize).timer_0() == 0 {
                abi_call1!(crate::platform::rel(0x806A_3CD0), this);
                DActor::at(this as usize).set_action_state(((DActor::at(this as usize).action_state() as i32) + 1) as u32);
            }
            abi_call1!(crate::platform::rel(0x806A_3BE0), this);
        }
        2 => {
            let body = DaJrClownForPlayer::at(this).rider();
            if body == 0 {
                let method = actor_method(this, 0xD4);
                abi_call2!(method, this, crate::platform::rel(0x8082_B984u32));
            } else {
                let reach = actor_method0_f32(this, 0x314);
                let delta =
                    RecDaJrClownForPlayerRider::at(body as usize).unk_b0() - DBaseActor::at(this as usize).pos().y();
                if reach < delta {
                    DBaseActor::at(this as usize).pos().set_z(platform::read_f32(crate::platform::rel(0x807C_A400)));
                    DaJrClownForPlayer::at(this).set_rider(0);
                    let method = actor_method(this, 0xD4);
                    abi_call2!(method, this, crate::platform::rel(0x8082_B984u32));
                }
            }

            if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0 {
                if DBaseActor::at(this as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_A390)) {
                    DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_A390)));
                    DBaseActor::at(this as usize).speed().set_x(DBaseActor::at(this as usize).speed().x() * platform::read_f32(crate::platform::rel(0x807C_A3FC)));
                }
                DaJrClownForPlayer::at(this).set_unk_744(0);
                DaJrClownForPlayer::at(this).set_unk_740(DaJrClownForPlayer::at(this).unk_740() * platform::read_f32(crate::platform::rel(0x807C_A3E8)));
            }
            abi_call1!(crate::platform::rel(0x806A_3BE0), this);
        }
        _ => {}
    }
}

/// Per-frame tick for the ground-pound / stomp actor.
///
/// One clamp of `+0xEC` to `0.0`, a conditional reset arm driven by the
/// `+0x1EC` probes, one `0x806A3BE0` update, two `0x8006CD90`/`0x8006CDE0`
/// helpers, a second clamp to `3.0`, and two `0x8015F470` envelope pairs wired to
/// `+0x114` and `+0x11C`.
///
/// # Original
/// - Ghidra: `FUN_806a4ca0` at `0x806A4CA0` (504 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a4ca0_FUN_806a4ca0.c`
///
/// # Arguments
/// * `this` - actor: animation interface `+0x544`, probes `+0x1EC`, timer
///   `+0xEC`, sound word `+0x740`, halfword `+0x744`, envelopes `+0x114`/
///   `+0x11C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs twelve virtual slots, three REL updates and two envelope writes.
///
/// # Safety
/// `this` must be a live actor; `this+0x544`, the `+0x60` class vtable and both
/// envelope blocks must be valid.
///
/// # Confidence
/// high - all eleven virtual slots, both clamps, the message cell `0x8082B984`
/// and every store offset are literal.
pub unsafe fn da_jr_clown_for_player_execute_state_drone(this: usize) {
    vmethod0(this + DaJrClownForPlayer::OFFSET_UNK_544, 0x1C);

    let zero = platform::read_f32(crate::platform::rel(0x807C_A390)); // 0.0
    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, 0) != 0
        && DBaseActor::at(this as usize).speed().y() > zero
    {
        DBaseActor::at(this as usize).speed().set_y(zero);
    }

    if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0 && DBaseActor::at(this as usize).speed().y() < zero {
        abi_call1!(actor_method(this, 0x348), this);
        DaJrClownForPlayer::at(this).set_unk_744(0);
        DaJrClownForPlayer::at(this).set_unk_740(DaJrClownForPlayer::at(this).unk_740() * platform::read_f32(crate::platform::rel(0x807C_A3E8)));
        abi_call2!(actor_method(this, 0xD4), this, crate::platform::rel(0x8082_B984u32));
    }

    abi_call1!(crate::platform::rel(0x806A_3BE0), this);
    abi_call1!(actor_method(this, 0x33C), this);
    abi_call1!(actor_method(this, 0x340), this);
    abi_call1!(0x8006_CD90, this);
    abi_call1!(0x8006_CDE0, this);

    let mut timer = DBaseActor::at(this as usize).speed().y();
    let limit = platform::read_f32(crate::platform::rel(0x807C_A2F8)); // 3.0
    if DBaseActor::at(this as usize).speed().y() > limit {
        timer = limit;
    }
    DBaseActor::at(this as usize).speed().set_y(timer);

    abi_call1!(0x8009_55F0, this);

    let high_a = call_f32_1(actor_method(this, 0x350), this as u32);
    let low_a = call_f32_1(actor_method(this, 0x34C), this as u32);
    call_f32x2_u32(0x8015_F470, low_a, high_a, (this + DBaseActor::OFFSET_GRAVITY) as u32);
    let high_b = call_f32_1(actor_method(this, 0x358), this as u32);
    let low_b = call_f32_1(actor_method(this, 0x354), this as u32);
    call_f32x2_u32(0x8015_F470, low_b, high_b, (this + DBaseActor::OFFSET_ACCEL) as u32);

    abi_call1!(actor_method(this, 0x344), this);

    let angle = abi_call1!(actor_method(this, 0x374), this) as i16;
    abi_call2!(0x800A_4480, this, angle as i32 as u32);
}


/// Allocates `0xFD0` bytes and forwards to [`da_jr_clown_for_player_construct`].
///
/// # Original
/// `FUN_806A2290`, `0x806a2290`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a2290_FUN_806a2290.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The allocated object, or zero when `0x801628C0` fails. The C prototype is
/// `void`; the pointer is returned for the factory chain.
///
/// # Side effects
/// Calls [`da_jr_clown_for_player_construct`] with the freshly allocated object.
///
/// # Safety
/// The allocator and [`da_jr_clown_for_player_construct`]'s dependencies must be ready.
///
/// # Confidence
/// high - the allocation size and the forwarded call are explicit.
pub unsafe fn da_jr_clown_for_player_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0xFD0) as usize;
    if actor != 0 {
        platform::in_frame(crate::platform::rel(0x806A_2E00u32), || da_jr_clown_for_player_construct(actor));
    }
    actor
}

// ---------------------------------------------------------------------------
// Wave 95: the `0x806A` mounted-rider actor, its `0x860` sibling and the
// `0x1A3`/`0x1A4` target seeker
// ---------------------------------------------------------------------------
//
// Three clusters inside the `0x806A` bucket.
//
// The first is the `0xFD0`-byte unnamed actor whose constructor is
// [`da_jr_clown_for_player_construct`] (wave 21): vtable `0x807F2868` at `+0x60`, position
// `+0xAC..+0xB4`, facing `+0xE8`/`+0xEC`, angles `+0x100..+0x104`, two
// speeds at `+0x114`/`+0x11C`, animation state `+0x148`, collision block
// `+0x1EC`, state word `+0x360`, the mounted actor pointer `+0x738`, the
// four-axis motion record `+0xD54..+0xD74`, the `0x8007F7A0` timer at
// `+0xD78` and the flag/mode bytes `+0xE8C..+0xEA8`. The rider is mounted by
// [`da_jr_clown_for_player_player_enter`] through the `getin` animation and the four
// `Wm_jr_*stepon` effects, and every other body here drives either that
// mount or the rider's own state ids `0x14`/`0x15`/`0x9F`. The bodies run
// from `0x806A2CA0` to `0x806A5810`.
//
// The second is the destructor of the `0x860`-byte unnamed sibling built by
// [`da_kameck_for_airship_demo_da_kameck_for_airship_demo_c`] (wave 21), at `0x806A9870`.
//
// The third is the small target seeker at `0x806AF9F0..0x806AFE38`: it walks
// the profile-`0x1A3`/`0x1A4` actor lists for a caller-supplied tag byte,
// publishes the found pointer at `+0x430`, and copies its heading with a
// half-turn offset.

/// Handles a step/damage event against the mounted rider.
///
/// # Original
/// - Ghidra: `FUN_806a2ca0` at `0x806A2CA0` (344 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a2ca0_FUN_806a2ca0.c`
///
/// # Arguments
/// * `this` - live `0xFD0`-byte rider actor; mounted pointer `+0x738`.
/// * `other` - the other actor, whose mode byte `+0x38C` must be `1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `other` is in mode `1`: mounts the rider through [`da_jr_clown_for_player_player_enter`] when
/// none of the tags `0x44`/`0x45`/`0x46` is set, then either plays the
/// two-float `+0x3FC` virtual on `other` (rate `4.0`), or - when `this` is
/// already jumping and `other` asked for tag `0x1C` - forwards to the mounted
/// actor's `+0x3F4` virtual and calls [`dismount_rider_806a3960`].
///
/// # Safety
/// Both actors must be live and their `+0x60` vtables valid.
///
/// # Confidence
/// medium - every guard, tag and dispatch is literal; the meanings of the
/// `0x80056CF0` tag query and of the `+0x2D4` mode test are `// inferred:`.
pub unsafe fn handle_player_contact_806a2ca0(this: usize, other: usize) {
    if DActor::at(other).kind() != 1 {
        return;
    }

    let mut tagged = false;
    for tag in [0x44u32, 0x45, 0x46] {
        if abi_call2!(0x8005_6CF0, other, tag) != 0 {
            tagged = true;
            break;
        }
    }

    let mut mounted = 0;
    if !tagged {
        mounted = platform::in_frame(crate::platform::rel(0x806A_3700u32), || da_jr_clown_for_player_player_enter(this, other));
    }
    if mounted != 0 {
        return;
    }

    // observed: the C's `iVar2 == 0 ||` short-circuit keeps the virtual call
    // only on the second arm.
    if abi_call2!(0x8005_6CF0, other, 0x1C) == 0 || actor_method0(this, 0x2D4) != 0 {
        if !tagged {
            let push = actor_method(other, 0x3FC);
            call_f32x2_u32x4(
                push,
                4.0,
                DBaseActor::at(other).speed().x(),
                other as u32,
                1,
                0,
                0,
            );
        }
    } else {
        let rider = DaJrClownForPlayer::at(this).rider() as usize;
        if rider != 0 {
            let accept = ptr_at(ptr_at(rider + 0x60) + 0x3F4);
            if abi_call3!(accept, rider, other, 4) != 0 {
                platform::in_frame(crate::platform::rel(0x806A_3960u32), || dismount_rider_806a3960(this, other));
            }
        }
    }
}

/// Plays the rider's roar cue at its current position.
///
/// # Original
/// - Ghidra: `FUN_806a5810` at `0x806A5810` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a5810_FUN_806a5810.c`
///
/// # Arguments
/// * `this` - live rider actor; position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position into an 8-byte sample and queues sound `0x5B5` on the
/// `0x8042`-based sound context.
///
/// # Safety
/// `this` must be live and the sound system initialised.
///
/// # Confidence
/// high - the sample copy, the sound id and the call are literal.
pub unsafe fn play_sound_5b5_806a5810(this: usize) {
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_7F00,
        platform::read_u32(0x8042_9D5C),
        0x5B5,
        sample.as_mut_ptr() as u32,
        0
    );
}

/// Classifies a threshold value into `0`, `1` or `2`.
///
/// Below `DAT_807CA37C` the answer is `0`; below `DAT_807CA380` it is `1`;
/// everything else is `2`. The same shape drives the miss-hit ladder of
/// [`play_misshit_effect_806a2300`], where the result selects a sound and an effect.
///
/// # Original
/// - Ghidra: `FUN_806a22c0` at `0x806A22C0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a22c0_FUN_806a22c0.c`
///
/// # Arguments
/// * `value` - the quantity compared with the two thresholds. The export declares
///   it `double`; the two bounds are single-precision constants widened for the
///   comparison.
///
/// # Returns
/// The band index `0`, `1` or `2`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointer is dereferenced.
///
/// # Confidence
/// high - both comparisons, both constants and the two returns are literal; only
/// what the thresholds measure stays `// unknown:`.
pub unsafe fn classify_threshold_806a22c0(value: f64) -> u32 {
    if value < platform::read_f32(crate::platform::rel(0x807C_A37C)) as f64 {
        return 0;
    }
    if value < platform::read_f32(crate::platform::rel(0x807C_A380)) as f64 {
        return 1;
    }
    2
}

/// Plays one `Wm_jr_misshit` effect and its sound for variant `0..2`.
///
/// One stack array carries both ladders: slots `0..3` hold the sound ids
/// `0x5B7`, `0x5B8`, `0x5B9`, and slots `3..6` hold the three effect-name
/// pointers from `0x807CA384..0x807CA38C`. The variant selects one entry from
/// each half.
///
/// # Original
/// - Ghidra: `FUN_806a2300` at `0x806A2300` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a2300_FUN_806a2300.c`
///
/// # Arguments
/// * `actor` - live actor; passed to both the effect and the sound call.
/// * `variant` - `0`, `1` or `2`; selects the sound/effect pair.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns one effect through `0x8016C890` and plays one sound through
/// `0x80197F00` with the handle `0x80429D5C`.
///
/// # Safety
/// `variant` must be in `0..3`; the actor must be a valid effect owner.
///
/// # Confidence
/// medium - the two ladders, the three sound ids and the five call arguments are
/// literal; that the three data words at `0x807CA384..0x807CA38C` are string
/// pointers is inferred from the effect-call argument position, and the strings
/// themselves are not reproduced here.
pub unsafe fn play_misshit_effect_806a2300(actor: usize, variant: i32) {
    let mut slot = [0u32; 6];
    slot[0] = 0x5B7;
    slot[1] = 0x5B8;
    slot[2] = 0x5B9;
    slot[3] = platform::read_u32(crate::platform::rel(0x807C_A384));
    slot[4] = platform::read_u32(crate::platform::rel(0x807C_A388));
    slot[5] = platform::read_u32(crate::platform::rel(0x807C_A38C));

    let table = crate::platform::GuestLocal::at_frame(0x10, slot);
    let address = (table.as_ptr() as u32).wrapping_add((variant as u32) << 2);
    let effect = platform::read_u32(address.wrapping_add(12) as usize);
    abi_call5!(0x8016_C890, effect, 0, actor, 0, 0);

    let manager = platform::read_u32(0x8042_9D5C);

    // observed: `addi r3,r1,8` -- the record is the original's `r1+8` slot,
    // filled by `0x8006A4B0` and handed on in `r5`.
    let mut record = crate::platform::GuestLocal::at_frame_unwritten(8, [0u8; 8]);
    abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, actor);
    abi_call4!(
        0x8019_7F00,
        manager,
        platform::read_u32(address as usize),
        record.as_mut_ptr() as u32,
        0
    );
}

/// Pushes another actor out along x when the pair overlaps.
///
/// The gate is `delta_x * *(this+0xE8)`; the body runs only when that product
/// is not greater than zero (a NaN product skips it, matching the shipped
/// `cror`/`bne` pair). The penetration is `radius + other_half_width -
/// |delta_x|`, clamped to `6.0`, and is applied with the sign of `delta_x`;
/// y and z are rewritten with the values just read.
///
/// # Original
/// - Ghidra: `FUN_806a23b0` at `0x806A23B0` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a23b0_FUN_806a23b0.c`
///
/// # Arguments
/// * `this` - actor being pushed: x `+0xAC`, rate `+0xE8`, vtable `+0x60`.
/// * `other` - the second actor: x `+0xAC`, half-width `+0x16C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `this+0xAC`, `+0xB0`, `+0xB4` and clears `+0xE8`.
///
/// # Safety
/// Both actors must be live and `this+0x60` must hold the class vtable.
///
/// # Confidence
/// high - one vtable slot, four float constants and every store are literal.
/// The second compare in the shipped stream feeds nothing and is not emitted.
pub unsafe fn push_actor_along_x_806a23b0(this: usize, other: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_A390));
    let delta = DBaseActor::at(this).pos().x() - DBaseActor::at(other).pos().x();
    let rate = delta * DBaseActor::at(this).speed().x();
    // observed: `fcmpo` + `cror 2,0,2` + `bne` skips when `rate > 0.0` and
    // also when the compare is unordered, i.e. `!(rate <= 0.0)`.
    if !(rate <= zero) {
        return;
    }

    let magnitude = if delta <= zero { -delta } else { delta };
    let method = actor_method(this, 0x314);
    let radius = call_f32_1(method, this as u32) + DBaseActor::at(other).unk_16c();

    let mut penetration = radius - magnitude;
    if penetration > platform::read_f32(crate::platform::rel(0x807C_A394)) {
        penetration = platform::read_f32(crate::platform::rel(0x807C_A394)); // 6.0
    }
    let sign = if delta > zero {
        platform::read_f32(crate::platform::rel(0x807C_A398)) // 1.0
    } else {
        platform::read_f32(crate::platform::rel(0x807C_A39C)) // -1.0
    };

    let y = DBaseActor::at(this).pos().y();
    let z = DBaseActor::at(this).pos().z();
    let x = DBaseActor::at(this).pos().x() + penetration * sign;
    // observed: the shipped stream stores these three back verbatim; the y/z
    // stores are retained because they are part of the register walk.
    DBaseActor::at(this).pos().set_y(y);
    DBaseActor::at(this).pos().set_x(x);
    DBaseActor::at(this).pos().set_z(z);
    DBaseActor::at(this).speed().set_x(zero);
}

/// Returns the shared object at `0x8035_7E9C`.
///
/// # Original
/// - Ghidra: `FUN_806a5dd0` at `0x806A5DD0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a5dd0_FUN_806a5dd0.c`
///
/// # Returns
/// `0x8035_7E9C`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80357e9c_806a5dd0() -> u32 {
    0x8035_7E9C
}

/// Returns the shared object at `0x8035_7E5C`.
///
/// # Original
/// - Ghidra: `FUN_806a5de0` at `0x806A5DE0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a5de0_FUN_806a5de0.c`
///
/// # Returns
/// `0x8035_7E5C`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80357e5c_806a5de0() -> u32 {
    0x8035_7E5C
}

/// Returns the shared object at `0x8035_7DDC`.
///
/// # Original
/// - Ghidra: `FUN_806a5df0` at `0x806A5DF0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a5df0_FUN_806a5df0.c`
///
/// # Returns
/// `0x8035_7DDC`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80357ddc_806a5df0() -> u32 {
    0x8035_7DDC
}

/// Deleting destructor: runs the `0x8015F800` teardown and optionally frees.
///
/// # Original
/// - Ghidra: `FUN_806a5d10` at `0x806A5D10` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a5d10_FUN_806a5d10.c`
///
/// # Arguments
/// * `this` - object with the `0x8015F800` base, or `0`.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object of the matching class.
///
/// # Confidence
/// high - byte-identical to `destroy_state_id_806944c0`; both well-known call targets and the
/// null guard are literal.
pub unsafe fn delete_destructor_806a5d10(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Deleting destructor with a duplicated null guard around the teardown.
///
/// # Original
/// - Ghidra: `FUN_806a5d70` at `0x806A5D70` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a5d70_FUN_806a5d70.c`
///
/// # Arguments
/// * `this` - object with the `0x8015F800` base, or `0`.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the only difference from `delete_destructor_806a5d10` is the extra four-byte guard
/// at `0x806A5D94` (`bc 12,2` on the same `this == 0` test), which the raw
/// words keep; it cannot change the outcome because the outer test already
/// returned.
pub unsafe fn delete_destructor_guarded_806a5d70(this: usize, free: i32) -> usize {
    if this != 0 {
        if this != 0 {
            abi_call2!(0x8015_F800, this, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Compares the part of two names after the first `:` separator.
///
/// # Original
/// - Ghidra: `FUN_806a5fc0` at `0x806A5FC0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a5fc0_FUN_806a5fc0.c`
///
/// # Arguments
/// * `object` - object whose virtual `+0x20` returns a name string.
/// * `name` - second name string.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// Reads the two strings through `0x802E1C40` (find `':'`) and `0x802E1AB4`
/// (compare).
///
/// # Safety
/// Both strings must be NUL-terminated; the `+0x20` virtual must return a
/// readable string.
///
/// # Confidence
/// high - instruction-for-instruction identical to [`compare_name_suffix_80699190`] (only the
/// `bl` displacements differ).
pub unsafe fn compare_name_suffix_806a5fc0(object: usize, name: usize) -> bool {
    let separator = abi_call2!(0x802E_1C40, name, 0x3A);
    let tail = if separator != 0 {
        (separator as usize) + 1
    } else {
        name
    };

    let object_name = vmethod0(object, 0x20);
    let object_separator = abi_call2!(0x802E_1C40, object_name, 0x3A);
    abi_call2!(0x802E_1AB4, (object_separator as usize) + 1, tail) == 0
}

/// Walks the `+0x30` child chain until a child answers vtable slot `+0xC`.
///
/// Sibling of [`find_ancestor_with_child_806990b0`]: the raw words are identical except that the
/// recursive tail branches to this address instead of `0x8069_90B0`.
///
/// # Original
/// - Ghidra: `FUN_806a5ee0` at `0x806A_5EE0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a5ee0_FUN_806a5ee0.c`
///
/// # Arguments
/// * `object` - head of the `+0x30` chain.
///
/// # Returns
/// The node whose child answered non-zero, otherwise the recursive result for
/// the remainder of the chain.
///
/// # Side effects
/// One virtual call per visited child; no stores.
///
/// # Safety
/// Every node must be a live object with a vtable at `+0x00`.
///
/// # Confidence
/// high - same five unrolled levels, slot `+0xC` and child receiver as
/// [`find_ancestor_with_child_806990b0`]; only the `bl` target differs.
pub unsafe fn find_ancestor_with_child_806a5ee0(mut object: usize) -> usize {
    let mut level = 0;
    while level < 5 {
        let child = Rec806a5ee0Object::at(object).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return object;
        }
        // observed: the link is loaded again after the call (0x806A5F10).
        object = Rec806a5ee0Object::at(object).unk_30() as usize;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x806A_5EE0u32), || find_ancestor_with_child_806a5ee0(object))
}

/// Separates the `Wm_jr` actor pair along their facing axis and picks the
/// miss-hit ladder.
///
/// Section 1 builds the unit vector from `this` towards `other` and the
/// velocity dot products; section 2 converts each dot into a `0..2` band with
/// [`classify_threshold_806a22c0`]; section 3 normalises each facing vector, adds (for `this`)
/// or subtracts (for `other`) the separation axis and snaps the X component to
/// `±1` when the actor has a live `+0x2D4` probe; section 4 clips the two
/// actors apart by the sum of their `+0x314` radii minus the current distance
/// plus `2.0`; section 5 publishes the contact sample through
/// [`play_misshit_effect_806a2300`] and finally triggers [`count_down_remaining_8069a910`] when `other` reports
/// state `1` with the larger band equal to `2`.
///
/// # Original
/// - Ghidra: `FUN_806a24f0` at `0x806A24F0` (1624 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a24f0_FUN_806a24f0.c`
///
/// # Arguments
/// * `this` - live `Wm_jr` actor (`r3`): position `+0xAC..+0xB4`, velocity
///   `+0xE8`/`+0xEC`, vtable `+0x60`, mute byte `+0xE8C`.
/// * `other` - the partner actor (`r4`): same layout plus `+0x114`/`+0x11C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both actors' `+0xAC`/`+0xB0`, `other`'s `+0x114`/`+0x11C`, calls the
/// virtual slots `+0x2D4`, `+0x2F0`, `+0x314`, `+0x31C`, `+0x320` and `+0x3B4`
/// on them, normalises two stack vectors through `0x802BE640`, takes the
/// distance through `0x802BE470`, and may run [`play_misshit_effect_806a2300`] and
/// [`count_down_remaining_8069a910`].
///
/// # Safety
/// Both actors must be live with their `+0x60` vtable installed; the loader
/// must have mapped the REL constant pool.
///
/// # Confidence
/// high - every constant is read from the pool at `0x807CA2D8..0x807CA3A8`
/// (`0x807C_A3A0`=1.5, `0x807C_A398`=1.0, `0x807C_A3A4`=3.0, `0x807C_A37C`=2.0,
/// `0x807C_A2DC`=5.0, `0x807C_A2E0`=3.0, `0x807C_A390`=0.0, `0x807C_A39C`=-1.0,
/// `0x807C_A3A8`=1.8), the six-entry scale table is copied verbatim, and all
/// seven `fcmpo` folds were re-checked against the raw `bc 4,0` / `bc 4,1`
/// pairs. The `+0x11C`/`+0x114` stores in the second "not solid" block really
/// target `other` while the gate is `this`'s `+0x2D4`; that asymmetry is
/// literal.
pub unsafe fn separate_actor_pair_806a24f0(this: usize, other: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_A390));
    let one = platform::read_f32(crate::platform::rel(0x807C_A398));
    let minus_one = platform::read_f32(crate::platform::rel(0x807C_A39C));
    let two = platform::read_f32(crate::platform::rel(0x807C_A37C));
    let band_scale = platform::read_f32(crate::platform::rel(0x807C_A3A8));
    // observed: the C copies this pool block into the frame at `+0x48..+0x5C`.
    let table = [
        platform::read_f32(crate::platform::rel(0x807C_A3A0)),
        platform::read_f32(crate::platform::rel(0x807C_A398)),
        platform::read_f32(crate::platform::rel(0x807C_A3A4)),
        platform::read_f32(crate::platform::rel(0x807C_A37C)),
        platform::read_f32(crate::platform::rel(0x807C_A2DC)),
        platform::read_f32(crate::platform::rel(0x807C_A2E0)),
    ];

    // Section 1: unit axis from this towards other.
    let dx = DBaseActor::at(other).pos().x() - DBaseActor::at(this).pos().x();
    let dy = DBaseActor::at(other).pos().y() - DBaseActor::at(this).pos().y();
    let length = f32_of_f32(0x802B_E470, dx * dx + dy * dy);
    let inverse = one / length;
    let ux = dx * inverse;
    let uy = dy * inverse;

    // Section 2: this actor's band.
    let mut dot_this = ux * DBaseActor::at(this).speed().x() + uy * DBaseActor::at(this).speed().y();
    if dot_this <= zero {
        dot_this = -dot_this;
    }
    if actor_method0(this, 0x31C) != 0 {
        dot_this *= band_scale;
    }
    let band_this = if actor_method0(this, 0x2D4) == 0 {
        classify_threshold_806a22c0(dot_this as f64)
    } else {
        2
    };

    // Section 3a: this actor's push direction.
    let mut facing_this = crate::platform::GuestLocal::at_frame(0x10, [
        DBaseActor::at(this).speed().x(),
        DBaseActor::at(this).speed().y(),
    ]);
    abi_call1!(0x802B_E640, facing_this.as_mut_ptr());
    facing_this[0] += ux;
    facing_this[1] += uy;
    abi_call1!(0x802B_E640, facing_this.as_mut_ptr());
    if actor_method0(this, 0x2D4) != 0 {
        facing_this[0] = if facing_this[0] > zero {
            one
        } else {
            minus_one
        };
    }
    let push_this = crate::platform::GuestLocal::at_frame(0x38, [
        facing_this[0] * table[band_this as usize * 2],
        facing_this[1] * table[band_this as usize * 2 + 1],
    ]);

    // Section 2b: other actor's band.
    let mut dot_other =
        ux * DBaseActor::at(other).speed().x() + uy * DBaseActor::at(other).speed().y();
    if dot_other <= zero {
        dot_other = -dot_other;
    }
    if actor_method0(other, 0x31C) != 0 {
        dot_other *= band_scale;
    }
    let band_other = if actor_method0(other, 0x2D4) == 0 {
        classify_threshold_806a22c0(dot_other as f64)
    } else {
        2
    };

    // Section 3b: other actor's push direction (axis subtracted, not added).
    let mut facing_other = crate::platform::GuestLocal::at_frame(0x10, [
        DBaseActor::at(other).speed().x(),
        DBaseActor::at(other).speed().y(),
    ]);
    abi_call1!(0x802B_E640, facing_other.as_mut_ptr());
    facing_other[0] -= ux;
    facing_other[1] -= uy;
    abi_call1!(0x802B_E640, facing_other.as_mut_ptr());
    if actor_method0(other, 0x2D4) != 0 {
        facing_other[0] = if facing_other[0] > zero {
            one
        } else {
            minus_one
        };
    }
    let push_other = crate::platform::GuestLocal::at_frame(0x40, [
        facing_other[0] * table[band_other as usize * 2],
        facing_other[1] * table[band_other as usize * 2 + 1],
    ]);

    // Section 3c: zero the shrunken axis component when the pair is not solid.
    if actor_method0(other, 0x2D4) == 0 {
        if push_this[0] * DBaseActor::at(other).speed().x() < zero {
            DBaseActor::at(other).set_accel(zero);
        }
        if push_this[1] * DBaseActor::at(other).speed().y() < zero {
            DBaseActor::at(other).set_gravity(zero);
        }
        actor_method1(other, 0x2F0, push_this.as_ptr() as u32);
    }
    if actor_method0(this, 0x2D4) == 0 {
        if push_other[0] * DBaseActor::at(this).speed().x() < zero {
            DBaseActor::at(other).set_accel(zero);
        }
        if push_other[1] * DBaseActor::at(this).speed().y() < zero {
            DBaseActor::at(other).set_gravity(zero);
        }
        actor_method1(this, 0x2F0, push_other.as_ptr() as u32);
    }

    // Section 4: clip the two radii apart.
    let overlap = (actor_method0_f32(other, 0x314) + actor_method0_f32(this, 0x314)) - length + two;
    let (this_step, other_step) = if actor_method0(other, 0x2D4) != 0 {
        (two * overlap, zero)
    } else if actor_method0(this, 0x2D4) != 0 {
        (zero, two * overlap)
    } else {
        (overlap, overlap)
    };
    DBaseActor::at(this).pos().set_x(DBaseActor::at(this).pos().x() - this_step * ux);
    DBaseActor::at(this).pos().set_y(DBaseActor::at(this).pos().y() - this_step * uy);
    DBaseActor::at(other).pos().set_x(DBaseActor::at(other).pos().x() + other_step * ux);
    DBaseActor::at(other).pos().set_y(DBaseActor::at(other).pos().y() + other_step * uy);

    // Section 5: contact sample and ladder.
    let variant = band_this.max(band_other) as i32;
    let mut sample = crate::platform::GuestLocal::at_frame(0x20, [
        DBaseActor::at(this).pos().x() + ux * actor_method0_f32(this, 0x314),
        DBaseActor::at(this).pos().y() + uy * actor_method0_f32(this, 0x314),
        DBaseActor::at(this).pos().z(),
    ]);
    if DaJrClownForPlayer::at(this).unk_e8c() == 0 {
        platform::in_frame(crate::platform::rel(0x806A_2300u32), || play_misshit_effect_806a2300(sample.as_mut_ptr() as usize, variant));
    }
    if actor_method0(other, 0x320) == 1 && variant == 2 {
        let owner = actor_method0(other, 0x3B4) as usize;
        let probe = RecJrClownForPlayerSlot3b4::at(owner).unk_5f8() as usize;
        if vmethod0(probe, 0x14) != 0 {
            count_down_remaining_8069a910(other);
        }
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806a6080` at `0x806A6080` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a6080_FUN_806a6080.c`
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

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806a6080` at `0x806A6080` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a6080_FUN_806a6080.c`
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
pub unsafe fn call_interface_slot_18_806a6080(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806a60b0` at `0x806A60B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a60b0_FUN_806a60b0.c`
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

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806a60b0` at `0x806A60B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a60b0_FUN_806a60b0.c`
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
pub unsafe fn call_interface_slot_24_806a60b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
