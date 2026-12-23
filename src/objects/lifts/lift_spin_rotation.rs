//! `daLiftSpinRotation_c`: 20 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806dec80First, ActUnk806dec80FlagAt, ActUnk806dec80TagPointer};
use crate::game::layouts::{ActUnkExecuteStateOrderMove, ActUnkExecuteStateReverseMove};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DActorState, DaLiftSpinRotation, FBase};
use crate::game::layouts::{DaLiftSpinRotationFirst, DaLiftSpinRotationSubject};
use crate::game::layouts::{DaLiftSpinRotationChild, DaLiftSpinRotationNode, DaLiftSpinRotationRecord};


/// Snaps the second model back and enters the reset state when the frame
/// handler reports `2`.
///
/// # Original
/// - Ghidra: `FUN_806dfcc0` at `0x806DFCC0` (120 bytes)
/// - Symbol: `daLiftSpinRotation_c::executeState_Wait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dfcc0_FUN_806dfcc0.c`
///
/// # Arguments
/// * `actor` - lift actor; vtable `+0x60`, interface `+0x394`, angles
///   `+0x6AA`, saved angle `+0x602`, snap slot `+0x5F4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When virtual `+0xE4` of the actor returns `2`, calls [`steer_lift_spin_model_806dfc40`] with the
/// negated `+0x6AA` angle, copies `+0x602` into `+0x5F4` and switches the
/// interface to `0x8082DF28`.
///
/// # Safety
/// `actor` must be live and both the vtable and the interface valid.
///
/// # Confidence
/// high - the return test, the negation and the three stores/calls are literal.
pub unsafe fn execute_state_wait_806dfcc0(actor: usize) {
    if actor_method0(actor, 0xE4) == 2 {
        steer_lift_spin_model_806dfc40(actor, (crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_6aa() as i16).wrapping_neg());
        crate::game::layouts::DaLiftSpinRotation::at(actor as usize).set_unk_5f4(crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_602());
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DF28));
    }
}

/// Counts the switch timer down and snaps the model when the player leaves the
/// rest height.
///
/// # Original
/// - Ghidra: `FUN_806dff70` at `0x806DFF70` (220 bytes)
/// - Symbol: `daLiftSpinRotation_c::executeState_OrderWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dff70_FUN_806dff70.c`
///
/// # Arguments
/// * `actor` - lift actor; timer `+0x664`, flag `+0x6A8`, vtable `+0x60`,
///   interface `+0x394`, height `+0xB0`, rest height `+0x624`, span `+0x648`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x664` when non-zero, reads virtual `+0xE4` of the actor once,
/// and then: at zero clears `+0x6A8` and switches the interface to `0x8082DFA8`;
/// otherwise, when the virtual call returned `2` and the height differs from
/// `+0x624 + +0x648`, runs [`steer_lift_spin_model_806dfc40`] with the negated `+0x6AA` angle,
/// copies `+0x602` into `+0x5F4` and switches the interface to `0x8082DF28`.
///
/// # Safety
/// `actor` must be live and both the vtable and the interface valid.
///
/// # Confidence
/// high - the order of the decrement and the virtual call, the height
/// comparison and both state pointers are literal.
pub unsafe fn execute_state_order_wait(actor: usize) {
    if crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_664() != 0 {
        crate::game::layouts::DaLiftSpinRotation::at(actor as usize).set_unk_664(crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_664() - 1);
    }
    let state = actor_method0(actor, 0xE4);
    if crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_664() == 0 {
        crate::game::layouts::DaLiftSpinRotation::at(actor as usize).set_unk_6a8(0);
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DFA8));
    } else if state == 2 {
        let rest = crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_624() + crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_648();
        if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() != rest {
            steer_lift_spin_model_806dfc40(actor, (crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_6aa() as i16).wrapping_neg());
            crate::game::layouts::DaLiftSpinRotation::at(actor as usize).set_unk_5f4(crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_602());
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DF28));
        }
    }
}

/// Clamps the lift height to a player-relative window and runs its sound/cue.
///
/// Reads the actor's virtual `+0xE4`. With `+0x658 == 0` the window is
/// `+0x624 + +0x648` and the height clamps when that is at most `+0xB0`;
/// otherwise the window is `+0x624 - +0x648` and the height clamps when `+0xB0`
/// is at most it. On a clamp the height is stored, `+0x6A9` becomes `2` and the
/// interface switches to `0x8082DF68`. Otherwise, when `+0x654` is zero, the
/// position is copied into a stack vector and sound `0x2C0` (variant 0) or
/// `0x2C1` is spawned; finally state `2` re-aims through [`steer_lift_spin_model_806dfc40`] with
/// the negated `+0x6AA` angle, else the interface switches to `0x8082DF68`.
///
/// # Original
/// - Ghidra: `FUN_806dfdb0` at `0x806D_FDB0` (408 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dfdb0_FUN_806dfdb0.c`
///
/// # Arguments
/// * `actor` - lift actor; vtable `+0x60`, interface `+0x394`, height `+0xB0`,
///   rest height `+0x624`, span `+0x648`, lock `+0x654`, variant `+0x658`,
///   angles `+0x6AA`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sound spawn, one virtual dispatch, and phase/height/latch writes; the sound
/// helpers `0x8006A4B0` and `0x8019_9390` may touch game state.
///
/// # Safety
/// `actor` must be live, the vtable/interface valid and the sound manager at
/// `0x8042_9D60` initialised.
///
/// # Confidence
/// high - the twin body [`execute_state_order_wait`] fixes the same comparison and
/// `vmethod`/interface layout, and every constant (`0x2C0`/`0x2C1`, `0x6A9 = 2`,
/// interface `0x8082DF68`, negated `+0x6AA`) decodes literally from
/// `0x806DFDB0..0x806DFF44`.
pub unsafe fn execute_state_order_move(actor: usize) {
    platform::call1(0x8006_CD40, actor as u32);

    let state = actor_method0(actor, 0xE4);
    let variant = crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_658() as i32;
    let (height, clamp) = if variant == 0 {
        let target = crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_624() + crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_648();
        (target, target <= crate::game::layouts::DBaseActor::at(actor as usize).pos().y())
    } else {
        let target = crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_624() - crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_648();
        (target, crate::game::layouts::DBaseActor::at(actor as usize).pos().y() <= target)
    };

    if clamp {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(height);
        crate::game::layouts::DaLiftSpinRotation::at(actor as usize).set_unk_6a9(2);
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DF68));
    } else {
        if (crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_654() as i32) == 0 {
            let sound = platform::read_u32(0x8042_9D60);
            let owner = ActUnkExecuteStateOrderMove::at(actor).unk_0();
            if variant == 0 {
                // observed: this branch fills the 16-byte slot at r1+0x10.
                let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
                abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
                abi_call5!(
                    0x8019_9390,
                    sound,
                    0x2C0,
                    owner,
                    sample.as_mut_ptr() as u32,
                    0
                );
            } else {
                // observed: this branch fills the 8-byte slot at r1+0x8.
                let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
                abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
                abi_call5!(
                    0x8019_9390,
                    sound,
                    0x2C1,
                    owner,
                    sample.as_mut_ptr() as u32,
                    0
                );
            }
        }
        if state == 2 {
            steer_lift_spin_model_806dfc40(actor, (crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_6aa() as i16).wrapping_neg());
        } else {
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DF68));
        }
    }
}

