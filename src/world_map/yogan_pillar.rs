//! `daWmYoganPillar_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the actor whose class vtable is `0x80818ED0`.
///
/// # Original
/// `FUN_80786540`, `0x80786540`, 352 bytes,
/// `work/ghidra/rel-d_basesNP/export/80786540_FUN_80786540.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x80169CD0`, `0x80168D10`,
/// `0x8016A5E0`, `0x8015FC90`, `0x802D7AA0` twice; writes `+0x60`,
/// `+0x184..+0x278`, `+0x2BC`, `+0x3D0..+0x508`.
///
/// # Safety
/// `actor` must be writable and the base/NW4R constructors initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn fn_80786540(actor: usize) {
    // observed: 0x802DCD74 supplies `this`; omitted.
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_8ED0));
    abi_call1!(0x8006_9020, actor + 0x18C);
    platform::write_u32(actor + 0x1A8, 0);
    abi_call1!(0x8016_9CD0, actor + 0x1AC);
    abi_call1!(0x8016_8D10, actor + 0x1EC);
    platform::write_u32(actor + 0x1EC, crate::platform::rel(0x807E_3E98));
    platform::write_u32(actor + 0x224, 0);
    platform::write_u32(actor + 0x228, 0x8032_95D8);
    platform::write_u32(actor + 0x22C, 0);
    platform::write_u32(actor + 0x230, 0);
    abi_call1!(0x8016_A5E0, actor + 0x234);
    platform::write_u32(actor + 0x228, 0x8032_9578);
    platform::write_u32(actor + 0x250, 0);

    platform::write_u32(actor + 0x260, crate::platform::rel(0x8081_8F78));
    platform::write_u32(actor + 0x264, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x268, crate::platform::rel(0x8081_8FA8));
    platform::write_u32(actor + 0x26C, crate::platform::rel(0x8081_8FC0));
    platform::write_u32(actor + 0x270, actor as u32);
    platform::write_u32(actor + 0x274, 0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x278,
        actor + 0x264,
        actor + 0x268,
        crate::platform::rel(0x8083_2C90u32)
    );
    platform::write_u32(actor + 0x260, crate::platform::rel(0x8081_8F48));

    abi_call1!(0x802D_7AA0, actor + 0x2BC);
    platform::write_u32(actor + 0x2BC, 0x8032_9958);
    platform::write_u32(actor + 0x3D0, 0);
    platform::write_u32(actor + 0x3D4, 0);
    platform::write_u8(actor + 0x3D8, 0);
    platform::write_u8(actor + 0x3D9, 0);
    platform::write_u32(actor + 0x3DC, 0);
    platform::write_u32(actor + 0x3E0, 0);
    abi_call1!(0x802D_7AA0, actor + 0x3E4);
    platform::write_u32(actor + 0x3E4, 0x8032_9958);
    platform::write_u32(actor + 0x4F8, 0);
    platform::write_u32(actor + 0x4FC, 0);
    platform::write_u8(actor + 0x500, 0);
    platform::write_u8(actor + 0x501, 0);
    platform::write_u32(actor + 0x504, 0);
    platform::write_u32(actor + 0x508, 0);
    // observed: 0x802DCDC0 is a compiler save/restore thunk; omitted.
}

