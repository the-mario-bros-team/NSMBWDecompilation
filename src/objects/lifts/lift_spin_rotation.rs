//! `daLiftSpinRotation_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Snaps the second model back and enters the reset state when the frame
/// handler reports `2`.
///
/// # Original
/// - Ghidra: `FUN_806dfcc0` at `0x806DFCC0` (120 bytes)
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
/// When virtual `+0xE4` of the actor returns `2`, calls [`fn_806dfc40`] with the
/// negated `+0x6AA` angle, copies `+0x602` into `+0x5F4` and switches the
/// interface to `0x8082DF28`.
///
/// # Safety
/// `actor` must be live and both the vtable and the interface valid.
///
/// # Confidence
/// high - the return test, the negation and the three stores/calls are literal.
pub unsafe fn fn_806dfcc0(actor: usize) {
    if vmethod0(actor + 0x60, 0xE4) == 2 {
        fn_806dfc40(actor, (platform::read_u16(actor + 0x6AA) as i16).wrapping_neg());
        platform::write_u16(actor + 0x5F4, platform::read_u16(actor + 0x602));
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_DF28));
    }
}

/// Counts the switch timer down and snaps the model when the player leaves the
/// rest height.
///
/// # Original
/// - Ghidra: `FUN_806dff70` at `0x806DFF70` (220 bytes)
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
/// `+0x624 + +0x648`, runs [`fn_806dfc40`] with the negated `+0x6AA` angle,
/// copies `+0x602` into `+0x5F4` and switches the interface to `0x8082DF28`.
///
/// # Safety
/// `actor` must be live and both the vtable and the interface valid.
///
/// # Confidence
/// high - the order of the decrement and the virtual call, the height
/// comparison and both state pointers are literal.
pub unsafe fn fn_806dff70(actor: usize) {
    if platform::read_i32(actor + 0x664) != 0 {
        platform::write_i32(actor + 0x664, platform::read_i32(actor + 0x664) - 1);
    }
    let state = vmethod0(actor + 0x60, 0xE4);
    if platform::read_i32(actor + 0x664) == 0 {
        platform::write_u8(actor + 0x6A8, 0);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_DFA8));
    } else if state == 2 {
        let rest = platform::read_f32(actor + 0x624) + platform::read_f32(actor + 0x648);
        if platform::read_f32(actor + 0xB0) != rest {
            fn_806dfc40(actor, (platform::read_u16(actor + 0x6AA) as i16).wrapping_neg());
            platform::write_u16(actor + 0x5F4, platform::read_u16(actor + 0x602));
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_DF28));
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
/// `0x2C1` is spawned; finally state `2` re-aims through [`fn_806dfc40`] with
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
/// high - the twin body [`fn_806dff70`] fixes the same comparison and
/// `vmethod`/interface layout, and every constant (`0x2C0`/`0x2C1`, `0x6A9 = 2`,
/// interface `0x8082DF68`, negated `+0x6AA`) decodes literally from
/// `0x806DFDB0..0x806DFF44`.
pub unsafe fn fn_806dfdb0(actor: usize) {
    platform::call1(0x8006_CD40, actor as u32);

    let state = vmethod0(actor + 0x60, 0xE4);
    let variant = platform::read_i32(actor + 0x658);
    let (height, clamp) = if variant == 0 {
        let target = platform::read_f32(actor + 0x624) + platform::read_f32(actor + 0x648);
        (target, target <= platform::read_f32(actor + 0xB0))
    } else {
        let target = platform::read_f32(actor + 0x624) - platform::read_f32(actor + 0x648);
        (target, platform::read_f32(actor + 0xB0) <= target)
    };

    if clamp {
        platform::write_f32(actor + 0xB0, height);
        platform::write_u8(actor + 0x6A9, 2);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_DF68));
    } else {
        if platform::read_i32(actor + 0x654) == 0 {
            let sound = platform::read_u32(0x8042_9D60);
            let owner = platform::read_u32(actor);
            if variant == 0 {
                // observed: this branch fills the 16-byte slot at r1+0x10.
                let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
                abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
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
                abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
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
            fn_806dfc40(actor, (platform::read_u16(actor + 0x6AA) as i16).wrapping_neg());
        } else {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_DF68));
        }
    }
}

/// Per-frame step of the `0x760`-byte flipper actor: timer, slide, and the
/// three-state capture/warning machine.
///
/// Counts `+0x660` down, slides `+0xEC` towards `+0x64C` at `0.08` per frame
/// (`+0x658` selects the direction) and then runs the base step `0x8006_CD40`
/// plus virtual `+0xE4`. When the actor has arrived it snaps `+0xB0` to
/// `+0x624` and enters the `0x8082_DEE8` state; when `+0xE4` reports `2` it
/// re-aims by the negated `+0x6AA` angle and enters `0x8082_DF28`; otherwise the
/// `+0x6A9` debounce counts down, posts `0x2C2` and re-aims by `-819`.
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
/// through [`fn_806dfc40`]; runs `0x8006_CD40`; posts sound `0x2C2` through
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
pub unsafe fn fn_806e0110(this: usize) {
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
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DEE8));
    } else if state == 2 {
        if crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_6a9() == 0 {
            fn_806dfc40(
                this,
                (crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_6aa() as i16).wrapping_neg(),
            );
            crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_5f4(crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_602());
        }
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_DF28));
    } else {
        let debounce = crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_6a9();
        if debounce != 0 {
            crate::game::layouts::DaLiftSpinRotation::at(this as usize).set_unk_6a9(debounce - 1);
        }
        if crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_6a9() == 0 {
            if crate::game::layouts::DaLiftSpinRotation::at(this as usize).unk_654() == 0 {
                let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
                abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + 0xAC);
                abi_call5!(
                    0x8019_9390,
                    platform::read_u32(0x8042_9D60),
                    0x2C2,
                    platform::read_u32(this),
                    position.as_mut_ptr() as u32,
                    0
                );
            }
            fn_806dfc40(this, -819);
        }
    }
}