/// Per-frame step of the `0x700`-byte flipper actor: timer, slide, and the
/// three-state capture/warning machine.
///
/// Counts `+0x660` down, slides `+0xEC` towards `+0x64C` at `0.08` per frame
/// (`+0x658` selects the direction) and then runs the base step `0x8006_CD40`
/// plus virtual `+0xE4`. When the actor has arrived it snaps `+0xB0` to
/// `+0x624` and enters the `0x8082_DEE8` state; when `+0xE4` reports `2` it
/// re-aims by the negated `+0x6AA` angle when `+0x6A9` is zero, then enters
/// `0x8082_DF28`; otherwise the
/// `+0x6A9` debounce counts down, posts `0x2C2` when `+0x654` is zero, and re-aims by `-819` once
/// the debounce is zero.
///
/// # Original
/// - Ghidra: `FUN_806e0110` at `0x806E_0110` (532 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e0110_FUN_806e0110.c`
/// - Raw words: `fc020800` is `fcmpu` on the `+0xEC`/`+0x64C` pair;
///   `fc010040` + `4c411382`/`4c401382` are the `fcmpo`+`cror` window tests
///   folding `>=` (0x658 == 0) and `<=` (0x658 != 0); `li r4,-819` at
///   `0x806E_0300` is the `0xFFFF_FCCD` delta.
///
/// # Arguments
/// * `this` - live flipper actor: timer `+0x660`, slide `+0xEC`/`+0x64C`,
///   direction `+0x658`, home `+0x624`, position `+0xB0`, debounce `+0x6A9`,
///   angle `+0x6AA`, saved angle `+0x602`, pane `+0x5F4`, flag `+0x654`,
///   interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x660`, `+0xEC`, `+0xB0`, `+0x6A9`, `+0x5F4` and `+0x102`/`+0x63A`
/// through [`steer_lift_spin_model_806dfc40`]; runs `0x8006_CD40`; posts sound `0x2C2` through
/// `0x8019_9390` when `+0x654` is zero; dispatches the state descriptors
/// `0x8082_DEE8`/`0x8082_DF28` through virtual `+0x18` of the `+0x394` interface.
///
/// # Safety
/// `this` must be live, `0x8042_9D60` must hold the sound manager, and the
/// `+0x394` interface must have a valid vtable.
///
/// # Confidence
/// high - the timer, both slide clamps, the three-way state split and the
/// sound id are literal; only `0x8006_CD40` and virtual `+0xE4` are unnamed.
pub unsafe fn execute_state_reverse_move(this: usize) {
    let timer = crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_660();
    if timer != 0 {
        crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_660(timer - 1);
    }

    if crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_660() == 0 {
        // observed: 0x807C_BA54 is 0.0 and 0x807C_BAAC is 0.08.
        let mut value = crate::game::layouts::DBaseActor::at(this as usize).speed().y();
        let target = crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_64c();
        if value != target {
            if crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_658() == 0 {
                value += platform::read_f32(crate::platform::rel(0x807C_BAAC));
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(value);
                if value >= target {
                    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(target);
                }
            } else {
                value -= platform::read_f32(crate::platform::rel(0x807C_BAAC));
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(value);
                if value <= target {
                    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(target);
                }
            }
        }
    }

    abi_call1!(0x8006_CD40, this);
    // observed: vtable at +0x60, slot +0xE4; the return selects the `2` branch.
    let state = actor_method0(this, 0xE4);

    let mut arrived = false;
    if crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_658() == 0 {
        if crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_624() >= crate::game::layouts::DBaseActor::at(this as usize).pos().y() {
            arrived = true;
        }
    } else if crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_624() <= crate::game::layouts::DBaseActor::at(this as usize).pos().y() {
        arrived = true;
    }

    if arrived {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_624());
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(0.0);
        crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_6a9(0);
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DEE8));
    } else if state == 2 {
        if crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_6a9() == 0 {
            steer_lift_spin_model_806dfc40(
                this,
                (crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_6aa() as i16).wrapping_neg(),
            );
            crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_5f4(crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_602());
        }
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DF28));
    } else {
        let debounce = crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_6a9();
        if debounce != 0 {
            crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_6a9(debounce - 1);
        }
        if crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_6a9() == 0 {
            if crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_654() == 0 {
                let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
                abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
                abi_call5!(
                    0x8019_9390,
                    platform::read_u32(0x8042_9D60),
                    0x2C2,
                    ActUnkExecuteStateReverseMove::at(this).unk_0(),
                    position.as_mut_ptr() as u32,
                    0
                );
            }
            steer_lift_spin_model_806dfc40(this, -819);
        }
    }
}


