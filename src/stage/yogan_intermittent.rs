//! `daYoganIntermittent_c`: 19 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SResLookupEntryS;
use crate::game::layouts::{DActor, DBaseActor, DaYoganIntermittent, FBase};
use crate::game::bases::*;


/// Enters the firepillar's rising phase.
///
/// # Original
/// - Ghidra: `FUN_807a2530` at `0x807A2530` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a2530_FUN_807a2530.c`
///
/// # Arguments
/// * `actor` - firepillar actor; velocity `+0x148`, rotation `+0x16C`,
///   size `+0x170`, vertical speed `+0xE0`, timer `+0x49C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies `0x8008C380` to the velocity block, writes `0x807D03AC`/`0x807D0388`
/// into the rotation/size pair, zeroes `+0xE0` and arms a `0x3C`-frame timer.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - every offset and both constants are literal.
pub unsafe fn da_yogan_intermittent_initialize_state_appear(actor: usize) {
    let yogan_intermittent = DaYoganIntermittent::at(actor);
    abi_call1!(0x8008_C380, actor + DActor::OFFSET_CC);
    yogan_intermittent.set_unk_16c(platform::read_u32(crate::platform::rel(0x807D_03AC)));
    let zero = platform::read_u32(crate::platform::rel(0x807D_0388));
    yogan_intermittent.set_unk_170(zero);
    crate::game::layouts::RecDaYoganIntermittentInitializeStateAppearActor::at(actor as usize).set_scale( zero);
    crate::game::layouts::RecDaYoganIntermittentInitializeStateAppearActor::at(actor as usize).set_unk_49c( 0x3C);
}

/// Counts the firepillar's rising timer down and switches state at zero.
///
/// # Original
/// - Ghidra: `FUN_807a25a0` at `0x807A25A0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a25a0_FUN_807a25a0.c`
///
/// # Arguments
/// * `actor` - firepillar actor; timer `+0x49C`, position `+0xAC`, state
///   object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements the timer. At zero it queues sound `0x309` through `0x80198C30`
/// and dispatches state `0x80832FA0` on the `+0x394` object.
///
/// # Safety
/// `actor` must be live and `+0x394` initialised when the timer expires.
///
/// # Confidence
/// high - the timer, the sound id and the state pointer are literal.
pub unsafe fn da_yogan_intermittent_execute_state_appear(actor: usize) {
    let yogan_intermittent = DaYoganIntermittent::at(actor);
    let timer = yogan_intermittent.unk_49c() - 1;
    yogan_intermittent.set_unk_49c(timer);
    if timer == 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x309,
            position.as_mut_ptr() as u32,
            0
        );
        vmethod1(actor + DaYoganIntermittent::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_2FA0));
    }
}

/// Enters the firepillar's long falling phase.
///
/// # Original
/// - Ghidra: `FUN_807a2630` at `0x807A2630` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a2630_FUN_807a2630.c`
///
/// # Arguments
/// * `actor` - firepillar actor; velocity `+0x148`, rotation `+0x16C`,
///   size `+0x170`, vertical speed `+0xE0`, timer `+0x49C`, counter
///   `+0x4B8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`da_yogan_intermittent_initialize_state_appear`] but arms `0x96` frames and clears the halfword
/// counter at `+0x4B8`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - every offset and both constants are literal.
pub unsafe fn da_yogan_intermittent_initialize_state_wait(actor: usize) {
    let yogan_intermittent = DaYoganIntermittent::at(actor);
    abi_call1!(0x8008_C380, actor + DActor::OFFSET_CC);
    yogan_intermittent.set_unk_16c(platform::read_u32(crate::platform::rel(0x807D_03AC)));
    let zero = platform::read_u32(crate::platform::rel(0x807D_0388));
    yogan_intermittent.set_unk_170(zero);
    crate::game::layouts::RecDaYoganIntermittentInitializeStateWaitActor::at(actor as usize).set_scale( zero);
    crate::game::layouts::RecDaYoganIntermittentInitializeStateWaitActor::at(actor as usize).set_unk_49c( 0x96);
    yogan_intermittent.set_unk_4b8(0);
}

