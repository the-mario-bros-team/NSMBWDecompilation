//! `daKameckForAirshipDemo_c`: 19 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806a9ea0Interface, Rec806ab480Object, RecDaKameckForAirshipDemoModel544, RecDaKameckForAirshipDemoModel5bc, RecDaKameckForAirshipDemoModel638};
use crate::bosses::boss::{actor_method, object_method};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DaKameckForAirshipDemo};
use crate::game::bases::*;


/// Initialises a `0x860`-byte object in place with three model holders, three
/// transforms, one interface block and a three-entry callback table.
///
/// # Original
/// `FUN_806A9740`, `0x806a9740`, 304 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a9740_FUN_806a9740.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - writable object storage allocated by [`da_kameck_for_airship_demo_c_class_init`].
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls the actor base constructor `0x80094E80`; writes the vtable
/// `0x807F39C8` at `+0x60`; builds the accessor `+0x524`; model holders
/// `+0x544`, `+0x5BC`, `+0x638`; transforms `+0x584`, `+0x5FC`, `+0x678`
/// (vtable `0x807E3E98`); initialises `0x800E8130` at `+0x6C8`; builds the
/// interface block at `+0x6E0` (vtable `0x807EDF98`, callback table `+0x6FC`
/// stride `0x18`, 3 entries, `0x80685B50`/`0x80685BA0`); and creates the
/// transform at `+0x744` (vtable `0x807E2740`).
///
/// # Safety
/// `actor` must point to a whole writable object and the base/NW4R helpers
/// must be initialised.
///
/// # Confidence
/// high - all holders, transforms, tables and vtables are explicit; the class
/// name is `// unknown:`.
pub unsafe fn da_kameck_for_airship_demo_da_kameck_for_airship_demo_c(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x80094E80.
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + DaKameckForAirshipDemo::OFFSET_VPTR, crate::platform::rel(0x807F_39C8));
    abi_call1!(0x8006_9020, actor + DaKameckForAirshipDemo::OFFSET_ALLOCATOR);
    DaKameckForAirshipDemo::at(actor).set_res_file(0);
    abi_call1!(0x8016_9CD0, actor + DaKameckForAirshipDemo::OFFSET_MODEL_544);
    abi_call1!(0x8016_8D10, actor + DaKameckForAirshipDemo::OFFSET_CHR_ANIM_584);
    DaKameckForAirshipDemo::at(actor).set_chr_anim_584(crate::platform::rel(0x807E_3E98));
    abi_call1!(0x8016_9CD0, actor + DaKameckForAirshipDemo::OFFSET_MODEL_5BC);
    abi_call1!(0x8016_8D10, actor + DaKameckForAirshipDemo::OFFSET_CHR_ANIM_5FC);
    DaKameckForAirshipDemo::at(actor).set_chr_anim_5fc(crate::platform::rel(0x807E_3E98));
    DaKameckForAirshipDemo::at(actor).set_unk_634(0);
    abi_call1!(0x8016_9CD0, actor + DaKameckForAirshipDemo::OFFSET_MODEL_638);
    abi_call1!(0x8016_8D10, actor + DaKameckForAirshipDemo::OFFSET_ANIM);
    DaKameckForAirshipDemo::at(actor).set_anim(crate::platform::rel(0x807E_3E98));
    DaKameckForAirshipDemo::at(actor).set_mode2_flag(0);
    abi_call1!(0x800E_8130, actor + DaKameckForAirshipDemo::OFFSET_UNK_6C8);
    DaKameckForAirshipDemo::at(actor).set_unk_6ec(0x8035_0068);
    DaKameckForAirshipDemo::at(actor).set_unk_6e8((actor + DaKameckForAirshipDemo::OFFSET_UNK_6EC) as u32);
    DaKameckForAirshipDemo::at(actor).set_unk_6e4(0);
    DaKameckForAirshipDemo::at(actor).set_unk_6f0((actor + DaKameckForAirshipDemo::OFFSET_UNK_6E0) as u32);
    DaKameckForAirshipDemo::at(actor).set_unk_6f4(0);
    DaKameckForAirshipDemo::at(actor).set_entry_count(0);
    DaKameckForAirshipDemo::at(actor).set_unk_6e0(crate::platform::rel(0x807E_DF98));
    abi_call5!(
        0x802D_C9A0,
        actor + DaKameckForAirshipDemo::OFFSET_ENTRIES,
        crate::platform::rel(0x8068_5B50u32),
        crate::platform::rel(0x8068_5BA0u32),
        0x18,
        3
    );
    abi_call1!(0x802D_7AA0, actor + DaKameckForAirshipDemo::OFFSET_EFFECT);
    DaKameckForAirshipDemo::at(actor).set_effect(crate::platform::rel(0x807E_2740));
    actor
}