/// Allocates and constructs the `0x700`-byte `lift_spin_kinoko` object.
///
/// # Original
/// - Ghidra: `FUN_806dec80` at `0x806DEC80` (160 bytes)
/// - Symbol: `daLiftSpinRotation_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dec80_FUN_806dec80.c`
///
/// # Arguments
/// None; the C signature is `int FUN_806dec80(void)`.
///
/// # Returns
/// The new object, or `0` when the `0x700`-byte allocation fails.
///
/// # Side effects
/// Runs the `0x80066FC0` base constructor, installs the vtable `0x807FC428` at
/// `+0x60`, clears `+0x3D0`/`+0x3F0`, initialises the accessor at `+0x3D4` and
/// the three model holders `+0x3F4`/`+0x434`/`+0x6AC`, and builds the four
/// `0x60`-byte records at `+0x474`.
///
/// # Safety
/// The NW4R heap and resource manager must be initialised.
///
/// # Confidence
/// high - the size, vtable, base constructor and all six initialisations are
/// literal; the class name comes from the panes bound in [`bind_lift_spin_panes_806df570`], so the
/// C-level class identity stays `// inferred:`.
pub unsafe fn class_init_806dec80() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x700) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        DaLiftSpinRotation::at(object).set_unk_3d0(0);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_C428));
        abi_call1!(0x8006_9020, object + 0x3D4);
        DaLiftSpinRotation::at(object).set_unk_3f0(0);
        abi_call1!(0x8016_9CD0, object + 0x3F4);
        abi_call1!(0x8016_9CD0, object + 0x434);
        abi_call5!(0x802D_C9A0, object + 0x474, 0x800D_B130, crate::platform::rel(0x8066_91D0u32), 0x60, 4);
        abi_call1!(0x8016_9CD0, object + 0x6AC);
    }
    object
}

/// Rebuilds the `+0x6AC` model transform from the actor position and tilt.
///
/// # Original
/// - Ghidra: `FUN_806df1c0` at `0x806DF1C0` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806df1c0_FUN_806df1c0.c`
///
/// # Arguments
/// * `actor` - lift actor; position `+0xAC..+0xB4`, offset `+0x6EC..+0x6F4`,
///   angles `+0x100..+0x104`, matrix `+0x7C`, model `+0x6AC`, scale `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds the three offsets to the position, builds the matrix through
/// `0x801C0BD0` after `0x80064AF0` normalises the angle triple, applies the three
/// angle components with `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, and publishes
/// the result with the `0x8016A170`/`0x8016A150`/`0x8016A1A0` triple.
///
/// # Safety
/// `actor` must be live and the `+0x6AC` model holder constructed.
///
/// # Confidence
/// high - the position sums, the angle slots and the seven calls are literal.
pub unsafe fn rebuild_lift_spin_transform_806df1c0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x() + DaLiftSpinRotation::at(actor).unk_6ec(),
        DBaseActor::at(actor).pos().y() + DaLiftSpinRotation::at(actor).unk_6f0(),
        DBaseActor::at(actor).pos().z() + f32::from_bits(DaLiftSpinRotation::at(actor).unk_6f4()),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).angle().x() as u16,
        DBaseActor::at(actor).angle().y() as u16,
        DBaseActor::at(actor).angle().z() as u16,
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // observed: the C applies the 0x102 component first, then 0x100, then 0x104.
    let mut angle_102 = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, angle_102.as_mut_ptr() as u32);
    let mut angle_100 = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, angle_100.as_mut_ptr() as u32);
    let mut angle_104 = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_104.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + 0x6AC, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x6AC, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + 0x6AC, 0);
}

/// Rebuilds the `+0x3F4` model transform one plane below the actor.
///
/// # Original
/// - Ghidra: `FUN_806df2c0` at `0x806DF2C0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806df2c0_FUN_806df2c0.c`
///
/// # Arguments
/// * `actor` - lift actor; height `+0xB0`, plane `+0x608`, angle `+0x5F6`,
///   matrix `+0x7C`, model `+0x3F4`, scale `+0x614`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Places the model at `(plane, height - 0x807CBA40, depth)`, applies the single
/// `+0x5F6` angle with the other two components zero, and publishes the matrix
/// through the `0x8016A170`/`0x8016A150`/`0x8016A1A0` triple.
///
/// # Safety
/// `actor` must be live and the `+0x3F4` model holder constructed.
///
/// # Confidence
/// high - the offset, the angle zeroes and the calls are literal.
pub unsafe fn rebuild_lift_spin_lower_806df2c0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DaLiftSpinRotation::at(actor).unk_608(),
        DBaseActor::at(actor).pos().y() - platform::read_f32(crate::platform::rel(0x807C_BA40)),
        DBaseActor::at(actor).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [DaLiftSpinRotation::at(actor).unk_5f6(), 0u16, 0u16]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle_102 = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, angle_102.as_mut_ptr() as u32);
    let mut angle_100 = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, angle_100.as_mut_ptr() as u32);
    let mut angle_104 = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_104.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + 0x3F4, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x3F4, actor + DaLiftSpinRotation::OFFSET_UNK_614);
    abi_call2!(0x8016_A1A0, actor + 0x3F4, 0);
}