/// Counts the firepillar's falling timer down and switches state at zero.
///
/// # Original
/// - Ghidra: `FUN_807a26a0` at `0x807A26A0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a26a0_FUN_807a26a0.c`
///
/// # Arguments
/// * `actor` - firepillar actor; timer `+0x49C`, position `+0xAC`, state
///   object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements the timer. At zero it queues sound `0x309` and dispatches state
/// `0x80832FA0` on the `+0x394` object.
///
/// # Safety
/// `actor` must be live and `+0x394` initialised when the timer expires.
///
/// # Confidence
/// high - the body is byte-for-byte the same shape as [`da_yogan_intermittent_execute_state_appear`].
pub unsafe fn da_yogan_intermittent_execute_state_wait(actor: usize) {
    let yogan_intermittent = DaYoganIntermittent::at(actor);
    let timer = yogan_intermittent.unk_49c() - 1;
    yogan_intermittent.set_unk_49c(timer);
    if timer == 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x309,
            position.as_mut_ptr() as u32,
            0
        );
        vmethod1(actor + DaYoganIntermittent::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_2FA0));
    }
}

/// Re-arms the firepillar loop clip and resets its height fields.
///
/// # Original
/// - Ghidra: `FUN_807a2730` at `0x807A2730` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a2730_FUN_807a2730.c`
///
/// # Arguments
/// * `actor` - firepillar actor; resource `+0x3EC`, model `+0x3F0`, clip
///   `+0x46C`, clip handle `+0x468`, height `+0x4A0`, target `+0x4A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `firepillar_loop`, sets the clip time `0x807D037C`, and copies
/// `0x807D0300` into the height pair plus `0x807D0388` into `+0xE0`.
///
/// # Safety
/// `actor` must be live and the `+0x3F0` model initialised.
///
/// # Confidence
/// high - the clip name and every constant are literal.
pub unsafe fn da_yogan_intermittent_initialize_state_splush_begin(actor: usize) {
    let clip = abi_call2!(0x8023_A270, actor + DaYoganIntermittent::OFFSET_UNK_3EC, crate::platform::rel(0x8081_C2B0u32));
    DaYoganIntermittent::at(actor).set_unk_468(clip);
    let mut clip_arg = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_7800,
        actor + DaYoganIntermittent::OFFSET_UNK_46C,
        actor + DaYoganIntermittent::OFFSET_UNK_3F0,
        clip_arg.as_mut_ptr() as u32,
        0,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807D_037C)),
        (actor + DaYoganIntermittent::OFFSET_UNK_3F0) as u32,
        (actor + DaYoganIntermittent::OFFSET_UNK_46C) as u32,
    );
    let start = platform::read_u32(crate::platform::rel(0x807D_0300));
    crate::game::layouts::RecDaYoganIntermittentInitializeStateSplushBeginActor::at(actor as usize).set_unk_4a8( start);
    crate::game::layouts::RecDaYoganIntermittentInitializeStateSplushBeginActor::at(actor as usize).set_unk_4a0( start);
    crate::game::layouts::RecDaYoganIntermittentInitializeStateSplushBeginActor::at(actor as usize).set_scale( platform::read_u32(crate::platform::rel(0x807D_0388)));
}

/// Raises the firepillar until it reaches the ceiling constant.
///
/// # Original
/// - Ghidra: `FUN_807a27d0` at `0x807A27D0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a27d0_FUN_807a27d0.c`
///
/// # Arguments
/// * `actor` - firepillar actor; vertical speed `+0xE0`, height step `+0x4A0`,
///   state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0xE0`, clamps it to `0x807D0324` and dispatches state
/// `0x80832FE0` on `+0x394`, then calls [`yogan_intermittent_write_firepillar_scale`].
///
/// # Safety
/// `actor` must be live and `+0x394` initialised.
///
/// # Confidence
/// high - the constant, the clamp and the state pointer are literal.
pub unsafe fn da_yogan_intermittent_execute_state_splush_begin(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let value = base_actor.scale().y() + DaYoganIntermittent::at(actor).unk_4a0();
    base_actor.scale().set_y(value);
    if platform::read_f32(crate::platform::rel(0x807D_0324)) <= value {
        let ceiling = platform::read_f32(crate::platform::rel(0x807D_0324));
        base_actor.scale().set_y(ceiling);
        vmethod1(actor + DaYoganIntermittent::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_2FE0));
    }
    yogan_intermittent_write_firepillar_scale(actor);
}