/// Releases one member object, then the class itself when `size > 0`.
///
/// # Original
/// - Ghidra: `FUN_807866A0` at `0x807866A0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807866a0_FUN_807866a0.c`
///
/// # Arguments
/// - `object`: object pointer; the function is a no-op when it is null.
/// - `size`: the deleting-destructor flag; only `> 0` triggers teardown.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls the class teardown helper `0x802B9280` when both guards hold. The
/// export prints no arguments for that call, so the receiver is passed from `r3`
/// as in every sibling release wrapper.
///
/// # Safety
/// `object` must be null or a live instance of this class.
///
/// # Confidence
/// medium - the guards are literal; the teardown helper's identity is unknown
/// and its dropped receiver is restored from the call site.
pub unsafe fn fn_807866a0(object: usize, size: i32) -> usize {
    if object != 0 && size > 0 {
        // unknown: 0x802B9280 is the class teardown helper; the export drops
        // its receiver, which is still the object in r3.
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Releases one member object, then the class itself when `size > 0`.
///
/// # Original
/// - Ghidra: `FUN_807866E0` at `0x807866E0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807866e0_FUN_807866e0.c`
///
/// # Arguments
/// - `object`: object pointer; null is allowed.
/// - `size`: the deleting-destructor flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Identical to [`fn_807866a0`]: calls `0x802B9280` only for a live object with
/// `size > 0`.
///
/// # Safety
/// `object` must be null or a live instance of this class.
///
/// # Confidence
/// high - byte-identical to [`fn_807866a0`].
pub unsafe fn fn_807866e0(object: usize, size: i32) -> usize {
    if object != 0 && size > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Destroys the `+0x18` member, then the object when `size > 0`.
///
/// # Original
/// - Ghidra: `FUN_80786720` at `0x80786720` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786720_FUN_80786720.c`
///
/// # Arguments
/// - `object`: object pointer; null is allowed.
/// - `size`: the deleting-destructor flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(object + 0x18, 0)` for the embedded member, then
/// `0x802B9280(object)` when `size > 0`.
///
/// # Safety
/// `object + 0x18` must be a live member when `object` is non-null.
///
/// # Confidence
/// high - both guards and both calls are literal.
pub unsafe fn fn_80786720(object: usize, size: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F9F0, object + 0x18, 0);
        if size > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Destroys the `+0x18` member, then the object when `size > 0`.
///
/// # Original
/// - Ghidra: `FUN_80786780` at `0x80786780` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786780_FUN_80786780.c`
///
/// # Arguments
/// - `object`: object pointer; null is allowed.
/// - `size`: the deleting-destructor flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Identical to [`fn_80786720`].
///
/// # Safety
/// `object + 0x18` must be a live member when `object` is non-null.
///
/// # Confidence
/// high - byte-identical to [`fn_80786720`].
pub unsafe fn fn_80786780(object: usize, size: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F9F0, object + 0x18, 0);
        if size > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Initialises the firepillar's transform, per-player constants and two runtime
/// objects.
///
/// # Original
/// - Ghidra: `FUN_80786980` at `0x80786980` (360 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786980_FUN_80786980.c`
///
/// # Arguments
/// - `actor`: the object; transform at `+0x7C`, position `+0xAC..+0xB4`,
///   player/variant byte at `+0x04`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs the model setup [`fn_80786cf0`] and the matrix reset [`fn_80786c00`],
/// copies the position into the shadow records at `+0x128` and `+0x254`,
/// clamps y to `table[+0x807CF984] - table[+0x807CF9CC]`, allocates the
/// `0x1C`-byte and `0x40`-byte objects at `+0x2B4`/`+0x2B8`, installs vtables
/// `0x803214B0` and `0x80814A34`, and clears the `+0x50C`/`+0x514`/`+0x515`
/// state bytes.
///
/// # Safety
/// `actor` must be a live, writable object; the pool tables at `0x807CF960`
/// and `0x807CF984` must be readable.
///
/// # Confidence
/// high - every store, table index and allocator size is literal.
pub unsafe fn fn_80786980(actor: usize) -> u32 {
    fn_80786cf0(actor);
    let initial = platform::read_u32(crate::platform::rel(0x807C_F9D8));
    platform::write_u32(actor + 0x128, platform::read_u32(actor + 0xAC));
    platform::write_u32(actor + 0x12C, platform::read_u32(actor + 0xB0));
    platform::write_u32(actor + 0x130, platform::read_u32(actor + 0xB4));
    platform::write_u32(actor + 0x134, initial);
    fn_80786c00(actor);

    let index = (platform::read_u32(actor + 4) & 0xFF) as usize * 4;
    platform::write_u32(actor + 0x254, platform::read_u32(actor + 0xAC));
    let high = platform::read_f32(crate::platform::rel(0x807C_F984) + index);
    let low = platform::read_f32(crate::platform::rel(0x807C_F9CC) + index);
    platform::write_u32(actor + 0x25C, platform::read_u32(actor + 0xB4));
    platform::write_u8(actor + 0x515, 0);
    platform::write_f32(actor + 0xB0, high - low);
    platform::write_f32(actor + 0x258, high - low);

    // unknown: 0x802B9210 is the fixed-size allocator; 0x1C is the record size.
    let record = abi_call1!(0x802B_9210, 0x1C) as usize;
    if record != 0 {
        platform::write_u32(record, 0x8032_14B0);
        platform::write_u32(record + 4, 0);
        platform::write_u32(record + 8, 0);
        platform::write_u8(record + 0x0C, 0);
        platform::write_u8(record + 0x0D, 0);
        platform::write_u8(record + 0x0E, 0);
        platform::write_u32(record + 0x18, 0);
    }
    platform::write_u32(actor + 0x2B4, record as u32);

    let index = (platform::read_u32(actor + 4) & 0xFF) as usize * 4;
    let first = platform::read_u16(crate::platform::rel(0x807C_F960) + index) as i16;
    platform::write_u32(record + 0x18, (crate::platform::rel(0x807C_F960) + index) as u32);
    let second = platform::read_u16(crate::platform::rel(0x807C_F962) + index) as i16;
    platform::write_u32(record + 4, (first as i32 - 1) as u32);
    platform::write_u32(record + 8, second as i32 as u32);

    // unknown: 0x802B9210 again, now for the 0x40-byte colour/curve record.
    let curve = abi_call1!(0x802B_9210, 0x40) as usize;
    let colour = platform::read_u32(crate::platform::rel(0x807C_F9DC));
    if curve != 0 {
        platform::write_u32(curve, crate::platform::rel(0x8081_4A34));
        platform::write_u32(curve + 0x0C, colour);
        platform::write_u32(curve + 0x20, 0);
        platform::write_u8(curve + 0x28, 0);
    }
    platform::write_u32(actor + 0x2B8, curve as u32);
    platform::write_u32(
        curve + 0x3C,
        (crate::platform::rel(0x807C_F96C) + (platform::read_u32(actor + 4) & 0xFF) as usize * 8) as u32,
    );
    platform::write_u32(actor + 0x510, 0);
    platform::write_u8(actor + 0x50C, 0);
    platform::write_u8(actor + 0x514, 0);
    1
}

/// Rebuilds the firepillar's `+0x7C` matrix from the current position and angle.
///
/// # Original
/// - Ghidra: `FUN_80786C00` at `0x80786C00` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786c00_FUN_80786c00.c`
///
/// # Arguments
/// - `actor`: object; position `+0xAC..+0xB4`, angles `+0x100..+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the part at `+0x1AC`, builds the matrix at `+0x7C` with
/// `0x8016EF50`, then rebinds the part with `0x8016A170`/`0x8016A1A0`.
///
/// # Safety
/// `actor` must be live and the part adapter at `+0x1AC` initialised.
///
/// # Confidence
/// high - the three angle copies, the helper pair and the constants are literal.
pub unsafe fn fn_80786c00(actor: usize) {
    let mut x = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x100));
    let mut y = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x102));
    let mut z = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x104));
    abi_call1!(0x801C_0BD0, actor + 0x7C);
    abi_call4!(
        0x8016_EF50,
        actor + 0x7C,
        (x.as_mut_ptr() as *mut u16) as u32,
        (y.as_mut_ptr() as *mut u16) as u32,
        (z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(0x8016_A170, actor + 0x1AC, actor + 0x7C);
    abi_call2!(0x8016_A1A0, actor + 0x1AC, 0);
}

/// Loads `g3d_model.brres`/`cobfirepillar` and builds the animated part.
///
/// # Original
/// - Ghidra: `FUN_80786CF0` at `0x80786CF0` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786cf0_FUN_80786cf0.c`
///
/// # Arguments
/// - `actor`: object; resource accessor `+0x18C`, holder `+0x1A8`, part
///   `+0x1AC`, animation wrapper `+0x224` and `+0x228`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mounts the stage archive (`0x800DF180`, strings `0x80818E78` and
/// `0x80818E68`), constructs the part and its animation, binds the pane at
/// `0x80169F80` and releases the accessor. The class name is inferred from the
/// exported strings.
///
/// # Safety
/// `actor` must be live and the archive system initialised.
///
/// # Confidence
/// medium - all calls and offsets are literal; the two strings are cited by
/// address and the class name is inferred.
pub unsafe fn fn_80786cf0(actor: usize) {
    // unknown: 0x800690C0 builds a resource accessor; 0x80377C48 is the arena
    // handle and 0x20 the alignment.
    abi_call5!(
        0x8006_90C0,
        actor + 0x18C,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );
    let holder = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_8E78u32),
        crate::platform::rel(0x8081_8E68u32),
    );
    platform::write_u32(actor + 0x1A8, holder);
    let mut model = crate::platform::GuestLocal::new( abi_call2!(0x8023_9E30, actor + 0x1A8, crate::platform::rel(0x8081_8E78u32)));
    abi_call6!(
        0x8016_9D90,
        actor + 0x1AC,
        (model.as_mut_ptr() as *mut u32) as u32,
        actor + 0x18C,
        0x27,
        1,
        0
    );
    let mut pane = crate::platform::GuestLocal::new( abi_call2!(0x8023_A270, actor + 0x1A8, crate::platform::rel(0x8081_8E78u32)));
    platform::write_u32(actor + 0x224, *pane);
    abi_call6!(
        0x8016_7420,
        actor + 0x228,
        (model.as_mut_ptr() as *mut u32) as u32,
        (pane.as_mut_ptr() as *mut u32) as u32,
        actor + 0x18C,
        0,
        1
    );
    abi_call5!(
        0x8016_7800,
        actor + 0x228,
        actor + 0x1AC,
        (pane.as_mut_ptr() as *mut u32) as u32,
        0,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_F9E0)),
        (actor + 0x1AC) as u32,
        (actor + 0x228) as u32,
    );
    abi_call1!(0x800F_2A20, actor + 0x1AC);
    abi_call1!(0x8006_90E0, actor + 0x18C);
}

