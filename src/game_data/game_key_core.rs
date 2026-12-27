//! `dGameKeyCore_c`: one controller's buttons, tilt and shake, read once per
//! frame (8 functions, `0x800B5B00..0x800B6450`).
//!
//! `dGameKey_c` ([`super::game_key`]) owns one core per pad channel. Start at
//! [`game_key_core_read`] (`dGameKeyCore_c::read`): it copies the last frame's
//! values to the `prev_*` fields, reads the pad (or a demo's recorded input),
//! turns buttons into the game's sideways-remote layout, then works out
//! triggers, auto-repeat, tilt and shake. Layout:
//! `layouts/ui/dGameKeyCore_c.json`.

#![allow(unused_imports)]

use crate::game::layouts::{DemoInputRecordsData, PadRecordsData};
use crate::game::layouts::{DGameKeyCore, Vec2, Vec3};
use crate::game::stage::*;
// Names for the tables `read` uses (the values live in `game/stage.rs`).
use crate::game::stage::{
    W75_ACTOR_ROW_TABLE as PAD_RECORDS, W75_F_5B90_A as F_ZERO, W75_F_5B90_B as F_ONE,
    W75_F_5B90_C as F_MINUS_ONE, W75_G_STATE_DESCRIPTORS as PAD_MANAGER,
    W94_ACTOR_STATE_TABLE as DEMO_INPUT_RECORDS, W94_F_ANGLE_SCALE as F_ANGLE_PER_G,
    W94_F_MAGNITUDE_FLOOR as F_REST_LENGTH, W94_F_MIN_MAGNITUDE as F_REST_THRESHOLD,
    W94_F_MOVE_EPSILON as F_SHAKE_THRESHOLD, W94_T_ROW_SCALE as PAD_EXTRA_POINTS,
};
use crate::game::layouts::{GameKeyVec};
use crate::game::layouts::{UirGameKeyCoreController};
use crate::game::layouts::{UirGameKeyCoreTo};
use crate::game::layouts::{GameKeyCoreRow4};

/// `dGameKeyCore_c`'s vtable.
const VTABLE_GAME_KEY_CORE: u32 = 0x8031_5610;
/// Bytes per pad channel in [`PAD_EXTRA_POINTS`].
const PAD_EXTRA_STRIDE: usize = 0x18;
/// `sqrt` (a branch thunk to `0x802E8620`).
const SQRT: usize = 0x802E_8868;
/// `sLib::addCalcAngle`-style smoothing: `(angle*, target, divisor, max_step, min_step)`.
const ADD_CALC_ANGLE: usize = 0x8015_F200;

/// `remote_mode`: the remote held sideways; buttons are used as they are.
const MODE_SIDEWAYS: i32 = 0;
/// `remote_mode`: remote plus Nunchuk, held upright.
const MODE_NUNCHUK: i32 = 1;

// Pad record (one per channel, pointed to from `PAD_RECORDS`): offsets read here.
/// Held buttons this frame.
const PAD_DOWN_BUTTONS: usize = 0x18;
/// Buttons that went down this frame.
const PAD_TRIGGER_BUTTONS: usize = 0x1C;
/// Acceleration (`x, y, z`).
const PAD_ACCEL: usize = 0x24;
/// unknown: a pair of floats copied to `unk_74`.
const PAD_UNK_4C: usize = 0x4C;
/// Vertical-plane acceleration (`x, y`).
const PAD_ACCEL_VERTICAL: usize = 0x6C;

// Demo input record (pointed to from `DEMO_INPUT_RECORDS`): offsets read here.
const DEMO_FLAGS: usize = 0x64;
/// Flag: the record also supplies the previous frame's buttons.
const DEMO_HAS_PREV_DOWN: u32 = 0x1000_0000;
const DEMO_DOWN: usize = 0x6C;
const DEMO_PREV_DOWN: usize = 0x70;
const DEMO_ACCEL: usize = 0x78;
const DEMO_ACCEL_VERTICAL: usize = 0x84;
const DEMO_UNK_5C: usize = 0x8C;
const DEMO_UNK_6C: usize = 0x94;
const DEMO_ANGLE: usize = 0x9C;