/// Runs the firepillar's two-part burst phase.
///
/// # Original
/// - Ghidra: `FUN_807a2ac0` at `0x807A2AC0` (396 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a2ac0_FUN_807a2ac0.c`
///
/// # Arguments
/// * `actor` - firepillar actor; model `+0x3F0`, effect objects `+0x4C4` and
///   `+0x5EC`, height `+0xE0`, step `+0x4A0`, phase `+0x360`, state object
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the model virtual, queues sound `0x30A`, triggers the
/// `Wm_ob_firespillar01/02` panes, advances/clamps the height and switches to
/// state `0x80833060` when the phase limit is reached.
///
/// # Safety
/// `actor` must be live and both effect objects initialised.
///
/// # Confidence
/// high - both effect strings, the phase bytes and every constant are literal.
pub unsafe fn da_yogan_intermittent_execute_state_splush_mid(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let yogan_intermittent = DaYoganIntermittent::at(actor);
    let actor_view = DActor::at(actor);
    vmethod0(actor + DaYoganIntermittent::OFFSET_UNK_3F0, 0x1C);

    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call5!(
        0x8019_9390,
        platform::read_u32(0x8042_9D60),
        0x30A,
        FBase::at(actor).id(),
        position.as_mut_ptr() as u32,
        0
    );

    let first_method = ptr_at(ptr_at(actor + DaYoganIntermittent::OFFSET_UNK_4C4) + 0xA0);
    abi_call6!(
        first_method,
        actor + DaYoganIntermittent::OFFSET_UNK_4C4,
        crate::platform::rel(0x8081_C630u32), // observed: "Wm_ob_firespillar01"
        0,
        actor + DaYoganIntermittent::OFFSET_UNK_4AC,
        0,
        0
    );
    let second_method = ptr_at(ptr_at(actor + DaYoganIntermittent::OFFSET_UNK_5EC) + 0xA0);
    abi_call6!(
        second_method,
        actor + DaYoganIntermittent::OFFSET_UNK_5EC,
        crate::platform::rel(0x8081_C61Cu32), // observed: "Wm_ob_firespillar02"
        0,
        actor + DaYoganIntermittent::OFFSET_UNK_4AC,
        0,
        0
    );

    yogan_intermittent_step_toward_target(actor);
    let height = base_actor.scale().y() + yogan_intermittent.unk_4a0();
    base_actor.scale().set_y(height);

    let limit = platform::read_f32(
        crate::platform::rel(0x807D_0338) + ((FBase::at(actor).params() >> 10) & 0x1C) as usize,
    );
    if actor_view.action_state() == 1 {
        if limit - platform::read_f32(crate::platform::rel(0x807D_03B4)) <= height {
            actor_view.set_action_state(2);
            yogan_intermittent.set_unk_4a8(platform::read_f32(crate::platform::rel(0x807D_0318)) * platform::read_f32(crate::platform::rel(0x807D_0308)));
        }
    } else if actor_view.action_state() == 2 && limit <= height {
        base_actor.scale().set_y(limit);
        vmethod1(actor + DaYoganIntermittent::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_3060));
    }
    yogan_intermittent_write_firepillar_scale(actor);
}