/// Starts the firepillar's animation on the two runtime objects.
///
/// # Original
/// - Ghidra: `FUN_80786E10` at `0x80786E10` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786e10_FUN_80786e10.c`
///
/// # Arguments
/// - `actor`: object; records at `+0x2B4`/`+0x2B8`, variant byte at `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops the `+0x2B4` record, re-arms the `+0x2B8` curve with
/// `0x801038F0`, then sets its two rates from the per-player tables
/// `0x807CF96C` (stride `8`) and `0x807CF990` (stride `4`), and marks
/// `+0x510` started.
///
/// # Safety
/// `actor` must be live with both records allocated.
///
/// # Confidence
/// high - the table strides, stores and three calls are literal.
pub unsafe fn fn_80786e10(actor: usize) {
    abi_call1!(0x8010_2E00, platform::read_u32(actor + 0x2B4));
    abi_call3!(
        0x8010_38F0,
        platform::read_u32(actor + 0x2B8),
        0,
        0xFFFF_FFFF
    );
    let index = (platform::read_u32(actor + 4) & 0xFF) as usize;
    call_f32_u32(
        0x8010_3A10,
        platform::read_f32(crate::platform::rel(0x807C_F96C) + index * 8),
        platform::read_u32(actor + 0x2B8),
    );
    call_f32_u32(
        0x8010_3A20,
        platform::read_f32(crate::platform::rel(0x807C_F990) + index * 4),
        platform::read_u32(actor + 0x2B8),
    );
    platform::write_u32(actor + 0x510, 1);
}