// Wii Remote button bits (`WPAD_BUTTON_*`), plus the Nunchuk stick's four
// emulated bits above them.
const LEFT: u32 = 0x0001;
const RIGHT: u32 = 0x0002;
const DOWN: u32 = 0x0004;
const UP: u32 = 0x0008;
const PLUS: u32 = 0x0010;
const BUTTON_2: u32 = 0x0100;
const BUTTON_1: u32 = 0x0200;
const BUTTON_B: u32 = 0x0400;
const BUTTON_A: u32 = 0x0800;
const MINUS: u32 = 0x1000;
const BUTTON_Z: u32 = 0x2000;
const BUTTON_C: u32 = 0x4000;
const HOME: u32 = 0x8000;
const DPAD: u32 = LEFT | RIGHT | DOWN | UP;
const STICK_UP: u32 = 0x1_0000;
const STICK_DOWN: u32 = 0x2_0000;
const STICK_LEFT: u32 = 0x4_0000;
const STICK_RIGHT: u32 = 0x8_0000;

/// Calibration values of [`game_key_core_set_shake_y`] (`setShakeY`), in samples/frames.
const SHAKE_SAMPLES: u8 = 4;
const SHAKE_STILL_LIMIT: u8 = 2;
const SHAKE_COOLDOWN_FRAMES: u8 = 5;