/// Runs the firepillar's single-part burst phase.
///
/// # Original
/// - Ghidra: `FUN_807a2ee0` at `0x807A2EE0` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a2ee0_FUN_807a2ee0.c`
///
/// # Arguments
/// * `actor` - firepillar actor; effect objects `+0x4C4`/`+0x5EC`, position
///   `+0xAC`, height `+0xE0`, step `+0x4A0`, state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Triggers both firespillar panes, queues sound `0x30A`, advances/clamps the
/// height at `0x807D0388`, dispatches state `0x80832F60` and calls
/// [`yogan_intermittent_write_firepillar_scale`].
///
/// # Safety
/// `actor` must be live and both effect objects initialised.
///
/// # Confidence
/// high - the two effect names, the sound id and the clamp are literal.
pub unsafe fn da_yogan_intermittent_execute_state_splush_end(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let first_method = ptr_at(ptr_at(actor + DaYoganIntermittent::OFFSET_UNK_4C4) + 0xA0);
    abi_call6!(
        first_method,
        actor + DaYoganIntermittent::OFFSET_UNK_4C4,
        crate::platform::rel(0x8081_C630u32),
        0,
        actor + DaYoganIntermittent::OFFSET_UNK_4AC,
        0,
        0
    );
    let second_method = ptr_at(ptr_at(actor + DaYoganIntermittent::OFFSET_UNK_5EC) + 0xA0);
    abi_call6!(
        second_method,
        actor + DaYoganIntermittent::OFFSET_UNK_5EC,
        crate::platform::rel(0x8081_C61Cu32),
        0,
        actor + DaYoganIntermittent::OFFSET_UNK_4AC,
        0,
        0
    );

    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call5!(
        0x8019_9390,
        platform::read_u32(0x8042_9D60),
        0x30A,
        FBase::at(actor).id(),
        position.as_mut_ptr() as u32,
        0
    );

    yogan_intermittent_step_toward_target(actor);
    let height = base_actor.scale().y() + DaYoganIntermittent::at(actor).unk_4a0();
    base_actor.scale().set_y(height);
    yogan_intermittent_write_firepillar_scale(actor);

    if height <= platform::read_f32(crate::platform::rel(0x807D_0388)) {
        crate::game::layouts::RecDaYoganIntermittentExecuteStateSplushEndActor::at(actor as usize).set_scale( platform::read_u32(crate::platform::rel(0x807D_0388)));
        vmethod1(actor + DaYoganIntermittent::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_2F60));
    }
}

/// Counts the firepillar burst, bounces the height step and dispatches the end
/// state.
///
/// # Original
/// - Ghidra: `FUN_807a28b0` at `0x807A28B0` (440 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a28b0_FUN_807a28b0.c`
///
/// # Arguments
/// * `actor` - firepillar actor; effect objects `+0x4C4`/`+0x5EC`, effect
///   matrix `+0x4AC`, height `+0xE0`, step `+0x4A0`, step target `+0x4A8`,
///   burst counter `+0x4BC`, state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Triggers the `Wm_ob_firespillar01`/`02` panes, advances the step through
/// [`yogan_intermittent_step_toward_target`] and adds it to `+0xE0`. When the step has just reached zero
/// it bounces the target to `-0.0075` (`+0x4A0 > 0`) or, for a negative step,
/// decrements `+0x4BC`, queues sound `0x309` and reverses to `+0.0075`.
/// Crossing the `0.18` height window in either direction zeroes the target.
/// With `+0x4BC < 1` it dispatches state `0x80833020` on `+0x394`.
///
/// # Safety
/// `actor` must be live and both effect objects initialised.
///
/// # Confidence
/// high - the effect names, the `0x309` sound, the `0.0075`/`0.18`/`0.0`
/// constants and the `0x80833020` state pointer are literal. The Ghidra
/// comparison directions were re-checked against the raw `bc` BO/BI fields
/// (`4,1` = `ble`, `4,0` = `bge`).
pub unsafe fn da_yogan_intermittent_execute_state_splush_ready(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let yogan_intermittent = DaYoganIntermittent::at(actor);
    let first_method = ptr_at(ptr_at(actor + DaYoganIntermittent::OFFSET_UNK_4C4) + 0xA0);
    abi_call6!(
        first_method,
        actor + DaYoganIntermittent::OFFSET_UNK_4C4,
        crate::platform::rel(0x8081_C630u32), // observed: "Wm_ob_firespillar01"
        0,
        actor + DaYoganIntermittent::OFFSET_UNK_4AC,
        0,
        0
    );
    let second_method = ptr_at(ptr_at(actor + DaYoganIntermittent::OFFSET_UNK_5EC) + 0xA0);
    abi_call6!(
        second_method,
        actor + DaYoganIntermittent::OFFSET_UNK_5EC,
        crate::platform::rel(0x8081_C61Cu32), // observed: "Wm_ob_firespillar02"
        0,
        actor + DaYoganIntermittent::OFFSET_UNK_4AC,
        0,
        0
    );

    // observed: f31 and f30 hold the pre-call height and step; the gate below
    // tests the step that 0x807A24E0 produced.
    let old_height = base_actor.scale().y();
    let old_step = yogan_intermittent.unk_4a0();
    yogan_intermittent_step_toward_target(actor);
    let step = yogan_intermittent.unk_4a0();
    let height = base_actor.scale().y() + step;
    base_actor.scale().set_y(height);

    if step == platform::read_f32(crate::platform::rel(0x807D_0388)) {
        if old_step > platform::read_f32(crate::platform::rel(0x807D_0388)) {
            yogan_intermittent.set_unk_4a8(-platform::read_f32(crate::platform::rel(0x807D_0300)));
        } else if old_step < platform::read_f32(crate::platform::rel(0x807D_0388)) {
            let counter = yogan_intermittent.unk_4bc() - 1;
            yogan_intermittent.set_unk_4bc(counter);
            let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x309,
                position.as_mut_ptr() as u32,
                0
            );
            yogan_intermittent.set_unk_4a8(platform::read_f32(crate::platform::rel(0x807D_0300)));
        }
    }

    let threshold = platform::read_f32(crate::platform::rel(0x807D_0324));
    if threshold <= old_height || height < threshold {
        if threshold < old_height && height <= threshold {
            yogan_intermittent.set_unk_4a8(platform::read_f32(crate::platform::rel(0x807D_0388)));
        }
    } else {
        yogan_intermittent.set_unk_4a8(platform::read_f32(crate::platform::rel(0x807D_0388)));
    }

    if yogan_intermittent.unk_4bc() < 1 {
        let method = ptr_at(ptr_at(actor + DaYoganIntermittent::OFFSET_UNK_394) + 0x18);
        abi_call2!(method, actor + DaYoganIntermittent::OFFSET_UNK_394, crate::platform::rel(0x8083_3020u32));
    }
}