/// Advances the point-result date-file model's spin and state transition.
///
/// The spin follows the per-index target angle `-35/-5/130` with the speed
/// `220/260/280` and stops on the target. The transform vector is
/// `{ +0xDC, +0xE0 + obj[+0x0C], +0xE4 }` handed to `0x8016A150`. The two
/// transition arms use the 90/270 degree windows on `obj[+0x38]-obj[+0x34]`
/// and the next-state arms compare the `+0x510` frame counter with the per-index
/// frame tables `{2,1,2}` and `{2,3,2}`.
///
/// # Original
/// - Ghidra: `FUN_80786ea0` at `0x80786EA0` (1,008 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786ea0_FUN_80786ea0.c`
///
/// # Arguments
/// * `this` - the date-file screen object; tables at `0x807CF960`, transform
///   object `+0x2B8`, angle `+0x258`, scratch `+0x50C..+0x515`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the spin angle, the model position and the transition block; calls the
/// two angle setters on `+0x2B8`.
///
/// # Safety
/// `this` and `[this+0x2B8]` must be live.
///
/// # Confidence
/// medium - the two spin arms, the two transition arms and all seven per-index
/// tables are literal; `0x801037C0`, `0x80103A10`, `0x80103A20` stay
/// address-only. The export's `unaff_GQR0`/`ldexpf` is the `f31` `qr0` spill,
/// not paired-single math. The pool labels of the spec are swapped:
/// `0x807CF9E4 = 90.0` and `0x807CF9E8 = 270.0`.
pub unsafe fn fn_80786ea0(this: usize) {
    let index = (platform::read_u32(this + 4) & 0xFF) as usize;
    let object = platform::read_u32(this + 0x2B8) as usize;

    // observed: spin - run to the per-index target angle, or step by the speed.
    if platform::read_u8(this + 0x515) != 0 {
        let target = platform::read_f32(crate::platform::rel(0x807C_F984) + index * 4);
        let angle = platform::read_f32(this + 0x258);
        if target <= angle {
            platform::write_f32(this + 0x258, target);
        } else {
            let angular_speed = call_u32_f64(0x8010_2E00, platform::read_u32(this + 0x2B4));
            let step =
                platform::read_f32(crate::platform::rel(0x807C_F9CC) + index * 4) as f64 / angular_speed;
            platform::write_f32(this + 0x258, angle + step as f32);
        }
    }

    abi_call1!(0x8010_37C0, object);
    let position = crate::platform::GuestLocal::new( [
        platform::read_f32(this + 0xDC),
        platform::read_f32(this + 0xE0) + platform::read_f32(object + 0x0C),
        platform::read_f32(this + 0xE4),
    ]);
    abi_call2!(0x8016_A150, this + 0x1AC, position.as_ptr());
    if platform::read_u8(object + 0x14) != 0 {
        let frame = platform::read_i32(this + 0x510) + 1;
        platform::write_i32(this + 0x510, frame);
    }

    let base_angle = platform::read_f32(crate::platform::rel(0x807C_F96C) + index * 8);
    if platform::read_u8(this + 0x514) != 0 {
        if platform::read_u8(this + 0x50C) == 0 {
            // observed: 270-degree window, angle A (0.8 / 1.0 / 2.25).
            let threshold = platform::read_f32(crate::platform::rel(0x807C_F9E8));
            let top = platform::read_f32(object + 0x38);
            let low = platform::read_f32(object + 0x34);
            if top - low < threshold && threshold <= top {
                call_f32_u32(0x8010_3A10, base_angle, object as u32);
                platform::write_u8(this + 0x514, 0);
                call_f32_u32(
                    0x8010_3A20,
                    platform::read_f32(crate::platform::rel(0x807C_F990) + index * 4),
                    object as u32,
                );
            }
        } else {
            // observed: 90-degree window, angle B (2.0 / 2.5 / 3.25).
            let threshold = platform::read_f32(crate::platform::rel(0x807C_F9E4));
            let top = platform::read_f32(object + 0x38);
            let low = platform::read_f32(object + 0x34);
            if top - low < threshold && threshold <= top {
                call_f32_u32(0x8010_3A10, base_angle, object as u32);
                platform::write_u8(this + 0x514, 0);
                call_f32_u32(
                    0x8010_3A20,
                    platform::read_f32(crate::platform::rel(0x807C_F99C) + index * 4),
                    object as u32,
                );
            }
        }
    }

    if platform::read_u8(this + 0x514) == 0 {
        let step = (platform::read_f32(crate::platform::rel(0x807C_F99C) + index * 4)
            - platform::read_f32(crate::platform::rel(0x807C_F990) + index * 4))
            * platform::read_f32(crate::platform::rel(0x807C_F9EC)); // observed: 0.5
        if platform::read_u8(this + 0x50C) != 0 {
            // observed: frame table {2, 1, 2} at +0x54, 90-degree window.
            if platform::read_i32(this + 0x510)
                == platform::read_u32(crate::platform::rel(0x807C_F9B4) + index * 4) as i32
            {
                let threshold = platform::read_f32(crate::platform::rel(0x807C_F9E4));
                let top = platform::read_f32(object + 0x38);
                let low = platform::read_f32(object + 0x34);
                if top - low < threshold && threshold <= top {
                    call_f32_u32(0x8010_3A10, step + base_angle, object as u32);
                    platform::write_i32(this + 0x510, 0);
                    platform::write_u8(this + 0x50C, 0);
                    platform::write_u8(this + 0x514, 1);
                    call_f32_u32(
                        0x8010_3A20,
                        step + platform::read_f32(crate::platform::rel(0x807C_F990) + index * 4),
                        object as u32,
                    );
                }
            }
        } else {
            // observed: frame table {2, 3, 2} at +0x60, 270-degree window.
            if platform::read_i32(this + 0x510)
                == platform::read_u32(crate::platform::rel(0x807C_F9C0) + index * 4) as i32
            {
                let threshold = platform::read_f32(crate::platform::rel(0x807C_F9E8));
                let top = platform::read_f32(object + 0x38);
                let low = platform::read_f32(object + 0x34);
                if top - low < threshold && threshold <= top {
                    call_f32_u32(0x8010_3A10, step + base_angle, object as u32);
                    platform::write_i32(this + 0x510, 0);
                    platform::write_u8(this + 0x50C, 1);
                    platform::write_u8(this + 0x514, 1);
                    call_f32_u32(
                        0x8010_3A20,
                        step + platform::read_f32(crate::platform::rel(0x807C_F990) + index * 4),
                        object as u32,
                    );
                }
            }
        }
    }
}