/// Constructs a core for pad `channel`
/// (`dGameKeyCore_c::dGameKeyCore_c`) and clears its input state.
///
/// # Original
/// - `0x800B5B00` (72 bytes).
///
/// # Arguments
/// - `this`: `0x94` bytes of storage.
/// - `channel`: pad channel, `0..4`.
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this` must be a writable core.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn game_key_core_construct(this: usize, channel: u32) -> usize {
    let core = DGameKeyCore::at(this);
    write_u32(this + DGameKeyCore::OFFSET_VPTR, VTABLE_GAME_KEY_CORE);
    core.set_channel(channel);
    core.set_remote_mode(MODE_SIDEWAYS);
    game_key_core_all_clear(this);
    this
}

/// Resets every input field: no buttons, the remote at rest (1 g down the y
/// axis), no shake (`dGameKeyCore_c::allclear`).
///
/// # Original
/// - `0x800B5B90` (180 bytes).
///
/// # Arguments
/// - `this`: the core.
///
/// # Safety
/// `this` must be a writable core.
///
/// # Confidence
/// high - every store checked against the listing.
pub unsafe fn game_key_core_all_clear(this: usize) {
    let zero = read_f32(F_ZERO);
    let one = read_f32(F_ONE);
    let minus_one = read_f32(F_MINUS_ONE);
    let core = DGameKeyCore::at(this);
    core.set_raw_down(0);
    core.set_down(0);
    core.set_trigger(0);
    core.set_repeat(0);
    core.set_repeat_timer(0);
    core.set_repeat_delay(16);
    core.set_repeat_interval(8);
    core.set_forced_trigger(0);
    core.accel().set_x(zero);
    core.accel().set_y(minus_one);
    core.accel().set_z(zero);
    core.accel_vertical().set_x(one);
    core.accel_vertical().set_y(zero);
    core.unk_5c().set_x(zero);
    core.unk_5c().set_y(zero);
    core.unk_6c().set_x(zero);
    core.unk_6c().set_y(zero);
    core.unk_74().set_x(one);
    core.unk_74().set_y(zero);
    core.set_accel_length(one);
    core.set_shake_cooldown(0);
    core.set_shake_count(0);
    core.set_still_count(0);
    core.set_shake(0);
    core.set_forced_shake(0);
    core.set_acc_vertical_angle(0);
    core.set_prev_raw_down(0);
    core.set_prev_down(0);
    core.prev_accel().set_x(zero);
    core.prev_accel().set_y(minus_one);
    core.prev_accel().set_z(zero);
    core.prev_accel_vertical().set_x(one);
    core.prev_accel_vertical().set_y(zero);
    core.unk_64().set_x(zero);
    core.unk_64().set_y(zero);
    core.unk_7c().set_x(one);
    core.unk_7c().set_y(zero);
    core.set_prev_accel_length(one);
}

/// Returns the tilt angle in the high half of a word
/// (`dGameKeyCore_c::getAccVerticalAngleX`).
///
/// # Original
/// - `0x800B5C50` (12 bytes).
///
/// # Arguments
/// - `this`: the core.
///
/// # Returns
/// `acc_vertical_angle << 16`.
///
/// # Safety
/// `this` must be a live core.
///
/// # Confidence
/// high - `lhz` and `rlwinm`.
pub unsafe fn game_key_core_acc_vertical_angle_x(this: usize) -> u32 {
    (DGameKeyCore::at(this).acc_vertical_angle() as u16 as u32) << 16
}

/// Turns raw pad bits into the game's button layout
/// (`dGameKeyCore_c::setConfigKey`).
///
/// The game works in sideways-remote terms. In the two upright modes the D-pad
/// and Nunchuk stick are rotated a quarter turn and the face buttons are moved
/// onto the sideways ones; in every other mode `raw` is returned as it is.
///
/// # Original
/// - `0x800B6080` (280 bytes).
///
/// # Arguments
/// - `this`: the core, for its `remote_mode`.
/// - `raw`: pad bits.
///
/// # Returns
/// The game's button bits.
///
/// # Safety
/// `this` must be a live core.
///
/// # Confidence
/// high - checked against the listing; the button names are the SDK's bits.
pub unsafe fn game_key_core_set_config_key(this: usize, raw: u32) -> u32 {
    let mode = DGameKeyCore::at(this).remote_mode();
    if mode <= MODE_SIDEWAYS || mode >= 3 {
        return raw;
    }
    let mut source = raw;
    let mut out = raw & (MINUS | HOME | PLUS);
    if (source & (STICK_UP | STICK_DOWN | STICK_LEFT | STICK_RIGHT)) != 0 {
        source &= !DPAD;
    }
    if (source & (LEFT | STICK_LEFT)) != 0 {
        out |= UP;
    } else if (source & (RIGHT | STICK_RIGHT)) != 0 {
        out |= DOWN;
    }
    if (source & (DOWN | STICK_DOWN)) != 0 {
        out |= LEFT;
    } else if (source & (UP | STICK_UP)) != 0 {
        out |= RIGHT;
    }
    if (source & (BUTTON_C | BUTTON_1 | BUTTON_2)) != 0 {
        out |= BUTTON_A;
    }
    if mode == MODE_NUNCHUK {
        if (source & BUTTON_B) != 0 {
            out |= BUTTON_B | BUTTON_1;
        }
        if (source & BUTTON_Z) != 0 {
            out |= BUTTON_Z | BUTTON_1;
        }
        if (source & BUTTON_A) != 0 {
            out |= BUTTON_2;
        }
    } else {
        if (source & BUTTON_A) != 0 {
            out |= BUTTON_B | BUTTON_1;
        }
        if (source & (BUTTON_B | BUTTON_Z)) != 0 {
            out |= BUTTON_2;
        }
    }
    out
}

/// Tells whether any button in `mask` went down this frame, read as a menu
/// would (`dGameKeyCore_c::triggerAnyMenu`).
///
/// It briefly takes `remote_mode` from the pad manager, so it works before
/// `read` has run, and restores it.
///
/// # Original
/// - `0x800B63A0` (176 bytes).
///
/// # Arguments
/// - `this`: the core.
/// - `mask`: button bits to look for.
///
/// # Returns
/// `1` when a masked button was pressed, else `0`.
///
/// # Safety
/// The pad manager and pad records must be initialised.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn game_key_core_trigger_any_menu(this: usize, mask: u32) -> u32 {
    let core = DGameKeyCore::at(this);
    let saved_mode = core.remote_mode();
    let channel = core.channel() as usize;
    set_remote_mode_from_pad(core, channel);
    let record = PadRecordsData::at(PAD_RECORDS).unk_0(channel as usize) as usize;
    let pressed = game_key_core_set_config_key(this, read_u32(record + PAD_TRIGGER_BUTTONS)) & mask;
    core.set_remote_mode(saved_mode);
    u32::from(pressed != 0)
}

/// Sets `remote_mode` from the pad manager's kind for `channel`; other kinds
/// leave it unchanged.
unsafe fn set_remote_mode_from_pad(core: DGameKeyCore, channel: usize) {
    let manager = read_u32(PAD_MANAGER) as usize;
    let controller = GameKeyCoreRow4::at(manager + channel * 4).unk_4() as usize;
    let controller_fields = UirGameKeyCoreController::at(controller);
    match controller_fields.unk_10() {
        0 => core.set_remote_mode(MODE_SIDEWAYS),
        1 => core.set_remote_mode(MODE_NUNCHUK),
        _ => {}
    }
}

/// Reads this frame's input (`dGameKeyCore_c::read`).
///
/// Last frame's values move to `prev_*`, then the buttons and motion come from
/// the demo's recorded input when there is one, otherwise from the pad. Then it
/// derives `trigger` and `repeat`, the tilt angle, the acceleration length and
/// shake.
///
/// # Original
/// - `0x800B5C60` (`0x420` bytes).
///
/// # Arguments
/// - `this`: the core.
///
/// # Safety
/// The pad manager and records must be initialised.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn game_key_core_read(this: usize) {
    let core = DGameKeyCore::at(this);
    core.set_prev_raw_down(core.raw_down());
    core.set_prev_down(core.down());
    copy_vec3(core.prev_accel(), core.accel());
    copy_vec2(core.prev_accel_vertical(), core.accel_vertical());
    copy_vec2(core.unk_64(), core.unk_5c());
    copy_vec2(core.unk_7c(), core.unk_74());
    core.set_prev_accel_length(core.accel_length());

    let channel = core.channel() as usize;
    let demo = DemoInputRecordsData::at(DEMO_INPUT_RECORDS).unk_0(channel as usize) as usize;
    if demo == 0 {
        set_remote_mode_from_pad(core, channel);
        let record = PadRecordsData::at(PAD_RECORDS).unk_0(channel as usize) as usize;
        core.set_raw_down(read_u32(record + PAD_DOWN_BUTTONS) & 0x7fff_ffff);
        copy_vec3_at(core.accel(), record + PAD_ACCEL);
        copy_vec2_at(core.accel_vertical(), record + PAD_ACCEL_VERTICAL);
        let extra = PAD_EXTRA_POINTS + channel * PAD_EXTRA_STRIDE;
        copy_vec2_at(core.unk_5c(), extra);
        copy_vec2_at(core.unk_6c(), extra + 8);
    } else {
        core.set_remote_mode(MODE_SIDEWAYS);
        if (read_u32(demo + DEMO_FLAGS) & DEMO_HAS_PREV_DOWN) != 0 {
            core.set_prev_raw_down(read_u32(demo + DEMO_PREV_DOWN));
        }
        core.set_raw_down(read_u32(demo + DEMO_DOWN));
        copy_vec3_at(core.accel(), demo + DEMO_ACCEL);
        copy_vec2_at(core.accel_vertical(), demo + DEMO_ACCEL_VERTICAL);
        copy_vec2_at(core.unk_5c(), demo + DEMO_UNK_5C);
        copy_vec2_at(core.unk_6c(), demo + DEMO_UNK_6C);
    }

    let record = PadRecordsData::at(PAD_RECORDS).unk_0(channel as usize) as usize;
    copy_vec2_at(core.unk_74(), record + PAD_UNK_4C);

    let previous = game_key_core_set_config_key(this, core.prev_raw_down());
    core.set_prev_down(previous);
    let current = game_key_core_set_config_key(this, core.raw_down());
    core.set_down(current);
    core.set_trigger(current & (current ^ previous));

    // Upright modes: swap the x and z axes so motion reads as sideways.
    if (core.remote_mode() as u32).wrapping_sub(1) < 2 {
        let x = core.accel().x();
        core.accel().set_x(core.accel().z());
        core.accel().set_z(x);
    }

    core.set_repeat(0);
    let mut bit = 0u32;
    while bit < 4 {
        w94_input_bit(this, bit);
        w94_input_bit(this, bit + 1);
        bit += 2;
    }

    crate::platform::in_frame(0x800B_61A0, || game_key_core_update_angle(this));

    let z = core.accel().z();
    let x = core.accel().x();
    let y = core.accel().y();
    let squared = z * z + (x * x + y * y);
    let length = w94_call_f64_ret(SQRT, squared as f64) as f32;
    core.set_accel_length(length);
    if length < read_f32(F_REST_THRESHOLD) {
        core.set_accel_length(read_f32(F_REST_LENGTH));
    }

    game_key_core_set_shake_y(this);

    let forced = core.forced_trigger();
    if forced != 0 {
        core.set_forced_trigger(0);
        core.set_trigger(core.trigger() | forced);
    }
    if core.forced_shake() != 0 {
        core.set_shake(core.forced_shake());
        core.set_forced_shake(0);
    }
}

/// Copies `from` into `to`, three words.
unsafe fn copy_vec3(to: Vec3, from: Vec3) {
    copy_vec3_at(to, from.addr as usize);
}

/// Copies the three words at address `from` into `to`.
unsafe fn copy_vec3_at(to: Vec3, from: usize) {
    let from_view = GameKeyVec::at(from);
    let to = to.addr as usize;
    let to_fields = UirGameKeyCoreTo::at(to);
    to_fields.set_unk_0(from_view.unk_0());
    to_fields.set_unk_4(from_view.unk_4());
    to_fields.set_unk_8(from_view.unk_8());
}

/// Copies `from` into `to`, two words.
unsafe fn copy_vec2(to: Vec2, from: Vec2) {
    copy_vec2_at(to, from.addr as usize);
}

/// Copies the two words at address `from` into `to`.
unsafe fn copy_vec2_at(to: Vec2, from: usize) {
    let from_view = GameKeyVec::at(from);
    let to = to.addr as usize;
    let to_fields = UirGameKeyCoreTo::at(to);
    to_fields.set_unk_0(from_view.unk_0());
    to_fields.set_unk_4(from_view.unk_4());
}

/// Updates `acc_vertical_angle`, the tilt as a binary angle.
///
/// Sideways it is `accel_vertical.y` times 16384 (1 g = 90 degrees); upright it
/// is smoothed towards `-accel.z`. A demo record supplies it directly.
///
/// # Original
/// - `0x800B61A0` (164 bytes).
///
/// # Arguments
/// - `this`: the core.
///
/// # Safety
/// `this` must be a live core.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn game_key_core_update_angle(this: usize) {
    let core = DGameKeyCore::at(this);
    let demo = read_u32(DEMO_INPUT_RECORDS + core.channel() as usize * 4) as usize;
    if demo == 0 {
        let scale = read_f32(F_ANGLE_PER_G);
        if core.remote_mode() == MODE_SIDEWAYS {
            let angle = scale * core.accel_vertical().y();
            core.set_acc_vertical_angle(angle as i32 as i16);
        } else {
            let target = scale * -core.accel().z();
            platform::call5(
                ADD_CALC_ANGLE,
                (this + DGameKeyCore::OFFSET_ACC_VERTICAL_ANGLE) as u32,
                target as i32 as i16 as i32 as u32,
                10,
                0x1000,
                0,
            );
        }
    } else {
        core.set_acc_vertical_angle(read_u16(demo + DEMO_ANGLE) as i16);
    }
}

/// Sets `shake` when the remote is shaken (`dGameKeyCore_c::setShakeY`).
///
/// A sample counts when the y axis changed by at least 0.28 g since the last
/// frame. Four counted samples where y moved at least as much as z, or z no
/// more than x, give one shake and a five frame cooldown. Three still samples
/// forget the count. A demo record supplies the flag directly.
///
/// # Original
/// - `0x800B6250` (328 bytes).
///
/// # Arguments
/// - `this`: the core.
///
/// # Safety
/// `this` must be a live core.
///
/// # Confidence
/// high - checked against the listing.
pub unsafe fn game_key_core_set_shake_y(this: usize) {
    let core = DGameKeyCore::at(this);
    let demo =
        read_u32((DEMO_INPUT_RECORDS as u32).wrapping_add(core.channel().wrapping_mul(4)) as usize)
            as usize;
    if demo != 0 {
        core.set_shake(((read_u32(demo + DEMO_FLAGS) >> 29) & 1) as u8);
        return;
    }
    if core.shake_cooldown() != 0 {
        core.set_shake_cooldown(core.shake_cooldown().wrapping_sub(1));
        core.set_shake(0);
        return;
    }
    let dy = (core.accel().y() - core.prev_accel().y()).abs();
    let dz = (core.accel().z() - core.prev_accel().z()).abs();
    if !(dy < read_f32(F_SHAKE_THRESHOLD)) {
        let count = core.shake_count().wrapping_add(1);
        core.set_shake_count(count);
        if (count as i8) < SHAKE_SAMPLES as i8 {
            core.set_shake(0);
        } else if !(dz > dy && dz > (core.accel().x() - core.prev_accel().x()).abs()) {
            core.set_shake_cooldown(SHAKE_COOLDOWN_FRAMES);
            core.set_shake_count(0);
            core.set_shake(1);
        } else {
            core.set_shake(0);
        }
    } else {
        if core.shake_count() != 0 {
            let still = core.still_count().wrapping_add(1);
            core.set_still_count(still);
            if (still as i8) > SHAKE_STILL_LIMIT as i8 {
                core.set_still_count(0);
                core.set_shake_count(0);
            }
        }
        core.set_shake(0);
    }
}
