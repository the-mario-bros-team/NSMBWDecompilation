//! `daGroupID_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8068f0d0Flags, ActUnk8068f0d0Record, ActUnk8068f0d0Spec};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DaGroupIDNew};
use crate::game::layouts::{DaGroupIDSpec};


/// Allocates and constructs the `0x398`-byte object with vtable `0x807E_F664`.
///
/// Requests `0x398` bytes from `0x8016_28C0`, runs the shared base constructor
/// `0x80064110` on the new object, then overwrites its `+0x60` class vtable.
///
/// # Original
/// - Ghidra: `FUN_8068f0d0` at `0x8068_F0D0` (76 bytes)
/// - Symbol: `daGroupID_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8068f0d0_FUN_8068f0d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x398` bytes through `0x8016_28C0`, runs `0x80064110(object)` and
/// writes the class vtable at `+0x60`.
///
/// # Safety
/// The allocator and base constructor must be initialised.
///
/// # Confidence
/// high - the `li r3,0x398` size, the `bl 0x80064110` with `r3` still holding
/// the allocation, and the `0x807E_F664` store are explicit. Same template as
/// [`class_init_8064e5f0`]. Ghidra drops the constructor's `this` argument; the raw
/// `mr r3,r31`-free path shows `r3` is the object.
pub unsafe fn class_init_8068f0d0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x398) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_F664));
    }
    object
}