/// Runs the firepillar's two-emitter burst phase and clamps the column height.
///
/// Sibling of [`da_yogan_intermittent_execute_state_splush_mid`] with the emitter and sound order swapped and the
/// apex/limit pair from `yogan_intermittent_step_toward_target`/`0x807D0338` instead of the `+0x360`
/// phase bytes: it drives the `+0x3F0` model virtual, re-triggers the
/// `Wm_ob_firespillar01`/`02` panes on `+0x4C4`/`+0x5EC`, queues sound `0x30A`
/// at the `+0xAC` position, advances the height `+0xE0` by the step `+0x4A0`,
/// and swaps the step sign at `0.0` (decrementing the `+0x4BC` burst counter)
/// or when the height crosses the per-size limit taken from the eight-entry
/// table at `0x807D0338` selected by `(word at +0x04 >> 10) & 0x1C`. When the
/// counter drops below one the `+0x394` state object switches to `0x808330A0`.
///
/// # Original
/// - Ghidra: `FUN_807a2ca0` at `0x807A2CA0` (500 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d-basesNP/export/807a2ca0_FUN_807a2ca0.c`
///
/// # Arguments
/// * `actor` - firepillar actor; model object `+0x3F0`, effect objects `+0x4C4`
///   and `+0x5EC`, effect record `+0x4AC`, position `+0xAC`, height `+0xE0`,
///   step `+0x4A0`, step scale `+0x4A8`, burst counter `+0x4BC`, state object
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three virtual calls (model slot `+0x1C`, two effect slots `+0xA0`, state slot
/// `+0x18`), one `0x80199390` sound request and the `+0xE0`/`+0x4A8`/`+0x4BC`
/// stores, followed by [`yogan_intermittent_write_firepillar_scale`].
///
/// # Safety
/// `actor` and both effect objects must be live, and `0x807D0338` must be a
/// readable eight-float table.
///
/// # Confidence
/// high - the two effect names, the sound id, both clamps, the upper-bound
/// switch and the state id are literal. The `(word >> 10) & 0x1C` index is the
/// same expression already used by [`da_yogan_intermittent_execute_state_splush_mid`] for the same table; the
/// export's `unaff_GQR0`/`ldexpf` text is only the compiler's `psq_l` bracket.
pub unsafe fn da_yogan_intermittent_execute_state_splush(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let yogan_intermittent = DaYoganIntermittent::at(actor);
    vmethod0(actor + DaYoganIntermittent::OFFSET_UNK_3F0, 0x1C);

    let first_method = ptr_at(ptr_at(actor + DaYoganIntermittent::OFFSET_UNK_4C4) + 0xA0);
    abi_call6!(
        first_method,
        actor + DaYoganIntermittent::OFFSET_UNK_4C4,
        crate::platform::rel(0x8081_C630u32), // observed: "Wm_ob_firespillar01"
        0,
        actor + DaYoganIntermittent::OFFSET_UNK_4AC,
        0,
        0
    );
    let second_method = ptr_at(ptr_at(actor + DaYoganIntermittent::OFFSET_UNK_5EC) + 0xA0);
    abi_call6!(
        second_method,
        actor + DaYoganIntermittent::OFFSET_UNK_5EC,
        crate::platform::rel(0x8081_C61Cu32), // observed: "Wm_ob_firespillar02"
        0,
        actor + DaYoganIntermittent::OFFSET_UNK_4AC,
        0,
        0
    );

    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call5!(
        0x8019_9390,
        platform::read_u32(0x8042_9D60),
        0x30A,
        FBase::at(actor).id(),
        position.as_mut_ptr() as u32,
        0
    );

    // observed: the two heights and the two steps are sampled across the
    // `0x807A24E0` call, so the pre-call copies stay in f31/f30.
    let previous_height = base_actor.scale().y();
    let previous_step = yogan_intermittent.unk_4a0();
    yogan_intermittent_step_toward_target(actor);
    let height = base_actor.scale().y() + yogan_intermittent.unk_4a0();
    base_actor.scale().set_y(height);

    let zero = platform::read_f32(crate::platform::rel(0x807D_0388));
    let step_unit = platform::read_f32(crate::platform::rel(0x807D_0318)) * platform::read_f32(crate::platform::rel(0x807D_0308));
    if zero == yogan_intermittent.unk_4a0() {
        if previous_step > zero {
            yogan_intermittent.set_unk_4a8(-step_unit);
            let count = yogan_intermittent.unk_4bc();
            yogan_intermittent.set_unk_4bc(count - 1);
        } else if previous_step < zero {
            yogan_intermittent.set_unk_4a8(step_unit);
        }
    }

    let limit = platform::read_f32(
        crate::platform::rel(0x807D_0338) + ((FBase::at(actor).params() >> 10) & 0x1C) as usize,
    );
    if previous_height < limit && height >= limit {
        yogan_intermittent.set_unk_4a8(zero);
    }
    if previous_height > limit && height <= limit {
        yogan_intermittent.set_unk_4a8(zero);
    }

    if yogan_intermittent.unk_4bc() < 1 {
        vmethod1(actor + DaYoganIntermittent::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_30A0));
    }
    yogan_intermittent_write_firepillar_scale(actor);
}