/// Rebuilds the `+0x434` model transform from the `+0x638` angle triple.
///
/// # Original
/// - Ghidra: `FUN_806df3b0` at `0x806DF3B0` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806df3b0_FUN_806df3b0.c`
///
/// # Arguments
/// * `actor` - lift actor; height `+0xB0`, plane `+0x608`, angles
///   `+0x638/+0x63A/+0x63C`, matrix `+0x7C`, model `+0x434`, scale `+0x614`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Places the model at `(plane, height - 0x807CBA70, depth)` with the full angle
/// triple and publishes it through the `0x8016A170`/`0x8016A150`/`0x8016A1A0`
/// triple.
///
/// # Safety
/// `actor` must be live and the `+0x434` model holder constructed.
///
/// # Confidence
/// high - the three angle loads, the height offset and the calls are literal.
pub unsafe fn rebuild_lift_spin_upper_806df3b0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DaLiftSpinRotation::at(actor).unk_608(),
        DBaseActor::at(actor).pos().y() - platform::read_f32(crate::platform::rel(0x807C_BA70)),
        DBaseActor::at(actor).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        DaLiftSpinRotation::at(actor).unk_638(),
        DaLiftSpinRotation::at(actor).unk_63a(),
        DaLiftSpinRotation::at(actor).unk_63c(),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle_102 = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, angle_102.as_mut_ptr() as u32);
    let mut angle_100 = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, angle_100.as_mut_ptr() as u32);
    let mut angle_104 = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_104.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + 0x434, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x434, actor + DaLiftSpinRotation::OFFSET_UNK_614);
    abi_call2!(0x8016_A1A0, actor + 0x434, 0);
}

/// Binds the `g3d/bolt.brres` model into the `+0x6AC` holder.
///
/// # Original
/// - Ghidra: `FUN_806df4b0` at `0x806DF4B0` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806df4b0_FUN_806df4b0.c`
///
/// # Arguments
/// * `actor` - lift actor; accessor `+0x3D4`, resource `+0x3F0`, model
///   `+0x6AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_g3d_bolt_brres_807fc3b4` through `0x800DF180`, binds the
/// `DAT_807fc3c4` pane with priority `0x20`, rebinds through [`bind_lift_spin_panes_806df570`] and
/// closes the accessor with `0x800690E0`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both resource strings, the priorities and the four calls are literal.
pub unsafe fn bind_lift_spin_bolt_806df4b0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D4,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_C3C4u32),
        crate::platform::rel(0x807F_C3B4u32)
    );
    crate::game::layouts::DaLiftSpinRotation::at(actor as usize).set_unk_3f0(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaLiftSpinRotation::OFFSET_UNK_3F0, crate::platform::rel(0x807F_C3C4u32));
    let mut slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x6AC,
        slot.as_mut_ptr() as u32,
        actor + 0x3D4,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x6AC);

    crate::platform::in_frame(crate::platform::rel(0x806D_F570u32), || bind_lift_spin_panes_806df570(actor));
    abi_call1!(0x8006_90E0, actor + 0x3D4);
}

/// Binds the two `lift_spin_kinoko` panes into the `+0x3F4` and `+0x434`
/// holders.
///
/// # Original
/// - Ghidra: `FUN_806df570` at `0x806DF570` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806df570_FUN_806df570.c`
///
/// # Arguments
/// * `actor` - lift actor; resource `+0x3F0`, holders `+0x3F4`/`+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_g3d_lift_spin_kinoko_brres_807fc3cc`, binds the
/// `s_lift_spin_kinoko_A_807fc3fc` pane into `+0x3F4` and the
/// `s_lift_spin_kinoko_B_807fc410` pane into `+0x434`, each with priority `0x20`.
///
/// # Safety
/// `actor` must be live and the resource manager initialised.
///
/// # Confidence
/// high - all four resource strings and both binding sequences are literal.
pub unsafe fn bind_lift_spin_panes_806df570(actor: usize) {
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_C3E8u32),
        crate::platform::rel(0x807F_C3CCu32)
    );
    DaLiftSpinRotation::at(actor).set_unk_3f0(resource);

    let model_a = abi_call2!(0x8023_9E30, actor + DaLiftSpinRotation::OFFSET_UNK_3F0, crate::platform::rel(0x807F_C3FCu32));
    let mut slot_a = crate::platform::GuestLocal::new( [model_a]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F4,
        slot_a.as_mut_ptr() as u32,
        actor + 0x3D4,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F4);

    let model_b = abi_call2!(0x8023_9E30, actor + DaLiftSpinRotation::OFFSET_UNK_3F0, crate::platform::rel(0x807F_C410u32));
    let mut slot_b = crate::platform::GuestLocal::new( [model_b]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x434,
        slot_b.as_mut_ptr() as u32,
        actor + 0x3D4,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x434);
}

/// Ends the player-switch for every presence word that is set.
///
/// # Original
/// - Ghidra: `FUN_806df770` at `0x806DF770` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806df770_FUN_806df770.c`
///
/// # Arguments
/// * `actor` - lift actor; four presence words at `+0x698..+0x6A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of the four player slots, checks the word at `+0x698 + slot * 4` and
/// then the global player record at `0x8042A320 + slot * 0x23C`: calls
/// `0x800B3600(slot, 9)` when the record's `+0x381` byte is zero or its `+0x368`
/// word is `9`.
///
/// # Safety
/// `actor` must be live and the global player table initialised.
///
/// # Confidence
/// high - the four-iteration bound, the two record tests and the call are
/// literal.
pub unsafe fn signal_lift_spin_player_slots_806df770(actor: usize) {
    let mut slot = 0usize;
    while slot < 4 {
        let mut reset = false;
        if platform::read_u32(actor + slot * 4 + 0x698) != 0 {
            let record = platform::read_u32(0x8042_A320) as usize + slot * 0x23C;
            if DaLiftSpinRotationRecord::at(record as usize).unk_381() == 0 {
                reset = true;
            } else if DaLiftSpinRotationRecord::at(record as usize).unk_368() == 9 {
                reset = true;
            }
        }
        if reset {
            abi_call2!(0x800B_3600, slot as u32, 9);
        }
        slot += 1;
    }
}

