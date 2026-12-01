//! `daLineSpinLift_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Sets the bolt position from its second mover and raises the release event.
///
/// # Original
/// - Ghidra: `FUN_806eb540` at `0x806EB540` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eb540_FUN_806eb540.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the mover at `+0x604` with `0x800C1230`/`0x800C12B0`, writes its two
/// words to `+0xAC`/`+0xB0`, and fires state event `0x8082E648` on `+0x394`
/// when the owner object at `+0x670` has no `0x80358E50` binding.
///
/// # Safety
/// `actor`, its mover and the `+0x670` object must be live.
///
/// # Confidence
/// high - the two mover calls, the two word copies and the virtual chain are
/// explicit.
pub unsafe fn fn_806eb540(actor: usize) {
    abi_call1!(0x800C_1230, actor + 0x604);
    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x800C_12B0, position.as_mut_ptr() as u32, actor + 0x604);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(position[0]));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(position[1]));

    let owner = vmethod0(actor + 0x670, 0x28) as usize;
    if vmethod1(owner, 0x10, 0x8035_8E50) == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E648));
    }
}

/// Refreshes the bolt pad latches and raises the carried-item event.
///
/// # Original
/// - Ghidra: `FUN_806eb600` at `0x806EB600` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eb600_FUN_806eb600.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`fn_806eae50`] into two locals, feeds the masks to [`fn_806eb060`],
/// and fires state event `0x8082E688` on `+0x394` when the scan returns `2`.
///
/// # Safety
/// `actor` and its rider list must be live.
///
/// # Confidence
/// high - the scan, the latch update and the event are explicit.
pub unsafe fn fn_806eb600(actor: usize) {
    let mut slot = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut mask = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut held = crate::platform::GuestLocal::<u32>::new( 0u32);
    let result = fn_806eae50(
        actor,
        slot.as_mut_ptr() as u32,
        (mask.as_mut_ptr() as *mut u32) as u32,
        (held.as_mut_ptr() as *mut u32) as u32,
    );
    fn_806eb060(actor, *mask, *held);
    if result == 2 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E688));
    }
}

/// Advances the bolt's carried-item state and its mover position.
///
/// # Original
/// - Ghidra: `FUN_806eb6b0` at `0x806EB6B0` (464 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eb6b0_FUN_806eb6b0.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Scans the riders with [`fn_806eae50`] and [`fn_806eb060`]. On a carried
/// item (`2`) it snaps the speed `+0x6F0` to `+0x6F4`, otherwise it ramps the
/// speed by `0x807CBED4`, clamps it to `+0x6F8` and `0x807CBE98`. Both paths
/// write `+0x66E`, retime the mover `+0x604` with `0x800C1510`, and copy its
/// position to `+0xAC`/`+0xB0`; the first frame of a new state also adjusts
/// the halfword `+0x102` and emits `0x2BE`/`0x2BF` through `0x80199390`.
///
/// # Safety
/// `actor`, its rider list and its mover must be live; the sound manager at
/// `0x80429D60` must be initialised.
///
/// # Confidence
/// medium - the arithmetic, the two clamps and the four calls are explicit;
/// `0x80199390`'s owner word and event ids are kept by address, and the
/// `ldexpf` noise around the float fields is the paired-single artifact.
pub unsafe fn fn_806eb6b0(actor: usize) {
    let flag = platform::read_u8(actor + 0x66E);
    let mut slot = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut mask = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut held = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut position = crate::platform::GuestLocal::new( [0f32; 2]);
    let mut out = crate::platform::GuestLocal::new( [0f32; 2]);

    let result = fn_806eae50(
        actor,
        slot.as_mut_ptr() as u32,
        (mask.as_mut_ptr() as *mut u32) as u32,
        (held.as_mut_ptr() as *mut u32) as u32,
    );
    fn_806eb060(actor, *mask, *held);

    if result == 2 {
        let speed = platform::read_f32(actor + 0x6F4);
        platform::write_f32(actor + 0x6F0, speed);
        if flag == 0 {
            let owner_word = platform::read_u32(actor);
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16).wrapping_sub(slot[0])) as i16);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
            abi_call5!(
                0x8019_9390,
                platform::read_u32(0x8042_9D60),
                0x2BE,
                owner_word,
                position.as_mut_ptr() as u32,
                0
            );
        }
        platform::write_u8(actor + 0x66E, 0);
        call_f32_u32(0x800C_1510, speed, (actor + 0x604) as u32);
    } else {
        let mut speed = platform::read_f32(actor + 0x6F0) + platform::read_f32(crate::platform::rel(0x807C_BED4));
        let floor = platform::read_f32(actor + 0x6F8);
        if speed <= floor {
            speed = floor;
        }
        if flag == 0 {
            let owner_word = platform::read_u32(actor);
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16).wrapping_sub(0x333)) as i16);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
            abi_call5!(
                0x8019_9390,
                platform::read_u32(0x8042_9D60),
                0x2BF,
                owner_word,
                position.as_mut_ptr() as u32,
                0
            );
        } else if platform::read_f32(crate::platform::rel(0x807C_BE98)) <= speed {
            speed = platform::read_f32(crate::platform::rel(0x807C_BE98));
        }
        platform::write_f32(actor + 0x6F0, speed);
        platform::write_u8(actor + 0x66E, 0);
        call_f32_u32(0x800C_1510, speed, (actor + 0x604) as u32);
    }

    abi_call1!(0x800C_1230, actor + 0x604);
    abi_call2!(0x800C_12B0, out.as_mut_ptr() as u32, actor + 0x604);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(out[0]);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(out[1]);
}