/// Destroys one registered state descriptor of the egg actor.
///
/// # Original
/// - Ghidra: `FUN_807a3700` at `0x807A3700` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a3700_FUN_807a3700.c`
///
/// # Arguments
/// * `state` - registered descriptor or null.
/// * `free` - positive when the caller owns the descriptor storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-destructor shape.
pub unsafe fn yogan_intermittent_destroy_state_descriptor(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807a3820` at `0x807A3820` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a3820_FUN_807a3820.c`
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
/// - Ghidra: `FUN_807a3820` at `0x807A3820` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a3820_FUN_807a3820.c`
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
pub unsafe fn call_interface_slot_18_807a3820(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807a3850` at `0x807A3850` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a3850_FUN_807a3850.c`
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
/// - Ghidra: `FUN_807a3850` at `0x807A3850` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a3850_FUN_807a3850.c`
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
pub unsafe fn call_interface_slot_24_807a3850(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Builds the firepillar model, its loop clip and its two effect bindings.
///
/// # Original
/// - Ghidra: `FUN_807a1fc0` at `0x807A1FC0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a1fc0_FUN_807a1fc0.c`
///
/// # Arguments
/// * `actor` - live firepillar actor; accessor `+0x3D0`, resource `+0x3EC`,
///   model `+0x3F0`, clip `+0x46C`, clip handle `+0x468`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `g3d/firepillar.brres`, resolves the `firepillar` pane, builds the
/// model and clip, binds the `firepillar_loop` clip and releases the accessor.
///
/// # Safety
/// `actor` must own the uninitialised model/clip block and the resource
/// manager must be ready.
///
/// # Confidence
/// high - both resource strings, the pane name and every offset are literal.
pub unsafe fn yogan_intermittent_build_firepillar_model(actor: usize) {
    let yogan_intermittent = DaYoganIntermittent::at(actor);
    abi_call5!(
        0x8006_90C0,
        actor + DaYoganIntermittent::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_C28Cu32), // observed: "g3d/firepillar.brres"
        crate::platform::rel(0x8081_C2A4u32)  // observed: "firepillar"
    );
    yogan_intermittent.set_unk_3ec(resource);

    let pane = abi_call2!(0x8023_9E30, actor + DaYoganIntermittent::OFFSET_UNK_3EC, crate::platform::rel(0x8081_C2A4u32));
    let mut binding = crate::platform::GuestLocal::new( [pane]);
    abi_call6!(
        0x8016_9D90,
        actor + DaYoganIntermittent::OFFSET_UNK_3F0,
        binding.as_mut_ptr() as u32,
        actor + DaYoganIntermittent::OFFSET_UNK_3D0,
        0x224,
        1,
        0
    );

    let clip = abi_call2!(0x8023_A270, actor + DaYoganIntermittent::OFFSET_UNK_3EC, crate::platform::rel(0x8081_C2B0u32));
    yogan_intermittent.set_unk_468(clip);
    let mut model = crate::platform::GuestLocal::new( pane);
    let mut clip_arg = crate::platform::GuestLocal::new( clip);
    abi_call6!(
        0x8016_7420,
        actor + DaYoganIntermittent::OFFSET_UNK_46C,
        (model.as_mut_ptr() as *mut u32) as u32,
        (clip_arg.as_mut_ptr() as *mut u32) as u32,
        actor + DaYoganIntermittent::OFFSET_UNK_3D0,
        0,
        1
    );
    abi_call1!(0x8006_90E0, actor + DaYoganIntermittent::OFFSET_UNK_3D0);
}

/// Rebuilds the firepillar transform and updates its effect anchor.
///
/// # Original
/// - Ghidra: `FUN_807a2320` at `0x807A2320` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a2320_FUN_807a2320.c`
///
/// # Arguments
/// * `actor` - firepillar actor; position `+0xAC..+0xB4`, rotation
///   `+0x100..+0x104`, matrix `+0x7C`, scale `+0xDC`, model `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies `0x80064AF0` to the position/rotation pair, rebuilds the matrix,
/// writes the three rotation words into the model, binds the matrix and scale,
/// then calls [`yogan_intermittent_sample_burst_node`].
///
/// # Safety
/// `actor` must be live and the `+0x3F0` model initialised.
///
/// # Confidence
/// high - the position/rotation copies, all four matrix calls and the final
/// delegate are explicit.
pub unsafe fn yogan_intermittent_rebuild_firepillar_transform(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        base_actor.pos().x(),
        base_actor.pos().y(),
        base_actor.pos().z(),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        (base_actor.angle().x() as u16),
        (base_actor.angle().y() as u16),
        (base_actor.angle().z() as u16),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut rot_y = crate::platform::GuestLocal::new( rotation[1]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, (rot_y.as_mut_ptr() as *mut u16) as u32);
    let mut rot_x = crate::platform::GuestLocal::new( rotation[0]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, (rot_x.as_mut_ptr() as *mut u16) as u32);
    let mut rot_z = crate::platform::GuestLocal::new( rotation[2]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, (rot_z.as_mut_ptr() as *mut u16) as u32);

    abi_call2!(0x8016_A170, actor + DaYoganIntermittent::OFFSET_UNK_3F0, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + DaYoganIntermittent::OFFSET_UNK_3F0, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + DaYoganIntermittent::OFFSET_UNK_3F0, 0);
    crate::platform::in_frame(crate::platform::rel(0x807A_2450u32), || yogan_intermittent_sample_burst_node(actor));
}

/// Writes the firepillar's vertical scale and two rate words.
///
/// # Original
/// - Ghidra: `FUN_807a2410` at `0x807A2410` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a2410_FUN_807a2410.c`
///
/// # Arguments
/// * `actor` - firepillar actor; height `+0x498`, scale fields
///   `+0x164..+0x170`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the constant at `0x807D0388` in `+0x164`, `0x807D03A4` in `+0x16C`
/// and the product `0x807D039C * (0x807D03A0 * height)` in `+0x168`/`+0x170`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the three constants and the two products are literal.
pub unsafe fn yogan_intermittent_write_firepillar_scale(actor: usize) {
    let yogan_intermittent = DaYoganIntermittent::at(actor);
    let height = yogan_intermittent.unk_498();
    let scale = platform::read_f32(crate::platform::rel(0x807D_039C)) * (platform::read_f32(crate::platform::rel(0x807D_03A0)) * height);
    yogan_intermittent.set_unk_164(platform::read_u32(crate::platform::rel(0x807D_0388)));
    yogan_intermittent.set_unk_16c(platform::read_u32(crate::platform::rel(0x807D_03A4)));
    yogan_intermittent.set_unk_168(scale);
    crate::game::layouts::RecYoganIntermittentWriteFirepillarScaleActor::at(actor as usize).set_unk_170( scale);
}

/// Samples the `ef_firepillar` model node and records the burst vector.
///
/// # Original
/// - Ghidra: `FUN_807a2450` at `0x807A2450` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a2450_FUN_807a2450.c`
///
/// # Arguments
/// * `actor` - firepillar actor; model `+0x3F0`, effect matrix `+0x4AC`,
///   height `+0x498`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks up the `ef_firepillar` node through `0x80168400`/`0x8023B200`, copies
/// its transform with `0x80168180`/`0x8016F130`, stores `0x807D03A8` in
/// `+0x4B4` and the model-relative height in `+0x498`.
///
/// # Safety
/// `actor` must be live and the model node must exist.
///
/// # Confidence
/// high - the lookup string, the null branch and the transform pair are
/// literal.
pub unsafe fn yogan_intermittent_sample_burst_node(actor: usize) {
    let yogan_intermittent = DaYoganIntermittent::at(actor);
    let model = abi_call1!(0x8016_8400, actor + DaYoganIntermittent::OFFSET_UNK_3F0);
    let mut model_arg = crate::platform::GuestLocal::new( [model]);
    let node = abi_call2!(
        0x8023_B200,
        model_arg.as_mut_ptr() as u32,
        crate::platform::rel(0x8081_C2C0u32) // observed: "ef_firepillar"
    );
    let value = if node == 0 {
        0
    } else {
        SResLookupEntryS::at(node as usize).unk_c()
    };

    // 60-byte transform block, matching the C's auStack_40[60] scratch.
    let mut transform = crate::platform::GuestLocal::new( [0u32; 15]);
    abi_call3!(
        0x8016_8180,
        actor + DaYoganIntermittent::OFFSET_UNK_3F0,
        value,
        transform.as_mut_ptr() as u32
    );
    abi_call2!(
        0x8016_F130,
        transform.as_mut_ptr() as u32,
        actor + DaYoganIntermittent::OFFSET_UNK_4AC
    );
    yogan_intermittent.set_unk_4b4(platform::read_u32(crate::platform::rel(0x807D_03A8)));
    yogan_intermittent.set_unk_498(yogan_intermittent.unk_4b0() - DBaseActor::at(actor).pos().y());
}

/// Steps `+0x4A0` toward `+0x4A8` by the increment at `+0x4A4`.
///
/// # Original
/// - Ghidra: `FUN_807a24e0` at `0x807A24E0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a24e0_FUN_807a24e0.c`
///
/// # Arguments
/// * `actor` - firepillar actor; value `+0x4A0`, target `+0x4A8`, step
///   `+0x4A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Moves the value and clamps it to the target on both sides.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the three comparisons and the two clamps are explicit.
pub unsafe fn yogan_intermittent_step_toward_target(actor: usize) {
    let yogan_intermittent = DaYoganIntermittent::at(actor);
    let mut value = yogan_intermittent.unk_4a0();
    let target = yogan_intermittent.unk_4a8();
    let step = yogan_intermittent.unk_4a4();
    if value < target {
        value += step;
        yogan_intermittent.set_unk_4a0(value);
        if value <= target {
            return;
        }
        yogan_intermittent.set_unk_4a0(target);
        return;
    }
    if value <= target {
        return;
    }
    value -= step;
    yogan_intermittent.set_unk_4a0(value);
    if target <= value {
        return;
    }
    yogan_intermittent.set_unk_4a0(target);
}

/// Dispatches virtual slot `0x14` on the `0x3F0` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_807a2200` at `0x807A2200` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a2200_FUN_807a2200.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x3F0`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x3F0) + 0x14)(this + 0x3F0)`.
///
/// # Safety
/// `this + 0x3F0` must hold a live vtable with a valid `0x14` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn call_member_3f0_slot_14_807a2200(this: usize) -> u32 {
    vmethod0(this + DaYoganIntermittent::OFFSET_UNK_3F0, 0x14);
    1
}