/// Steers the second model by a signed delta, following the facing byte.
///
/// # Original
/// - Ghidra: `FUN_806dfc40` at `0x806DFC40` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dfc40_FUN_806dfc40.c`
///
/// # Arguments
/// * `actor` - lift actor; lock `+0x654`, facing `+0x348`, angles
///   `+0x102`/`+0x63A`.
/// * `delta` - signed angle step.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x654` is zero, adds `delta` to `+0x102` for facing `1` and subtracts
/// it otherwise; then always adds `delta` to `+0x63A` for facing `1` and
/// subtracts it otherwise.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both branches and all four halfword updates are literal.
pub unsafe fn steer_lift_spin_model_806dfc40(actor: usize, delta: i16) {
    if DaLiftSpinRotation::at(actor).unk_654() == 0 {
        let heading = DBaseActor::at(actor).angle().y() as u16;
        if DActor::at(actor).facing() == 1 {
            DBaseActor::at(actor).angle().set_y((heading.wrapping_add(delta as u16)) as i16);
        } else {
            DBaseActor::at(actor).angle().set_y((heading.wrapping_sub(delta as u16)) as i16);
        }
    }
    let tilt = DaLiftSpinRotation::at(actor).unk_63a();
    if DActor::at(actor).facing() == 1 {
        DaLiftSpinRotation::at(actor).set_unk_63a(tilt.wrapping_add(delta as u16));
    } else {
        DaLiftSpinRotation::at(actor).set_unk_63a(tilt.wrapping_sub(delta as u16));
    }
}

/// Initialises the `0x700`-byte flipper actor from its spawn word.
///
/// # Original
/// - Ghidra: `FUN_806ded20` at `0x806DED20` (688 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ded20_FUN_806ded20.c`
///
/// # Arguments
/// * `this` - freshly allocated actor: spawn word `+4`, home position
///   `+0x608..+0x628`, bounding box `+0x474`, colour block `+0xE8`, pane
///   `+0x5F4`, holder `+0x394`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Unpacks the nibbles into `+0x650`/`+0x658`/`+0x6F8`, copies the home
/// transform, builds the `0x800DB180` box and the `0x800DF860` pane, and posts
/// `0x8082DFA8` or `0x8082DEE8` through virtual `+0x18`.
///
/// # Safety
/// `this` must be a writable actor with the `+0x474..+0x6F8` blocks and a valid
/// `+0x394` holder; `[0x80429D28]` must be readable.
///
/// # Confidence
/// medium - the two multi-argument constructors need the file's `extern "C"`
/// transmute wrappers (`call_f64x5_u32x5`, `call_u32x9`), and the two
/// `2^52` constants must stay apart: `0x807CBA60` is `2^52 + 2^31` (signed
/// literals 56/112) while `0x807CBA68` is plain `2^52` (the unsigned nibbles).
pub unsafe fn init_lift_spin_806ded20(this: usize) -> u32 {
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_654(0);
    abi_call1!(crate::platform::rel(0x806D_F4B0), this);

    let word = FBase::at(this).params();
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_6f8(word >> 28);
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_658((word >> 24) & 0xF);
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_650((word >> 4) & 0xF);

    // observed: `li r0,56` / `li r0,112` with `xoris 0x8000` against
    // 0x807CBA60, i.e. the constants are exactly 56.0 and 112.0.
    let fifty_six = 56.0f32;
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_644(112.0);
    call_f32_u32(crate::platform::rel(0x806D_F630), fifty_six, this as u32);

    let eight = platform::read_f32(crate::platform::rel(0x807C_BA40));
    let sixteen = platform::read_f32(crate::platform::rel(0x807C_BA48));
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_6ec(fifty_six);
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_6f0(eight);
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_6f4(platform::read_u32(crate::platform::rel(0x807C_BA44)));
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_4be(platform::read_u8(0x8042_9D28));

    // unknown: 0x800DB180 installs the bounding box at `this+0x474` from five
    // floats and five words; the export does not name the operation.
    call_f64x5_u32x5(
        0x800D_B180,
        fifty_six as f64,
        sixteen as f64,
        eight as f64,
        sixteen as f64,
        platform::read_f32(crate::platform::rel(0x807C_BA4C)) as f64,
        (this + 0x474) as u32,
        this as u32,
        0,
        1,
        0,
    );
    abi_call1!(0x800D_AE80, this + 0x474);

    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_620(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits()));
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_624(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits()));
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_628(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits()));
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_60c(crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits());
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_610(crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits());
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_608(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + fifty_six);
    let one = platform::read_f32(crate::platform::rel(0x807C_BA50));
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_614(one.to_bits());
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_618(one.to_bits());
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_61c(one.to_bits());
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_638(0);
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_63a(0);
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_63c(0);

    let mut first = (word >> 16) & 0xFF;
    let mut second = (word >> 8) & 0xFF;
    if first == 0 {
        first = 8;
    }
    if second == 0 {
        second = 8;
    }
    // observed: `CONCAT44(0x43300000, nibble)` minus 0x807CBA68 (plain 2^52).
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_648(sixteen * (second as f32));

    if (crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_6f8() as i32) == 0 {
        // observed: `cmpl` / `ble` - an unsigned minimum.
        let minimum = if second < first { second } else { first };
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + sixteen * (minimum as f32));
    }

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BA54))));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BA54))));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BA54))));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BA30))));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BA34))));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BA38))));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BA3C))));
    crate::game::layouts::DActor::at(this as usize).unk_328().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BA58))));
    crate::game::layouts::DActor::at(this as usize).unk_328().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BA5C))));
    call_u32x9(
        0x800D_F860,
        (this + DaLiftSpinRotation::OFFSET_UNK_5F4) as u32,
        0x40,
        0x20,
        2,
        0x800,
        0,
        0,
        8,
        0x80,
    );

    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(f32::from_bits(one.to_bits()));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(f32::from_bits(one.to_bits()));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(f32::from_bits(one.to_bits()));
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_6a8(0);
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_660(0);
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_6a9(0);

    if (crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_6f8() as i32) == 0 {
        crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_658(0);
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DFA8));
    } else {
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_DEE8));
    }
    1
}