/// Tears down the `0x860`-byte model actor built by [`da_kameck_for_airship_demo_da_kameck_for_airship_demo_c`].
///
/// # Original
/// - Ghidra: `FUN_806a9870` at `0x806A9870` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9870_FUN_806a9870.c`
///
/// # Arguments
/// * `this` - object built by [`da_kameck_for_airship_demo_da_kameck_for_airship_demo_c`], or zero.
/// * `free` - positive when the caller owns the storage and expects
///   `0x80162920` to release it.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Releases the `0x802D7AA0` block at `+0x744`, the `0x18`-stride callback
/// table at `+0x6FC`, the interface pair `+0x6E0`/`+0x6EC`, the emitter at
/// `+0x6C8`, the three transforms `+0x678`, `+0x5FC`, `+0x584`, the three model
/// holders `+0x638`, `+0x5BC`, `+0x544`, the accessor `+0x524` and the actor
/// base through `0x80095130`.
///
/// # Safety
/// `this` must be zero or a live object of that class, and every holder must
/// still be in its constructed state.
///
/// # Confidence
/// high - every guard and release call is literal; the class is the one whose
/// constructor is [`da_kameck_for_airship_demo_da_kameck_for_airship_demo_c`].
pub unsafe fn da_kameck_for_airship_demo_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        if (this as u32).wrapping_add(0x744) != 0 {
            abi_call2!(0x802D_7B20, this + DaKameckForAirshipDemo::OFFSET_EFFECT, 0);
        }
        abi_call4!(
            0x802D_CA98,
            this + DaKameckForAirshipDemo::OFFSET_ENTRIES,
            crate::platform::rel(0x8068_5BA0u32),
            0x18,
            3
        );
        if (this as u32).wrapping_add(0x6E0) != 0 {
            abi_call2!(
                0x802B_E7C0,
                this + DaKameckForAirshipDemo::OFFSET_UNK_6EC,
                0xFFFF_FFFF
            );
            abi_call2!(
                0x802B_E7C0,
                this + DaKameckForAirshipDemo::OFFSET_UNK_6E0,
                0
            );
        }
        abi_call2!(
            0x800E_8160,
            this + DaKameckForAirshipDemo::OFFSET_UNK_6C8,
            0xFFFF_FFFF
        );
        if (this as u32).wrapping_add(0x678) != 0 {
            abi_call2!(0x8016_8D80, this + DaKameckForAirshipDemo::OFFSET_ANIM, 0);
        }
        abi_call2!(
            0x8016_9D20,
            this + DaKameckForAirshipDemo::OFFSET_MODEL_638,
            0xFFFF_FFFF
        );
        if (this as u32).wrapping_add(0x5FC) != 0 {
            abi_call2!(
                0x8016_8D80,
                this + DaKameckForAirshipDemo::OFFSET_CHR_ANIM_5FC,
                0
            );
        }
        abi_call2!(
            0x8016_9D20,
            this + DaKameckForAirshipDemo::OFFSET_MODEL_5BC,
            0xFFFF_FFFF
        );
        if (this as u32).wrapping_add(0x584) != 0 {
            abi_call2!(
                0x8016_8D80,
                this + DaKameckForAirshipDemo::OFFSET_CHR_ANIM_584,
                0
            );
        }
        abi_call2!(
            0x8016_9D20,
            this + DaKameckForAirshipDemo::OFFSET_MODEL_544,
            0xFFFF_FFFF
        );
        abi_call2!(
            0x8006_9060,
            this + DaKameckForAirshipDemo::OFFSET_ALLOCATOR,
            0xFFFF_FFFF
        );
        abi_call2!(0x8009_5130, this, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Stores the state tag and applies the matching side effect.
///
/// `+0x6C4` always receives `mode`. Mode `0` and mode `1` both switch the actor
/// to the descriptor `0x8082BC44` through class slot `+0xD4`; mode `2` only sets
/// the `+0x6C0` word to `1`; any other value leaves the actor untouched.
///
/// # Original
/// - Ghidra: `FUN_806a9990` at `0x806A9990` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9990_FUN_806a9990.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, tag `+0x6C4`, flag `+0x6C0`.
/// * `mode` - the new tag.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One word store and, for `0`/`1`, one class virtual call; for `2`, a second
/// word store.
///
/// # Safety
/// The class vtable must be valid for modes `0` and `1`.
///
/// # Confidence
/// medium - Ghidra reports two unrecovered jump tables at `0x806A99C4` and
/// `0x806A99DC`; the recovered branches, the descriptor and both stores are
/// still literal, but the switch may have had more arms.
pub unsafe fn store_mode_apply_side_effect_806a9990(actor: usize, mode: i32) {
    DaKameckForAirshipDemo::at(actor).set_mode(mode);
    match mode {
        0 | 1 => {
            let change = actor_method(actor, 0xD4);
            abi_call2!(change, actor, crate::platform::rel(0x8082_BC44u32));
        }
        2 => {
            DaKameckForAirshipDemo::at(actor).set_mode2_flag(1);
        }
        _ => {}
    }
}

/// Returns the `+0x6C0` word.
///
/// # Original
/// - Ghidra: `FUN_806a99f0` at `0x806A99F0` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a99f0_FUN_806a99f0.c`
///
/// # Arguments
/// * `actor` - object whose `+0x6C0` word is read.
///
/// # Returns
/// The stored word.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be readable.
///
/// # Confidence
/// high - a single load.
pub unsafe fn get_mode2_flag_806a99f0(actor: usize) -> u32 {
    DaKameckForAirshipDemo::at(actor).mode2_flag()
}

/// Releases the two model holders and the optional third one, always returning
/// `1`.
///
/// Holders `+0x544` and `+0x5BC` always run their `+0x14` slot. The state
/// interface at `+0x394` is then asked whether the current state is
/// `0x8082BCC4`; only when it answers non-zero does the `+0x638` holder run its
/// `+0x14` slot.
///
/// # Original
/// - Ghidra: `FUN_806a9ea0` at `0x806A9EA0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9ea0_FUN_806a9ea0.c`
///
/// # Arguments
/// * `actor` - live `0x860` actor; holders `+0x544`, `+0x5BC`, `+0x638`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Two or three release calls through the holders' `+0x14` slots.
///
/// # Safety
/// All three holders and the `+0x394` interface must be live.
///
/// # Confidence
/// high - the three holders, the state descriptor and the `1` return are literal;
/// the state test reuses the interface shape recorded in [`actor_state_is`].
pub unsafe fn call_models_slot_14_806a9ea0(actor: usize) -> u32 {
    let model = DaKameckForAirshipDemo::at(actor).model_544() as usize;
    abi_call1!(RecDaKameckForAirshipDemoModel544::at(model).unk_14() as usize, actor + DaKameckForAirshipDemo::OFFSET_MODEL_544);
    let second = DaKameckForAirshipDemo::at(actor).model_5bc() as usize;
    abi_call1!(RecDaKameckForAirshipDemoModel5bc::at(second).unk_14() as usize, actor + DaKameckForAirshipDemo::OFFSET_MODEL_5BC);

    let interface = platform::read_u32(actor + DActorMultiState::OFFSET_STATE_MGR) as usize;
    let machine = abi_call1!(Rec806a9ea0Interface::at(interface).unk_28() as usize, actor + DActorMultiState::OFFSET_STATE_MGR) as usize;
    let matched = abi_call2!(
        object_method(machine, 0x18),
        machine,
        crate::platform::rel(0x8082_BCC4u32)
    );
    if matched != 0 {
        let third = DaKameckForAirshipDemo::at(actor).model_638() as usize;
        abi_call1!(RecDaKameckForAirshipDemoModel638::at(third).unk_14() as usize, actor + DaKameckForAirshipDemo::OFFSET_MODEL_638);
    }
    1
}

/// Applies the class animation frame reported by vtable slot `+0x2C0`.
///
/// The slot returns the frame as a `short`; it is sign-extended and handed to
/// `0x8015F4F0` together with the actor's animation block `+0x102` and the
/// caller's rate word.
///
/// # Original
/// - Ghidra: `FUN_806aa190` at `0x806AA190` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806aa190_FUN_806aa190.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, animation block `+0x102`.
/// * `rate` - second argument of `0x8015F4F0`, forwarded unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call and one animation-block update.
///
/// # Safety
/// The class vtable must be valid and `+0x102` must be a live animation block.
///
/// # Confidence
/// medium - the slot, the store and the sign extension are literal; the export
/// prints the virtual call without arguments, so the receiver is taken as `r3`
/// (the actor) and `rate`'s meaning stays `// unknown:`.
pub unsafe fn step_angle_y_to_slot_2c0_806aa190(actor: usize, rate: u32) {
    let frame = abi_call1!(actor_method(actor, 0x2C0), actor) as i16;
    abi_call3!(0x8015_F4F0, actor + DBaseActor::OFFSET_ANGLE + 0x2, frame as i32 as u32, rate);
}

/// Re-seeds a broom-rider's spawn position, model bindings and control fields.
///
/// The current position is copied from the stored spawn words (`+0x6B0`,
/// `+0x6B4`, `+0x6B8`) with a `+32.0` lift on the height, the two `fly` /
/// `fly_broom` animation bindings are rebuilt, and the final block overwrites
/// `+0xB4` with `-256.0`, `+0xDC..+0xE4` with `0.7` and re-places `+0xAC` at
/// `spawn_x + 32.0 + 0.5*480.0`.
///
/// # Original
/// - Ghidra: `FUN_806AAB90` at `0x806AAB90` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806aab90_FUN_806aab90.c`
///
/// # Arguments
/// * `this` - rider actor; spawn `+0x6B0..+0x6BC`, position `+0xAC..+0xB4`,
///   model `+0x540`/`+0x544`, bound animation `+0x584`, second pair
///   `+0x5BC`/`+0x5FC`, transform `+0x6C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x806A9F50(this)`, binds both clips through `0x8023A0B0` /
/// `0x801651F0`, sets their rates with `0x80169F80`/`0x801680E0`, seeds the
/// transform with `0x800E81C0`, and writes the state words `+0x360`, `+0x348`,
/// `+0x102`, `+0x124`, `+0x6BC`.
///
/// # Safety
/// `this` must be a fully constructed rider with both model slots present.
///
/// # Confidence
/// high - every constant is read from the REL: the `+32.0` lift is
/// `0x807CA524 (16.0) * 2.0`, where the `2.0` is the `0x43300000`/`xoris`
/// int→float magic minus `0x807CA550 = 4503601774854146.0`; `0x807CA54C =
/// -256.0`, `0x807CA4F0 = 0.7`, `0x807CA530 = 32.0`, `0x807CA534 = 0.5`,
/// `0x807CA510 = 480.0`, `0x807CA52C = 1.0`, `0x807CA514 = 0.0`. The export's
/// `(double)` casts are the missing prototypes.
pub unsafe fn da_kameck_for_airship_demo_initialize_state_demo2_begin(this: usize) {
    // observed: fmuls f0,f0,f1 with f0 = 16.0 and f1 = the magic-converted 2.0.
    let rise = platform::read_f32(crate::platform::rel(0x807C_A524)) * 2.0;

    DBaseActor::at(this as usize).pos().set_x(DaKameckForAirshipDemo::at(this as usize).base_x());
    DBaseActor::at(this as usize).pos().set_z(DaKameckForAirshipDemo::at(this as usize).base_z());
    DBaseActor::at(this as usize).pos().set_y(DaKameckForAirshipDemo::at(this as usize).base_y() + rise);
    DActor::at(this as usize).set_action_state(1);
    DActor::at(this as usize).set_facing(1);
    // observed: lbz at 0x8042C1A1 + extsb, then sth.
    DBaseActor::at(this as usize).angle().set_y(((platform::read_u8(0x8042_C1A1) as i8 as i32) as u16) as i16);
    DBaseActor::at(this as usize).set_draw_enabled(true);

    platform::in_frame(crate::platform::rel(0x806A_9F50u32), || init_records_and_x_speed_806a9f50(this));

    let zero = platform::read_f32(crate::platform::rel(0x807C_A514));
    let one = platform::read_f32(crate::platform::rel(0x807C_A52C));

    let mut fly = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, this + DaKameckForAirshipDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_39B8u32))]);
    abi_call4!(
        0x8016_51F0,
        this + DaKameckForAirshipDemo::OFFSET_CHR_ANIM_584,
        this + DaKameckForAirshipDemo::OFFSET_MODEL_544,
        fly.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(0x8016_9F80, zero, (this + DaKameckForAirshipDemo::OFFSET_MODEL_544) as u32, (this + DaKameckForAirshipDemo::OFFSET_CHR_ANIM_584) as u32);
    call_f32_u32(0x8016_80E0, one, (this + DaKameckForAirshipDemo::OFFSET_CHR_ANIM_584) as u32);

    let mut broom = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, this + DaKameckForAirshipDemo::OFFSET_RES_FILE, crate::platform::rel(0x807F_39BCu32))]);
    abi_call4!(
        0x8016_51F0,
        this + DaKameckForAirshipDemo::OFFSET_CHR_ANIM_5FC,
        this + DaKameckForAirshipDemo::OFFSET_MODEL_5BC,
        broom.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(0x8016_9F80, zero, (this + DaKameckForAirshipDemo::OFFSET_MODEL_5BC) as u32, (this + DaKameckForAirshipDemo::OFFSET_CHR_ANIM_5FC) as u32);
    call_f32_u32(0x8016_80E0, one, (this + DaKameckForAirshipDemo::OFFSET_CHR_ANIM_5FC) as u32);

    DaKameckForAirshipDemo::at(this as usize).set_unk_6bc(25);
    call_f32_u32x2(0x800E_81C0, one, (this + DaKameckForAirshipDemo::OFFSET_UNK_6C8) as u32, 2);

    DBaseActor::at(this as usize).pos().set_z(platform::read_f32(crate::platform::rel(0x807C_A54C)));
    let flat = platform::read_f32(crate::platform::rel(0x807C_A4F0));
    DBaseActor::at(this as usize).scale().set_x(flat);
    DBaseActor::at(this as usize).scale().set_y(flat);
    DBaseActor::at(this as usize).scale().set_z(flat);
    let lift = platform::read_f32(crate::platform::rel(0x807C_A530))
        + platform::read_f32(crate::platform::rel(0x807C_A534)) * platform::read_f32(crate::platform::rel(0x807C_A510));
    DBaseActor::at(this as usize).pos().set_x(DaKameckForAirshipDemo::at(this as usize).base_x() + lift);
}