/// Spawns one object from the 40-byte record table and fills its timing fields.
///
/// The record is `0x8030A040 + spec[0] * 40`. Its fields become the new object's
/// timers and scales and are copied into four engine globals
/// (`0x80429D18/0x80429D20/0x80429D24/0x80429D28`). A screen-effect arm runs
/// first, selected by bit 3 of `record+0x24` and by `spec[0xD]`; bit 0 of `*flags`
/// is set on success and bit 3 of `*flags` is the "already spawned" early-out.
///
/// # Original
/// - Ghidra: `FUN_8068f220` at `0x8068F220` (656 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068f220_FUN_8068f220.c`
///
/// # Arguments
/// * `this` - owner passed to the spawner (`r3`).
/// * `spec` - spec block: index `+0`, `+2`/`+4` offsets, `+6` timer word,
///   `+8` spawn argument, `+0xD` effect selector.
/// * `flags` - byte pointer; bit 3 early-outs, bit 0 is set on success (`r5`).
/// * `extra` - stored verbatim at `new + 0x350` (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `spec` must point to 14 readable bytes and `flags` to one writable byte; the
/// record table must be filled (it is zero at file level).
///
/// # Confidence
/// medium - every field, the four-global block and both clamp-to-`512.0` scales
/// are literal; the record table contents and the `0x80064680` spawner contract
/// are inputs from `main.dol`. `observed:` the `stfs f1,16(r1)` stores the
/// result of whichever of the four `0x80068BC0..0x80068D70` calls ran, as the
/// third word of the position at `r1+8`, so this body has no float parameter.
pub unsafe fn spawn_group_object_8068f220(this: usize, spec: usize, flags: usize, extra: u32) {
    let index = ActUnk8068f0d0Spec::at(spec).unk_0() as usize;
    let record = 0x8030_A040usize + index * 40;
    let id = ActUnk8068f0d0Record::at(record as usize).unk_0() as u32;

    abi_call1!(0x8010_17B0, id);

    if ActUnk8068f0d0Flags::at(flags).unk_0() & 8 != 0 {
        return;
    }

    let screen = platform::read_u32(0x8042_9D48) as usize;
    let selector = DaGroupIDSpec::at(spec).unk_d() != 0;
    // observed: each arm returns the depth in `f1`, stored as the position's
    // third word (`stfs f1,0x10(r1)`).
    let depth = if ActUnk8068f0d0Record::at(record as usize).unk_24() & 8 != 0 {
        if selector {
            call_f32_1(0x8006_8D70, screen as u32)
        } else {
            call_f32_1(0x8006_8CE0, screen as u32)
        }
    } else if selector {
        call_f32_1(0x8006_8C50, screen as u32)
    } else {
        call_f32_1(0x8006_8BC0, screen as u32)
    };

    // observed: two signed-`s32` -> `f64` conversions against
    // `0x807C9C58` (`2^52 + 2^31`), narrowed by `fsubs`. The `neg` after
    // `subf r5,r7,r5` turns `spec[4] - record[8]` into `record[8] - spec[4]`.
    let dy = (ActUnk8068f0d0Record::at(record as usize).unk_8() as i32 - DaGroupIDSpec::at(spec).unk_4() as i32) as f32;
    let dx = (ActUnk8068f0d0Record::at(record as usize).unk_4() as i32 + DaGroupIDSpec::at(spec).unk_2() as i32) as f32;
    // `addi r6,r1,8`: 0x80064680 keeps this slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [dx, dy, depth]);

    platform::write_u16(0x8042_9D18, DaGroupIDSpec::at(spec).unk_6());
    platform::write_u8(0x8042_9D28, DaGroupIDSpec::at(spec).unk_d());
    let hi = platform::read_u8(0x8042_9D19);
    let lo = platform::read_u8(0x8042_9D18);
    platform::write_u32(0x8042_9D20, 0);
    platform::write_u32(0x8042_9D24, 0);
    // observed: 0x802DD1EC returns the high word in `r3` and the low word in
    // `r4` (`stw r4,0x4(r25)` / `stw r3,-0x6320(r24)`), and `u64` is
    // `(r3 << 32) | r4`; the second arm overwrites the first when both bytes
    // are non-zero.
    let query = crate::platform::guest_fn!(0x802D_D1ECusize, fn(u32, u32, u32) -> u64);
    if hi != 0 {
        let mask = query(0, 1, hi as u32 - 1);
        platform::write_u32(0x8042_9D20, (mask >> 32) as u32);
        platform::write_u32(0x8042_9D24, mask as u32);
    }
    if lo != 0 {
        let mask = query(0, 1, lo as u32 - 1);
        platform::write_u32(0x8042_9D20, (mask >> 32) as u32);
        platform::write_u32(0x8042_9D24, mask as u32);
    }

    let new = abi_call6!(
        0x8006_4680,
        id,
        this,
        DaGroupIDSpec::at(spec).unk_8(),
        position.as_mut_ptr() as usize,
        0,
        DaGroupIDSpec::at(spec).unk_d()
    ) as usize;
    if new == 0 {
        return;
    }

    DaGroupIDNew::at(new).set_unk_349(platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120F));
    DaGroupIDNew::at(new).set_unk_34c(flags as u32);
    DaGroupIDNew::at(new).set_unk_350(extra);
    DaGroupIDNew::at(new).set_unk_354(platform::read_u16(0x8042_9D18));
    DaGroupIDNew::at(new).set_unk_358(platform::read_u32(0x8042_9D20));
    DaGroupIDNew::at(new).set_unk_35c(platform::read_u32(0x8042_9D24));
    DaGroupIDNew::at(new).set_unk_364(ActUnk8068f0d0Record::at(record as usize).unk_24());

    // observed: `record+0x14`/`+0x18` are read with `lwz` + `xoris` + `lfd`, so
    // they are signed integers, not floats.
    let sy = ActUnk8068f0d0Record::at(record as usize).unk_18() as i32 as f32;
    let sx = ActUnk8068f0d0Record::at(record as usize).unk_14() as i32 as f32;
    let sy = if sy < 512.0 { 512.0 } else { sy };
    let sx = if sx < 512.0 { 512.0 } else { sx };
    DaGroupIDNew::at(new).set_unk_318(sx * 2.0);
    DaGroupIDNew::at(new).set_unk_31c(sy * 2.0);

    ActUnk8068f0d0Flags::at(flags).set_unk_0(ActUnk8068f0d0Flags::at(flags).unk_0() | 1);
}