/// Builds the three beam panels around the actor at heights `y-8`, `2y-8`
/// and `8`.
///
/// All three use the same ten-argument builder `0x800DB180`, then
/// `0x800DAE80` finalises each panel. The stage byte `0x80429D28` is copied to
/// `+0x51E`, `+0x57E` and `+0x5DE`; the last two panels also set the byte `10`
/// and the state word `0x900`.
///
/// # Original
/// - Ghidra: `FUN_806df630` at `0x806DF630` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806df630_FUN_806df630.c`
///
/// # Arguments
/// * `this` - actor owning the three panels (`+0x4D4`, `+0x534`, `+0x594`).
/// * `y` - centre height; the first panel uses `y` and `y-8`, the second
///   `y+(y-8)`, the third `y-(y-8)`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three `0x800DB180` builds, three `0x800DAE80` finalisers and seven field
/// writes.
///
/// # Safety
/// `this` must be a live actor and the three panel records writable.
///
/// # Confidence
/// medium - every float, offset and immediate is literal; the ten-argument
/// builder's contract is not visible in this REL.
pub unsafe fn build_lift_spin_beam_panels_806df630(this: usize, y: f32) {
    let half = platform::read_f32(crate::platform::rel(0x807C_BA40)); // 8.0
    let zero = platform::read_f32(crate::platform::rel(0x807C_BA54)); // 0.0
    let offset = y - half;
    let stage = platform::read_u8(0x8042_9D28);

    // Panel 1: centre `y`, half-height `8.0`, offsets `y-8` and `8-y`.
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_51e(stage);
    call_f32x5_u32x5(
        0x800D_B180,
        y,
        zero,
        half,
        offset,
        -offset,
        (this + 0x4D4) as u32,
        this as u32,
        0,
        1,
        0,
    );
    abi_call1!(0x800D_AE80, this + 0x4D4);

    // Panel 2: centre `y + (y-8)`, offsets `14.0`/`-7.0`, bias `-10240`.
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_57e(stage);
    call_f32x5_u32x5(
        0x800D_B180,
        y + offset,
        zero,
        platform::read_f32(crate::platform::rel(0x807C_BA74)), // 5.0
        platform::read_f32(crate::platform::rel(0x807C_BA78)), // 14.0
        platform::read_f32(crate::platform::rel(0x807C_BA7C)), // -7.0
        (this + 0x534) as u32,
        this as u32,
        (-10240i32) as u32,
        1,
        0,
    );
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_57b(10);
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_570(0x900);
    abi_call1!(0x800D_AE80, this + 0x534);

    // Panel 3: centre `y - (y-8)` (= 8.0), offsets `7.0`/`-14.0`, bias `10240`.
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_5de(stage);
    call_f32x5_u32x5(
        0x800D_B180,
        y - offset,
        zero,
        platform::read_f32(crate::platform::rel(0x807C_BA74)), // 5.0
        platform::read_f32(crate::platform::rel(0x807C_BA80)), // 7.0
        platform::read_f32(crate::platform::rel(0x807C_BA84)), // -14.0
        (this + 0x594) as u32,
        this as u32,
        10240,
        1,
        0,
    );
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_5db(10);
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_5d0(0x900);
    abi_call1!(0x800D_AE80, this + 0x594);
}