/// Seeds the rider's three effect entries and its vertical timer.
///
/// Called by [`da_kameck_for_airship_demo_initialize_state_demo2_begin`] as `0x806A_9F50(this)`. The export prints a `void`
/// prototype because the receiver arrives through the `0x802DCD74`
/// save-register thunk. Three `0x18`-stride entries starting at `+0x6FC` get
/// their position triples seeded, the live count `+0x6F8` is bumped per entry
/// as each is registered with `0x802BE800`, the timing record at `+0x6C8` is
/// sealed with `0x800E81A0`, and `+0xE8` receives `-(32.0 + 0.5*480.0)/35.0`.
///
/// # Original
/// - Ghidra: `FUN_806a9f50` at `0x806A_9F50` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9f50_FUN_806a9f50.c`
///
/// # Arguments
/// * `this` - live rider actor; entry table header `+0x6EC`, count `+0x6F8`,
///   entries `+0x6FC` (stride `0x18`), timing record `+0x6C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Nine float stores, three `0x802BE800` registrations, one `0x800E81A0`
/// timing seal and the `+0xE8` timer store. The `0x802DCD74`/`0x802DCDC0`
/// prologue/epilogue pseudo-calls are omitted.
///
/// # Safety
/// `this` must be a fully constructed rider with `+0x6C8..+0x740` writable.
///
/// # Confidence
/// high - every seed comes from the `0x807CA4E8` table: entry 0 is
/// `(+64.0, -1.0, 0.0)`, entry 1 is `(+16.0, 0.0, +35.0)`, entry 2 is
/// `(+64.0, +1.0, +70.0)`; the timer is `0x807CA530 (32.0) + 0x807CA534 (0.5) *
/// 0x807CA510 (480.0) = 272.0`, negated and divided by `0x807CA518 (35.0)`.
pub unsafe fn init_records_and_x_speed_806a9f50(this: usize) {
    DaKameckForAirshipDemo::at(this as usize).set_unk_710(platform::read_f32(crate::platform::rel(0x807C_A514)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_728(platform::read_f32(crate::platform::rel(0x807C_A518)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_740(platform::read_f32(crate::platform::rel(0x807C_A51C)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_708(platform::read_f32(crate::platform::rel(0x807C_A520)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_720(platform::read_f32(crate::platform::rel(0x807C_A524)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_738(platform::read_f32(crate::platform::rel(0x807C_A520)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_70c(platform::read_f32(crate::platform::rel(0x807C_A528)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_724(platform::read_f32(crate::platform::rel(0x807C_A514)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_73c(platform::read_f32(crate::platform::rel(0x807C_A52C)));

    let mut entry = this + DaKameckForAirshipDemo::OFFSET_ENTRIES;
    for _ in 0..3 {
        abi_call2!(0x802B_E800, this + DaKameckForAirshipDemo::OFFSET_UNK_6EC, entry);
        entry += 0x18;
        DaKameckForAirshipDemo::at(this as usize).set_entry_count(DaKameckForAirshipDemo::at(this as usize).entry_count() + 1);
    }
    call_f32x2_u32(
        0x800E_81A0,
        DaKameckForAirshipDemo::at(this as usize).unk_710(),
        DaKameckForAirshipDemo::at(this as usize).unk_740(),
        (this + DaKameckForAirshipDemo::OFFSET_UNK_6C8) as u32,
    );

    // observed: fneg then `fdivs f0,f1,f0` on the 0.5/480.0/32.0/35.0 words.
    DBaseActor::at(this as usize).speed().set_x(-(platform::read_f32(crate::platform::rel(0x807C_A530))
            + platform::read_f32(crate::platform::rel(0x807C_A534)) * platform::read_f32(crate::platform::rel(0x807C_A510)))
            / platform::read_f32(crate::platform::rel(0x807C_A518)));
}

/// Re-seeds the rider's three effect entries from the live flight state.
///
/// Sibling of [`init_records_and_x_speed_806a9f50`]: same entry table, count, registration loop and
/// timing seal, but the middle entry reuses `16.0 * -3.0` as its X and derives
/// its Z from the live height `+0x858` and the spawn height `+0x6B0`. The
/// vertical timer is reset to `8.0`.
///
/// # Original
/// - Ghidra: `FUN_806aa040` at `0x806A_A040` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806aa040_FUN_806aa040.c`
///
/// # Arguments
/// * `this` - live rider actor; legal fields `+0x6B0`, `+0x858`, entry table
///   `+0x6EC`/`+0x6F8`/`+0x6FC`, timing record `+0x6C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Nine float stores, three `0x802BE800` registrations, one `0x800E81A0`
/// timing seal and the `+0xE8` timer store. The `0x802DCD74`/`0x802DCDC0`
/// prologue/epilogue pseudo-calls are omitted.
///
/// # Safety
/// `this` must be a live rider with `+0x6C8..+0x858` readable/writable.
///
/// # Confidence
/// high - the Ghidra `fVar6 * fVar3` at `+0x720` is `0x807CA524 (16.0) *
/// 0x807CA508 (-3.0)`; the raw words re-load `f3` from `0x807CA524` at
/// `0x806AA0A8` right before the `fmuls`. The derived entry is
/// `(+0x858 - (+0x6B0 - (32.0 + 0.5*480.0))) / 8.0` with `0x807CA504 = 8.0`.
pub unsafe fn reinit_records_and_x_speed_806aa040(this: usize) {
    let span = platform::read_f32(crate::platform::rel(0x807C_A530))
        + platform::read_f32(crate::platform::rel(0x807C_A534)) * platform::read_f32(crate::platform::rel(0x807C_A510));

    DaKameckForAirshipDemo::at(this as usize).set_unk_710(platform::read_f32(crate::platform::rel(0x807C_A514)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_740(platform::read_f32(crate::platform::rel(0x807C_A538)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_708(platform::read_f32(crate::platform::rel(0x807C_A520)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_720(platform::read_f32(crate::platform::rel(0x807C_A524)) * platform::read_f32(crate::platform::rel(0x807C_A508)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_738(platform::read_f32(crate::platform::rel(0x807C_A520)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_70c(platform::read_f32(crate::platform::rel(0x807C_A528)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_724(platform::read_f32(crate::platform::rel(0x807C_A514)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_728((DaKameckForAirshipDemo::at(this as usize).unk_858() - (DaKameckForAirshipDemo::at(this as usize).base_x() - span))
            / platform::read_f32(crate::platform::rel(0x807C_A504)));
    DaKameckForAirshipDemo::at(this as usize).set_unk_73c(platform::read_f32(crate::platform::rel(0x807C_A52C)));

    let mut entry = this + DaKameckForAirshipDemo::OFFSET_ENTRIES;
    for _ in 0..3 {
        abi_call2!(0x802B_E800, this + DaKameckForAirshipDemo::OFFSET_UNK_6EC, entry);
        entry += 0x18;
        DaKameckForAirshipDemo::at(this as usize).set_entry_count(DaKameckForAirshipDemo::at(this as usize).entry_count() + 1);
    }
    call_f32x2_u32(
        0x800E_81A0,
        DaKameckForAirshipDemo::at(this as usize).unk_710(),
        DaKameckForAirshipDemo::at(this as usize).unk_740(),
        (this + DaKameckForAirshipDemo::OFFSET_UNK_6C8) as u32,
    );

    DBaseActor::at(this as usize).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_A504)));
}


/// Allocates `0x860` bytes and forwards to [`da_kameck_for_airship_demo_da_kameck_for_airship_demo_c`].
///
/// # Original
/// `FUN_806A96D0`, `0x806a96d0`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a96d0_FUN_806a96d0.c`.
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
/// Calls [`da_kameck_for_airship_demo_da_kameck_for_airship_demo_c`] with the freshly allocated object.
///
/// # Safety
/// The allocator and [`da_kameck_for_airship_demo_da_kameck_for_airship_demo_c`]'s dependencies must be ready.
///
/// # Confidence
/// high - the allocation size and the forwarded call are explicit.
pub unsafe fn da_kameck_for_airship_demo_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x860) as usize;
    if actor != 0 {
        platform::in_frame(crate::platform::rel(0x806A_9740u32), || da_kameck_for_airship_demo_da_kameck_for_airship_demo_c(actor));
    }
    actor
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806a9700` at `0x806A9700` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9700_FUN_806a9700.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806a9700() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806a9710` at `0x806A9710` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9710_FUN_806a9710.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806a9710() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806a9720` at `0x806A9720` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9720_FUN_806a9720.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806a9720() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806a9730` at `0x806A9730` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9730_FUN_806a9730.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806a9730() -> u32 {
    0x8037_7A04
}

/// Destroys one registered `daKameckForAirshipDemo_c` state object of vtable
/// `0x807F3ED8`.
///
/// # Original
/// - Ghidra: `FUN_806ab340` at `0x806AB340` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806ab340_FUN_806ab340.c`
///
/// # Arguments
/// * `state` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object; `free` must describe the
/// allocator that owns it.
///
/// # Confidence
/// high - same 92-byte variant as [`destroy_state_object_806a8210`] (redundant inner null
/// re-test at `0x806AB364`). Class attribution inferred from the
/// `daKameckForAirshipDemo_c::StateID_Demo2Begin` string at `0x807F3EA0`.
pub unsafe fn destroy_state_object_806ab340(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Compares the part of two names after the first `:` separator.
///
/// # Original
/// - Ghidra: `FUN_806ab560` at `0x806AB560` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ab560_FUN_806ab560.c`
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
pub unsafe fn compare_name_suffix_806ab560(object: usize, name: usize) -> bool {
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
/// Sibling of [`find_ancestor_with_child_806990b0`]; identical raw words with this address as the
/// recursive tail.
///
/// # Original
/// - Ghidra: `FUN_806ab480` at `0x806A_B480` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ab480_FUN_806ab480.c`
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
pub unsafe fn find_ancestor_with_child_806ab480(mut object: usize) -> usize {
    let mut level = 0;
    while level < 5 {
        let child = Rec806ab480Object::at(object).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return object;
        }
        object = Rec806ab480Object::at(object).unk_30() as usize;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x806A_B480u32), || find_ancestor_with_child_806ab480(object))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806ab620` at `0x806AB620` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ab620_FUN_806ab620.c`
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
/// - Ghidra: `FUN_806ab620` at `0x806AB620` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ab620_FUN_806ab620.c`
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
pub unsafe fn call_interface_slot_18_806ab620(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806ab650` at `0x806AB650` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ab650_FUN_806ab650.c`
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
/// - Ghidra: `FUN_806ab650` at `0x806AB650` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ab650_FUN_806ab650.c`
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
pub unsafe fn call_interface_slot_24_806ab650(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