/// Runs the generic name/state destructor and optionally frees the object.
///
/// # Original
/// - Ghidra: `FUN_806e0720` at `0x806E0720` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e0720_FUN_806e0720.c`
///
/// # Arguments
/// * `state` - state object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` for any non-null object and `0x802B9280(state)`
/// when `free > 0`.
///
/// # Safety
/// `state` must be null or a live state object.
///
/// # Confidence
/// high - the same word-for-word body as [`destruct_and_free_when_flagged_806511d0`]; only the two `bl`
/// displacements differ (`0x4BA7F0B9`, `0x4BBD8B29`).
pub unsafe fn destroy_state_object_806e0720(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Tracks which of the four players stands on the `lift_spin_kinoko` lift.
///
/// Walks the actor's child list at `+0x484`, keeps the players whose `+0x38C`
/// byte is `1` and which are neither hidden (`0x8013AAA0`), flagged (`0x32`),
/// nor dying (`+0xE0` slot), records per-slot presence in a 4-word local array
/// indexed by the signed byte returned from the `+0x6C` slot, plays the
/// "step on/off" cues and folds the four `+0x678` state words forward. The four
/// `+0x698` presence words are the input of [`signal_lift_spin_player_slots_806df770`].
///
/// # Original
/// - Ghidra: `FUN_806df820` at `0x806DF820` (564 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806df820_FUN_806df820.c`
///
/// # Arguments
/// * `actor` - the lift; x `+0x0AC`, child list `+0x484`, mode `+0x65C`,
///   per-player state `+0x678`, counters `+0x688`, presence `+0x698`, value
///   `+0x6AA` and x offset `+0x6EC`.
///
/// # Returns
/// The mode: `0` when no player was seen, `1` when a player is present and `2`
/// when at least one player carries event flag `0x2B`.
///
/// # Side effects
/// Writes the four state/counter/presence triples, the value halfword, the mode
/// word and plays sound id `9` through `0x800B3720`/`0x800B3750`.
///
/// # Safety
/// `actor` must be live and the `+0x484` list must be a valid
/// `{+4 actor, +0xC next}` chain whose `+0x60` vtable exposes slots `+0x6C` and
/// `+0xE0`.
///
/// # Confidence
/// high - the child walk, the five gates, the signed-byte array index, the
/// magnitude comparison and the four-slot state machine are literal.
pub unsafe fn track_lift_spin_players_806df820(actor: usize) -> u32 {
    // observed: the four words are zeroed at `r1+8` (`r27`/`r30`) and set
    // with `stwx` at `r1 + 8 + tag * 4`, so they live in the original's frame.
    let flags = crate::platform::GuestLocal::at_frame(8, [0u32; 4]);
    let flags_at = flags.as_ptr() as u32;
    let mut mode = 0u32;
    let mut best = 0i32;
    let mut child = crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_484() as usize;

    while child != 0 {
        let subject = DaLiftSpinRotationChild::at(child).unk_4() as usize;
        if DaLiftSpinRotationSubject::at(subject).unk_38c() == 1
            && subject != 0
            && abi_call1!(0x8013_AAA0, subject) == 0
            && abi_call2!(0x8005_6CF0, subject, 0x32) == 0
        {
            // observed: the vtable is at `subject+0x60`, but `this` is
            // `subject`; `vmethod0` cannot express that split.
            let vtable = DaLiftSpinRotationSubject::at(subject).unk_60() as usize;
            let blocked = abi_call1!(platform::read_u32(vtable + 0xE0) as usize, subject);
            if blocked == 0 {
                let tag_pointer =
                    abi_call1!(platform::read_u32(vtable + 0x6C) as usize, subject) as usize;
                // observed: `extsb` then `<<2` - a signed byte index into the
                // 4-word array, with no bounds check in the binary.
                let tag = (ActUnk806dec80TagPointer::at(tag_pointer as usize).unk_0() as i8) as i32;
                let flag_at = flags_at.wrapping_add((tag as u32) << 2) as usize;
                ActUnk806dec80FlagAt::at(flag_at).set_unk_0(1);
                call_f32_u32(
                    0x8012_8E60,
                    crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + crate::game::layouts::DaLiftSpinRotation::at(actor as usize).unk_6ec(),
                    subject as u32,
                );
                if abi_call2!(0x8005_6CF0, subject, 0x2B) != 0 {
                    let value = (DaLiftSpinRotationSubject::at(subject).unk_2520()) as i32;
                    // unknown: 0x802DE514 is `abs` (`srawi`/`xor`/`subf`).
                    if (best as i16 as i32).abs() <= value.abs() {
                        best = value;
                    }
                    mode = 2;
                    ActUnk806dec80FlagAt::at(flag_at).set_unk_0(2);
                }
                if mode == 0 {
                    mode = 1;
                }
            }
        }
        child = DaLiftSpinRotationChild::at(child).unk_c() as usize;
    }

    for i in 0..4usize {
        let state = platform::read_u32(actor + DaLiftSpinRotation::OFFSET_UNK_678 + i * 4);
        let flag = platform::read_u32(flags_at as usize + i * 4);
        if state != 2 && flag == 2 {
            let counter = platform::read_u32(actor + DaLiftSpinRotation::OFFSET_UNK_688 + i * 4) + 1;
            platform::write_u32(actor + DaLiftSpinRotation::OFFSET_UNK_688 + i * 4, counter);
            if counter > 1 {
                platform::write_u32(actor + DaLiftSpinRotation::OFFSET_UNK_688 + i * 4, 2);
                platform::write_u32(actor + DaLiftSpinRotation::OFFSET_UNK_698 + i * 4, 0);
                abi_call3!(0x800B_3720, i as u32, 9, 0);
            }
        }
        if state == 0 && (1..=2).contains(&flag) {
            platform::write_u32(actor + DaLiftSpinRotation::OFFSET_UNK_698 + i * 4, 1);
        }
        if (state == 1 || state == 2) && flag == 0 {
            platform::write_u32(actor + DaLiftSpinRotation::OFFSET_UNK_688 + i * 4, 0);
            platform::write_u32(actor + DaLiftSpinRotation::OFFSET_UNK_698 + i * 4, 0);
            abi_call3!(0x800B_3750, i as u32, 9, 60);
        }
        if flag == 0 {
            platform::write_u32(actor + DaLiftSpinRotation::OFFSET_UNK_698 + i * 4, 0);
        }
        platform::write_u32(actor + DaLiftSpinRotation::OFFSET_UNK_678 + i * 4, flag);
    }

    crate::platform::in_frame(crate::platform::rel(0x806D_F770u32), || signal_lift_spin_player_slots_806df770(actor));
    crate::game::layouts::DaLiftSpinRotation::at(actor as usize).set_unk_6aa(best as i16 as u16);
    crate::game::layouts::DaLiftSpinRotation::at(actor as usize).set_unk_65c(mode);
    mode
}

/// Recomputes the lift's four seat counters from the riders it is carrying.
///
/// Two of the actor's child lists (`this + 0x484 + slot * 0x60` for the two
/// slots read from `0x807CBA88`: `2` and `3`) plus the rider list at `+0x4E4`
/// are walked; every entry whose actor reports kind `+0x38C` `1` or `2` sets
/// the four-word `1` bitmap at its `+0x6C` player selector. The bitmap is then
/// written into the four counters `+0x668`, `+0x66C`, `+0x670`, `+0x674`; when
/// any counter changed the saved angle `+0x602` is snapped into `+0x5F4`.
///
/// # Original
/// - Ghidra: `FUN_806dfa60` at `0x806DFA60` (472 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dfa60_FUN_806dfa60.c`
///
/// # Arguments
/// * `this` - lift actor; child lists `+0x544`/`+0x604` (`+0x484 + slot * 0x60`
///   for `slot` `2` and `3`), rider list `+0x4E4`, counters
///   `+0x668..+0x674`, snap slot `+0x5F4`, saved angle `+0x602`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the four counters and, when one of them changed, copies `+0x602`
/// into `+0x5F4`.
///
/// # Safety
/// Every list node and actor reachable from the three heads must be live, and
/// each actor's `+0x6C` virtual must return a readable player-index byte. The
/// body stores `1` at `occupied[index]` with only an `index != -1` test, so a
/// selector outside `0..3` writes outside the four-word window.
///
/// # Confidence
/// high - the two-key table `0x807CBA88 = {2, 3}`, the `*0x60` stride, the
/// `+4`/`+0xC` node fields, the kind test and the `lha`/`sth` angle copy (a
/// halfword move, not a float) are literal; the Ghidra export's `void`
/// signature ate the `r3` receiver, which the bracket helper passes through.
pub unsafe fn recount_lift_spin_seats_806dfa60(this: usize) {
    let mut occupied = [0u32; 4];

    for table_index in 0..2usize {
        let slot = platform::read_u32(crate::platform::rel(0x807C_BA88) + table_index * 4) as usize;
        let mut node = platform::read_u32(this + slot * 0x60 + 0x484) as usize;
        while node != 0 {
            let actor = DaLiftSpinRotationNode::at(node).unk_4() as usize;
            let kind = DActor::at(actor).kind();
            if kind == 1 || kind == 2 {
                let index = platform::read_u8(actor_method0(actor, 0x6C) as usize) as i8;
                if index != -1 {
                    *occupied.get_unchecked_mut(index as u32 as usize) = 1;
                }
            }
            node = DaLiftSpinRotationNode::at(node).unk_c() as usize;
        }
    }

    let mut node = crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_4e4() as usize;
    while node != 0 {
        let actor = DaLiftSpinRotationNode::at(node).unk_4() as usize;
        let kind = DActor::at(actor).kind();
        if kind == 1 || kind == 2 {
            let index = platform::read_u8(actor_method0(actor, 0x6C) as usize) as i8;
            if index != -1 {
                *occupied.get_unchecked_mut(index as u32 as usize) = 1;
            }
        }
        node = DaLiftSpinRotationNode::at(node).unk_c() as usize;
    }

    // observed: the shipped loop is `ctr = 2` over `this + 8*k` and
    // `occupied + 8*k`, i.e. the counters and the bitmap in pairs.
    let mut changed = 0u32;
    for pair in 0..2usize {
        let first = this + 0x668 + pair * 8;
        let wanted = pair * 2;
        if ActUnk806dec80First::at(first).unk_0() == 0 && occupied[wanted] == 1 {
            changed = 1;
        }
        if ActUnk806dec80First::at(first).unk_0() == 1 && occupied[wanted] == 0 {
            changed = 1;
        }
        ActUnk806dec80First::at(first).set_unk_0(occupied[wanted]);
        if DaLiftSpinRotationFirst::at(first as usize).unk_4() == 0 && occupied[wanted + 1] == 1 {
            changed = 1;
        }
        if DaLiftSpinRotationFirst::at(first as usize).unk_4() == 1 && occupied[wanted + 1] == 0 {
            changed = 1;
        }
        DaLiftSpinRotationFirst::at(first as usize).set_unk_4(occupied[wanted + 1]);
    }

    if changed != 0 {
        crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_5f4(crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_602());
    }
}

/// Re-binds the `lift_spin_kinoko` pane stack and re-seeds its position offsets.
///
/// # Original
/// - Ghidra: `FUN_806defd0` at `0x806D_EFD0` (292 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806defd0_FUN_806defd0.c`
///
/// # Arguments
/// * `this` - live `lift_spin_kinoko` actor (`0x700` bytes, vtable
///   `0x807F_C428`); pane `+0x394`, four panes `+0x474`/`+0x4D4`/`+0x534`/
///   `+0x594`, box `+0x5F4`, home position `+0x620..+0x628`, live position
///   `+0xAC..+0xB4`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls virtual `+0x10` of the `+0x394` pane and virtual `+0xC` of the four
/// panes, runs the presence sweep [`recount_lift_spin_seats_806dfa60`], installs the box parameters
/// `0x80`/`0x10`/`1`/`0x20`/`0x10`, rebuilds the box through `0x800D_F890`,
/// stores the three `home - position` offsets at `+0x62C..+0x634`, calls
/// `0x8006_4F50(this, 0)` and then the three transform writers.
///
/// # Safety
/// `this` must be live; every embedded pane plus the `+0x5F4` box must be
/// constructed.
///
/// # Confidence
/// high - the five virtual calls (slots `0x10`/`0xC`, receivers `this+0x394`
/// and `this+0x474`..`this+0x594`), the five halfword stores, the three
/// `fsubs` pairs and the four tail calls are literal in the raw words.
pub unsafe fn update_lift_spin_806defd0(this: usize) -> u32 {
    vmethod0(this + DActorState::OFFSET_STATE_MGR, 0x10);
    crate::platform::in_frame(crate::platform::rel(0x806D_FA60u32), || recount_lift_spin_seats_806dfa60(this));
    vmethod0(this + 0x474, 0xC);
    vmethod0(this + 0x4D4, 0xC);
    vmethod0(this + 0x534, 0xC);
    vmethod0(this + 0x594, 0xC);

    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_602(0x80);
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_5f8(0x10);
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_5fa(1);
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_5fe(0x20);
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_600(0x10);
    abi_call1!(0x800D_F890, this + DaLiftSpinRotation::OFFSET_UNK_5F4);

    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_62c(crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_620() - crate::game::layouts::DBaseActor::at(this as usize).pos().x());
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_630(crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_624() - crate::game::layouts::DBaseActor::at(this as usize).pos().y());
    crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_634(crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_628() - crate::game::layouts::DBaseActor::at(this as usize).pos().z());

    abi_call2!(0x8006_4F50, this, 0);
    crate::platform::in_frame(crate::platform::rel(0x806D_F1C0u32), || rebuild_lift_spin_transform_806df1c0(this));
    crate::platform::in_frame(crate::platform::rel(0x806D_F2C0u32), || rebuild_lift_spin_lower_806df2c0(this));
    crate::platform::in_frame(crate::platform::rel(0x806D_F3B0u32), || rebuild_lift_spin_upper_806df3b0(this));
    1
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806e0840` at `0x806E0840` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e0840_FUN_806e0840.c`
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
pub unsafe fn call_interface_slot_18_806e0840(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806e0870` at `0x806E0870` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e0870_FUN_806e0870.c`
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
pub unsafe fn call_interface_slot_24_806e0870(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
