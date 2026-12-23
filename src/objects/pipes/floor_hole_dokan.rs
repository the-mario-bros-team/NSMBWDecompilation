//! `daFloorHoleDokan_c`: 13 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor};


/// Runs one frame of the pendulum actor's pivot update.
///
/// `0x80682F40(this)` (the channel recompute) and `0x806830D0(this)` run first.
/// Then the signed step `+0xAB2` is added to the yaw `+0x104` and to the three
/// halves `+0xAB4/+0xAB6/+0xAB8` when the direction byte `+0x348` is clear, and
/// subtracted when it is set. Both controllers are re-placed: the `+0x92C` node
/// takes the `400.0`/`0.0` box through `0x800DB7D0` with the angle
/// `16099 + yaw`, then its slots `+0x0C` and `+0x10` run; the three `0x3D4` and
/// three `0x680` `0xE4`-byte blocks are flushed through `0x8007FDA0`. When
/// `+0xAA8` is set, each non-zero channel float `+0xABC + i*4` is pushed into
/// the live player of slot `i` through `0x80057820`.
///
/// # Original
/// - Ghidra: `FUN_80683200` at `0x8068_3200` (420 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80683200_FUN_80683200.c`
///
/// # Arguments
/// * `this` - pendulum actor; direction `+0x348`, yaw `+0x104`, step `+0xAB2`,
///   three halves `+0xAB4..+0xAB8`, node `+0x92C`, blocks `+0x3D4`/`+0x680`,
///   flag `+0xAA8`, channels `+0xABC`.
///
/// # Returns
/// Nothing (`r3` is dead at the epilogue).
///
/// # Side effects
/// Writes four halves, one node transform (two virtual slots), six geometry
/// blocks, and up to four player parameters.
///
/// # Safety
/// `this` must be a live pendulum actor with a valid `+0x92C` vtable.
///
/// # Confidence
/// high - the two prologue calls, both direction arms, the three `0xE4` blocks
/// per run, the `16099` (`0x3EE3`) angle base, the `24.0`/`-16.0`/`0.0`
/// position pair and the `4`-element channel loop are literal. The
/// `psq_l`/`psq_st` pair is the plain `f32` spill of `f31` under GQR0 and the
/// `ldexpf` guards are compiler noise. The three register copies that feed
/// `0x800DB7D0` are `fneg f3,f1`, `fmr f4,f2`, `fmr f5,f3` (`0xFC600850`,
/// `0xFC801090`, `0xFCA01890`), i.e. `(400.0, 0.0, -400.0, 0.0, -400.0)`.
pub unsafe fn fn_80683200(this: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8068_2F40u32), || fn_80682f40(this));
    abi_call1!(crate::platform::rel(0x8068_30D0), this);

    let step = platform::read_u16(this + 0xAB2) as i16;
    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        let yaw = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((yaw.wrapping_add(step) as u16) as i16);
        for off in [0xAB4usize, 0xAB6, 0xAB8] {
            let value = platform::read_u16(this + off) as i16;
            platform::write_u16(this + off, value.wrapping_add(step) as u16);
        }
    } else {
        let yaw = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((yaw.wrapping_sub(step) as u16) as i16);
        for off in [0xAB4usize, 0xAB6, 0xAB8] {
            let value = platform::read_u16(this + off) as i16;
            platform::write_u16(this + off, value.wrapping_sub(step) as u16);
        }
    }

    let radius = platform::read_f32(crate::platform::rel(0x807C_9754)); // 400.0
    let zero = platform::read_f32(crate::platform::rel(0x807C_9758)); // 0.0
    let angle = ((crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16 as i32 + 0x3EE3) as u32;
    let node = this + 0x92C;
    call_f32x5_u32x2(
        0x800D_B7D0,
        radius,
        zero,
        -radius,
        zero,
        -radius,
        node as u32,
        angle,
    );
    vmethod0(node, 0x0C);
    vmethod0(node, 0x10);

    for k in 0..3usize {
        abi_call1!(0x8007_FDA0, this + 0x3D4 + k * 0xE4);
        abi_call1!(0x8007_FDA0, this + 0x680 + k * 0xE4);
    }

    if platform::read_u32(this + 0xAA8) != 0 {
        let neutral = platform::read_f32(crate::platform::rel(0x807C_9758)); // 0.0
        for i in 0..4usize {
            let value = platform::read_f32(this + 0xABC + i * 4);
            // observed: `fc1f0000` compares against the `f31` copy of 0.0.
            if value != neutral {
                let player = abi_call1!(0x8005_F900, i as u32) as usize;
                if player != 0 {
                    call_f32_u32(0x8005_7820, value, player as u32);
                }
            }
        }
    }
}


/// Loads one variant of the `circle_ground_holeD` model.
///
/// # Original
/// `FUN_80682900`, `0x80682900`, 192 bytes,
/// `work/ghidra/rel-d_basesNP/export/80682900_FUN_80682900.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x9A0` and the
///   variant index is read from `+0xAAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Selects the BRRES, name and pane strings from the tables at `0x807ED188`,
/// `0x807ED1D8` and `0x807ED1E0`, stores the container at `+0x9D8`, and binds
/// the model at `+0x9E0`.
///
/// # Safety
/// `actor` must be a live actor; `+0xAAC` must index the tables in range.
///
/// # Confidence
/// high - all three tables and the binding offset are explicit.
pub unsafe fn fn_80682900(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x9A0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    let variant = platform::read_i32(actor + 0xAAC) as usize;
    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        platform::read_u32(crate::platform::rel(0x807E_D188) + variant * 4),
        platform::read_u32(crate::platform::rel(0x807E_D1D8) + variant * 4)
    );
    platform::write_u32(actor + 0x9D8, resource);

    let pane = platform::read_u32(crate::platform::rel(0x807E_D1E0) + variant * 4);
    let model = abi_call2!(0x8023_9E30, actor + 0x9D8, pane);
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x9E0,
        binding.as_mut_ptr() as u32,
        actor + 0x9A0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_90E0, actor + 0x9A0);
}

/// Loads the `obj_dokan` A/B model pair for the second `obj_dokan` actor.
///
/// # Original
/// `FUN_806829C0`, `0x806829c0`, 224 bytes,
/// `work/ghidra/rel-d_basesNP/export/806829c0_FUN_806829c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x9BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_obj_dokan_807ed1fc` from the BRRES string at `0x807ED1E8`
/// (`s_lg3d_obj_dokan_brres_807ed1e7 + 1` in the C), stores the container at
/// `+0x9DC`, binds pane A at `+0xA20` and pane B at `+0xA60`, finalising both.
///
/// # Safety
/// `actor` must be a live actor and the resource manager must be initialised.
///
/// # Confidence
/// high - the panes and both bindings are explicit; the `+1` string offset is
/// preserved as the resolved address.
pub unsafe fn fn_806829c0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x9BC,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_D1FCu32),
        crate::platform::rel(0x807E_D1E8u32)
    );
    platform::write_u32(actor + 0x9DC, resource);

    let pane_a = abi_call2!(0x8023_9E30, actor + 0x9DC, crate::platform::rel(0x807E_D208u32));
    let mut pane_a_binding = crate::platform::GuestLocal::new( [pane_a]);
    abi_call6!(
        0x8016_9D90,
        actor + 0xA20,
        pane_a_binding.as_mut_ptr() as u32,
        actor + 0x9BC,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0xA20);

    let pane_b = abi_call2!(0x8023_9E30, actor + 0x9DC, crate::platform::rel(0x807E_D214u32));
    let mut pane_b_binding = crate::platform::GuestLocal::new( [pane_b]);
    abi_call6!(
        0x8016_9D90,
        actor + 0xA60,
        pane_b_binding.as_mut_ptr() as u32,
        actor + 0x9BC,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0xA60);
    abi_call1!(0x8006_90E0, actor + 0x9BC);
}

/// Allocates `0xAD8` bytes and constructs an unnamed actor with two accessors
/// and three model holders.
///
/// # Original
/// `FUN_80682120`, `0x80682120`, 208 bytes,
/// `work/ghidra/rel-d_basesNP/export/80682120_FUN_80682120.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Writes the vtable `0x807ED220` at `+0x60`, builds two `0xE4`-stride
/// callback tables (3 entries each) at `+0x3D4` and `+0x680`, initialises
/// `0x800DB6F0` at `+0x92C`, starts the accessors at `+0x9A0` and `+0x9BC`,
/// zeroes `+0x9D8`/`+0x9DC`, and creates three model holders at `+0x9E0`,
/// `+0xA20` and `+0xA60`.
///
/// # Safety
/// The allocator, base constructor and table builders must be ready.
///
/// # Confidence
/// high - every table and holder is explicit; the class name is `// unknown:`.
pub unsafe fn fn_80682120() -> usize {
    let object = abi_call1!(0x8016_28C0, 0xAD8) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_D220));
        abi_call5!(
            0x802D_C9A0,
            object + 0x3D4,
            0x8007_F7A0,
            0x8007_F810,
            0xE4,
            3
        );
        abi_call5!(
            0x802D_C9A0,
            object + 0x680,
            0x8007_F7A0,
            0x8007_F810,
            0xE4,
            3
        );
        abi_call1!(0x800D_B6F0, object + 0x92C);
        abi_call1!(0x8006_9020, object + 0x9A0);
        abi_call1!(0x8006_9020, object + 0x9BC);
        platform::write_u32(object + 0x9D8, 0);
        platform::write_u32(object + 0x9DC, 0);
        abi_call1!(0x8016_9CD0, object + 0x9E0);
        abi_call1!(0x8016_9CD0, object + 0xA20);
        abi_call1!(0x8016_9CD0, object + 0xA60);
    }
    object
}

// ---------------------------------------------------------------------------
// Wave 70: the `Wm_jr_crumble` crumbling-scaffold family
// (0x80682D30..0x80685DB0)
//
// Two object sizes share one behaviour set. The big copy keeps three 0xE4-byte
// board records from `+0x3D4` (and a mirror group from `+0x680`), two
// 0x114-byte `Wm_jr_crumble01`/`Wm_jr_crumble02` effect blocks at `+0x678`,
// the model holder at `+0x544` and the NW4R animation block at `+0x584`.
// The base class (vtable `0x807ED3E8`) is built by [`fn_80683750`] and torn
// down by [`fn_806837d0`]; the derived in-place constructor
// [`fn_80684a30`] installs vtable `0x807EDB10` instead. The 0x18-byte
// interface records at the end of the window belong to the `0x4D4` block of
// the object built by [`fn_806856e0`].
// ---------------------------------------------------------------------------

/// Reports a landing hit for the player standing on one board slot.
///
/// # Original
/// - Ghidra: `FUN_80682d30` at `0x80682D30` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80682d30_FUN_80682d30.c`
///
/// # Arguments
/// * `slot` - board record index, `0`..`2` (`+0xE4` stride from `+0x478`).
/// * `board` - the crumbling-board actor.
/// * `player` - candidate player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the player is in state `1` or `2` and `slot` is `0` with bit `0x10` of
/// `board + 0x4AC` set, copies the player's character byte (virtual `+0x6C`)
/// into `board + 0xAD5`. Calls `0x80056370(player, board, 1)` when the slot's
/// two floats at `+0x478`/`+0x480` separate by more than `0.0`.
///
/// # Safety
/// `board` must be a live board actor and `player` a live player with a valid
/// vtable at `+0x60`.
///
/// # Confidence
/// medium - every guard, both offsets and the event call are literal; the
/// `0xA4` query through `0x80056CF0` is `// unknown:`.
pub unsafe fn fn_80682d30(slot: i32, board: usize, player: usize) {
    let kind = DActor::at(player).kind();
    if kind != 1 && kind != 2 {
        return;
    }

    if slot == 0 && (platform::read_u32(board + 0x4AC) & 0x10) != 0 {
        // unknown: 0x80056CF0 is a main.dol player query; `0xA4` is the tag
        // the export passes.
        if abi_call2!(0x8005_6CF0, player, 0xA4) != 0 {
            // observed: virtual `+0x6C` (vtable at `+0x60`) returns a pointer
            // to the character id.
            let character = platform::read_u8(actor_method0(player, 0x6C) as usize);
            platform::write_u8(board + 0xAD5, character);
        }
    }

    let record = board + slot as usize * 0xE4;
    let separation =
        platform::read_f32(record + 0x478) - platform::read_f32(record + 0x480);
    if separation > 0.0 {
        abi_call3!(0x8005_6370, player, board, 1);
    }
}

/// Reports the opposite landing edge for one board slot.
///
/// The mirror image of [`fn_80682d30`]: it fires event `2` when the two floats
/// of the slot record move back together.
///
/// # Original
/// - Ghidra: `FUN_80682e20` at `0x80682E20` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80682e20_FUN_80682e20.c`
///
/// # Arguments
/// * `slot` - board record index.
/// * `board` - the crumbling-board actor.
/// * `player` - candidate player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80056370(player, board, 2)` when the slot separation is negative.
///
/// # Safety
/// Same as [`fn_80682d30`].
///
/// # Confidence
/// high - the state guard, the slot arithmetic and the single call are literal.
pub unsafe fn fn_80682e20(slot: i32, board: usize, player: usize) {
    let kind = DActor::at(player).kind();
    if kind != 1 && kind != 2 {
        return;
    }

    let record = board + slot as usize * 0xE4;
    let separation =
        platform::read_f32(record + 0x478) - platform::read_f32(record + 0x480);
    if separation < 0.0 {
        abi_call3!(0x8005_6370, player, board, 2);
    }
}

/// Releases one crumbling-board actor and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806835a0` at `0x806835A0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806835a0_FUN_806835a0.c`
///
/// # Arguments
/// * `actor` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and, when `free > 0`, `0x802B9280(actor)`.
///
/// # Safety
/// `actor` must be a live board actor or zero.
///
/// # Confidence
/// high - the null guard, both calls and the return value are explicit.
pub unsafe fn fn_806835a0(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Unpacks the spawn parameter word into an actor and builds its nine panes.
///
/// # Original
/// - Ghidra: `FUN_806822B0` at `0x806822B0` (1108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806822b0_FUN_806822b0.c`
///
/// # Arguments
/// * `this` - freshly constructed actor; the packed spawn word sits at `+0x04`.
///
/// # Returns
/// `1` (the epilogue loads `li r3,1`).
///
/// # Side effects
/// Writes the character byte, the depth, the two angle words and the digit
/// count decoded from the spawn word, calls the `0x800DB740` twelve-argument
/// spawn constructor on the `0x92C` block, allocates the nine glow panes
/// through `0x8007FAD0`/`0x8007FD80`/`0x8007F900` and finally registers the
/// effect through `0x80066890`.
///
/// # Safety
/// `this` must be a live actor with the `+0x92C..+0xAB8` blocks writable, and
/// the main.dol singletons `0x80429D28`/`0x80429D40` initialised.
///
/// # Confidence
/// medium - every store and call is literal; the `0x4330`/`2^52` ladders are
/// written as `as f64` because they are ordinary unsigned conversions, and the
/// twelve-argument constructor has no `abi_callN!` macro (see
/// [`call_f64x5_u32x7`]).
pub unsafe fn fn_806822b0(this: usize) -> u32 {
    let spawn = platform::read_u32(this + 4);

    let one = platform::read_f32(crate::platform::rel(0x807C_973C)); // 1.0
    let tenth = platform::read_f32(crate::platform::rel(0x807C_9744)); // 10.0
    // observed: `0x800DB740`-family scale = 10.0 * (1.0 / 25.0).
    let ratio = tenth * (one / platform::read_f32(crate::platform::rel(0x807C_9740)));
    // observed: `-((u16)(spawn >> 12) & 0xF000)` sign-extends the nibble into
    // the 0x?000 angle range.
    let angle = (-(((((spawn >> 12) as u16) & 0xF000) as i32))) as i16;

    DBaseActor::at(this).scale().set_x(one);
    DBaseActor::at(this).scale().set_y(one);
    DBaseActor::at(this).scale().set_z(one);
    DActor::at(this).set_facing((spawn & 1) as u8);
    platform::write_u8(this + 0xAD4, ((spawn >> 8) & 0xF) as u8);
    platform::write_u32(this + 0xAAC, (spawn >> 20) & 0xF);
    platform::write_u16(this + 0xAB0, angle as u16);
    DBaseActor::at(this).angle().set_z((angle as u16) as i16);
    platform::write_u16(
        this + 0xAB2,
        (ratio
            * (platform::read_f32(crate::platform::rel(0x807C_9748))
                * (one + ((spawn >> 4) & 0xF) as f32)))
            as i32 as i16 as u16,
    );

    // observed 0x806822E4 loads 0x807C9740 (25.0) only as the 1/25 divisor; the
    // 0xB4 store at 0x80682370 uses the -10.0 word reloaded at 0x8068232C
    // (`lfs r0,0x34(r30)` = 0x807C974C). The 25.0 reading is rejected.
    let mut depth = platform::read_u32(crate::platform::rel(0x807C_974C)); // -10.0
    if DActor::at(this).layer() == 1 {
        depth = platform::read_u32(crate::platform::rel(0x807C_9750)); // -3490.0
    }
    DBaseActor::at(this).pos().set_z(f32::from_bits(depth));
    platform::write_f32(
        this + DBaseActor::OFFSET_POS + 8,
        DBaseActor::at(this).pos().z() - tenth * ((spawn >> 16) & 0xF) as f32,
    );

    // unknown: 0x80682900 and 0x806829C0 are REL-local initialisers.
    abi_call1!(crate::platform::rel(0x8068_2900), this);
    abi_call1!(crate::platform::rel(0x8068_29C0), this);

    let radius = platform::read_f32(crate::platform::rel(0x807C_9754)); // 400.0
    let origin = platform::read_f32(crate::platform::rel(0x807C_9758)); // 0.0
    let angle_full = ((platform::read_u16(this + 0xAB0) as i16 as i32) + 0x3EE3) as i16 as i32;
    call_f64x5_u32x7(
        0x800D_B740,
        radius as f64,
        origin as f64,
        -radius as f64,
        origin as f64,
        -radius as f64,
        (this + 0x92C) as u32,
        this as u32,
        angle_full as u32,
        platform::read_f32(crate::platform::rel(0x807C_9734)) as i32 as u32, // 64976.0
        platform::read_f32(crate::platform::rel(0x807C_9738)) as i32 as u32, // 0.0
        1,
        1,
    );

    platform::write_u8(this + 0x976, platform::read_u8(0x8042_9D28));
    platform::write_u32(this + 0x968, 0x1_0000);
    if platform::read_u32(this + 0xAAC) == 0 {
        platform::write_u8(this + 0x973, 0x0D);
    }
    // unknown: 0x800DAE80 binds the object created by 0x800DB740.
    abi_call1!(0x800D_AE80, this + 0x92C);

    platform::write_f32(this + 0xAA0, radius - platform::read_f32(crate::platform::rel(0x807C_975C))); // 400 - 48
    DBaseActor::at(this).center_offset().set_x(origin);
    DBaseActor::at(this).center_offset().set_y(-radius);
    DBaseActor::at(this).center_offset().set_z(origin);

    // observed: the nine-pane grid. The compiler built two six-float tables
    // from the pool at 0x807C9760..0x807C9784 and duplicated three entries;
    // the literals below are those duplicated pairs in memory order.
    let f13 = platform::read_f32(crate::platform::rel(0x807C_9760));
    let f9 = platform::read_f32(crate::platform::rel(0x807C_9764));
    let f8 = platform::read_f32(crate::platform::rel(0x807C_9768));
    let f7 = platform::read_f32(crate::platform::rel(0x807C_976C));
    let f6 = platform::read_f32(crate::platform::rel(0x807C_9770));
    let f5 = platform::read_f32(crate::platform::rel(0x807C_9774));
    let f4 = platform::read_f32(crate::platform::rel(0x807C_9778));
    let f3 = platform::read_f32(crate::platform::rel(0x807C_977C));
    let f2 = platform::read_f32(crate::platform::rel(0x807C_9780));
    let f1 = platform::read_f32(crate::platform::rel(0x807C_9784));
    let f0 = platform::read_f32(crate::platform::rel(0x807C_9748));
    let pairs_a = [(f9, f8), (f6, f5), (f3, f5)];
    let pairs_b = [(f7, f13), (f4, f13), (f2, f13)];
    let pairs_a2 = [(f9, f8), (f1, f5), (f3, f5)];
    let pairs_b2 = [(f7, f13), (f4, f13), (f0, f13)];

    // observed: the +0xD4 slot of the block at r1+0x40 is the {1.0, 1.0, 1.0}
    // scale triple handed as the last stack argument.
    let scale = crate::platform::GuestLocal::new( [one.to_bits(), one.to_bits(), one.to_bits()]);

    let mut pane = 0usize;
    while pane < 3 {
        let dest_a = this + 0x3D4 + pane * 0xE4;
        let dest_b = this + 0x680 + pane * 0xE4;
        let mut vec_a = crate::platform::GuestLocal::new( [pairs_a[pane].0, pairs_a[pane].1]);
        let mut vec_b = crate::platform::GuestLocal::new( [pairs_b[pane].0, pairs_b[pane].1]);
        let table = crate::platform::rel(0x807E_D134) + pane * 0xC;
        call_u32x10(
            0x8007_FAD0,
            dest_a as u32,
            this as u32,
            vec_a.as_mut_ptr() as u32,
            vec_b.as_mut_ptr() as u32,
            platform::read_u32(table),
            platform::read_u32(table + 4),
            platform::read_u32(table + 8),
            1,
            DActor::at(this).layer() as u32,
            scale.as_ptr() as u32,
        );
        let mut vec_a2 = crate::platform::GuestLocal::new( [pairs_a2[pane].0, pairs_a2[pane].1]);
        let mut vec_b2 = crate::platform::GuestLocal::new( [pairs_b2[pane].0, pairs_b2[pane].1]);
        call_u32x10(
            0x8007_FAD0,
            dest_b as u32,
            this as u32,
            vec_a2.as_mut_ptr() as u32,
            vec_b2.as_mut_ptr() as u32,
            platform::read_u32(table),
            platform::read_u32(table + 4),
            platform::read_u32(table + 8),
            1,
            DActor::at(this).layer() as u32,
            scale.as_ptr() as u32,
        );

        let angles = this + 0xAB4 + pane * 2;
        platform::write_u16(angles, platform::read_u16(this + 0xAB0));
        // unknown: 0x8007FD80 commits the two pane transforms.
        abi_call2!(0x8007_FD80, dest_a, angles);
        abi_call2!(0x8007_FD80, dest_b, angles);

        let base = this + pane * 0xE4;
        if pane == 0 {
            platform::write_u32(base + 0x4A0, 10);
            platform::write_u32(base + 0x74C, 10);
        } else {
            platform::write_u32(
                base + 0x4A4,
                platform::read_u32(base + 0x4A4) | 0x80_0000,
            );
            platform::write_u32(
                base + 0x750,
                platform::read_u32(base + 0x750) | 0x80_0000,
            );
        }
        platform::write_u32(base + 0x4A4, platform::read_u32(base + 0x4A4) | 0x38_0000);
        // unknown: 0x8007F900 applies the accumulated draw flags.
        abi_call1!(0x8007_F900, dest_a);
        platform::write_u32(base + 0x750, platform::read_u32(base + 0x750) | 0x438_0000);
        abi_call1!(0x8007_F900, dest_b);
        pane += 1;
    }

    platform::write_u8(this + 0xAD5, 0xFF);

    // observed: four-word effect descriptor at r1+0x30: position x, position y
    // minus the 400.0 radius, the radius itself and a zero field.
    let mut descriptor = crate::platform::GuestLocal::new( [0u32; 4]);
    descriptor[0] = DBaseActor::at(this).pos().x().to_bits();
    descriptor[1] = (DBaseActor::at(this).pos().y() - radius).to_bits();
    descriptor[2] = radius.to_bits();
    descriptor[3] = 0;
    let effect = abi_call2!(
        0x8006_6890,
        platform::read_u32(0x8042_9D40),
        descriptor.as_mut_ptr() as u32
    );
    platform::write_u32(this + 0xAA4, effect);

    let dispatch = ptr_at(ptr_at(this + 0x394) + 0x18);
    abi_call2!(dispatch, this + 0x394, crate::platform::rel(0x8082_A7A8u32));
    1
}

/// Positions two sibling 2D panes on concentric circles around the owner.
///
/// The owner's `s16` angle at `+0x104`, biased by `0x4000` and scaled by `1/256`,
/// drives the engine `cos`/`sin` pair; the results scale radii `336.0` and `328.0`
/// and produce the two positions `(x + R cos, y - 400 + R sin, z - 40)` in the
/// shared transform block `+0x7C`. After each build the three `s16` values
/// `+0x100`/`+0x102`/`+0x104` are pushed into that block, attached to the pane
/// and committed. Pane 1 is committed before pane 2 rebuilds the block, so the
/// order of the two builds is load-bearing.
///
/// # Original
/// - Ghidra: `FUN_80682aa0` at `0x80682AA0` (656 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80682aa0_FUN_80682aa0.c`
///
/// # Arguments
/// * `this` - owner; position `+0xAC..+0xB4`, angles `+0x100..0x104`, transform
///   `+0x7C`, panes `+0xA20` and `+0xA60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites `+0x7C` twice, pushes the three angles, and commits both panes.
///
/// # Safety
/// `this` must be live and both layout objects initialised.
///
/// # Confidence
/// medium - every constant, both transforms and the commit order are literal; the
/// `qr3` single-element load is decoded with the `GQR3 = 0x00050005` word pinned
/// in `docs/REL_ELF_MAPPING.md` (type 5 = unsigned 16-bit, scale 0), and the
/// `cos`/`sin` pair is called through the `f64` prototype already used elsewhere
/// in this tree while the export leaves it unprototyped.
pub unsafe fn fn_80682aa0(this: usize) {
    let x = DBaseActor::at(this).pos().x();
    let y = DBaseActor::at(this).pos().y();
    let z = DBaseActor::at(this).pos().z();
    let a1 = DBaseActor::at(this).angle().x();
    let a2 = DBaseActor::at(this).angle().y();
    let a3 = DBaseActor::at(this).angle().z();

    let one = crate::platform::GuestLocal::new( [1.0f32; 3]);
    let ybase = y - 400.0;
    let zbase = z - 40.0;
    let rad1 = 336.0f32;
    let rad2 = 336.0f32 - 8.0;
    // observed: `psq_l f1,0(r7),1,qr3` is a single-element u16 quantised load;
    // with GQR3 = 0x00050005 it is exactly the halfword cast to f32.
    let angle = (a3.wrapping_add(0x4000) as u16) as f32 * 0.00390625;

    let mut s2 = crate::platform::GuestLocal::new( a2 as u16);
    let mut s1 = crate::platform::GuestLocal::new( a1 as u16);
    let mut s3 = crate::platform::GuestLocal::new( a3 as u16);

    let c = call_f64_f64(0x8023_7C40, angle as f64) as f32;
    let px = x + rad1 * c;
    let s = call_f64_f64(0x8023_7BD0, angle as f64) as f32;
    let py = ybase + rad1 * s;
    // unknown: 0x801C0BD0 writes an identity-with-translation matrix into `out`.
    call_f32x3_u32(0x801C_0BD0, px, py, zbase, (this + DBaseActor::OFFSET_MATRIX) as u32);

    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, (s2.as_mut_ptr() as *mut u16) as usize);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, (s1.as_mut_ptr() as *mut u16) as usize);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, (s3.as_mut_ptr() as *mut u16) as usize);
    abi_call2!(0x8016_A170, this + 0xA20, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + 0xA20, one.as_ptr() as usize);
    abi_call2!(0x8016_A1A0, this + 0xA20, 0);
    vmethod0(this + 0xA20, 0x14);

    let c = call_f64_f64(0x8023_7C40, angle as f64) as f32;
    let px = x + rad2 * c;
    let s = call_f64_f64(0x8023_7BD0, angle as f64) as f32;
    let py = ybase + rad2 * s;
    call_f32x3_u32(0x801C_0BD0, px, py, zbase, (this + DBaseActor::OFFSET_MATRIX) as u32);

    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, (s2.as_mut_ptr() as *mut u16) as usize);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, (s1.as_mut_ptr() as *mut u16) as usize);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, (s3.as_mut_ptr() as *mut u16) as usize);
    abi_call2!(0x8016_A170, this + 0xA60, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + 0xA60, one.as_ptr() as usize);
    abi_call2!(0x8016_A1A0, this + 0xA60, 0);
    vmethod0(this + 0xA60, 0x14);
}

/// Rebuilds the four player-height offsets of the pendulum actor.
///
/// Walks the actor list at `+0x93C`; every live actor whose class byte `+0x38C`
/// is `1` or `2` contributes the player slot returned by vtable slot `+0x6C`,
/// and the slot is marked in the pending byte array at `+0xACC`. It then runs
/// the four channels: a channel is updated when it was active last frame
/// (`+0xAD0 + i == 1`) and is not marked pending this frame, in which case the
/// unsigned sample at `+0xAB2` is scaled by `1/256`, passed through the sine
/// helper `0x8023_7BD0`, scaled by `400.0`, optionally negated when the facing
/// byte `+0x348` is zero, and halved into `+0xABC + i*4`. Finally the pending
/// bytes are copied over the active bytes.
///
/// # Original
/// - Ghidra: `FUN_80682f40` at `0x80682F40` (400 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80682f40_FUN_80682f40.c`
///
/// # Arguments
/// * `this` - pendulum actor; list head `+0x93C`, sample `+0xAB2`, facing
///   `+0x348`, pending bytes `+0xACC..+0xACF`, active bytes `+0xAD0..+0xAD3`,
///   channel floats `+0xABC..+0xAC8`, active flag `+0xAA8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the nine cleared words, the four channel floats, the pending/active
/// byte arrays and the `+0xAA8` flag; calls vtable slot `+0x6C` per player
/// actor and `0x8023_7BD0` once per updated channel.
///
/// # Safety
/// `this` must be a live actor, the `+0x93C` list well formed and the player
/// actors/vtables valid.
///
/// # Confidence
/// high - the list walk, the two class bytes, the `0xFF` slot rejection, the
/// four-element loop and every constant (`0x807C_979C` = 1/256, `0x807C_9754` =
/// 400.0, `0x807C_97A0` = 0.5, `0x807C_9758` = 0.0) are read out of the image.
/// `0xAB2` is loaded with `lha`, stored back as a halfword and then read by a
/// `psq_l` under `GQR3` type 5, so the sample is the unsigned 16-bit pattern.
pub unsafe fn fn_80682f40(this: usize) {
    platform::write_u32(this + 0xAA8, 0);
    platform::write_u8(this + 0xACC, 0);
    platform::write_f32(this + 0xABC, 0.0);
    platform::write_u8(this + 0xACD, 0);
    platform::write_f32(this + 0xAC0, 0.0);
    platform::write_u8(this + 0xACE, 0);
    platform::write_f32(this + 0xAC4, 0.0);
    platform::write_u8(this + 0xACF, 0);
    platform::write_f32(this + 0xAC8, 0.0);

    let mut node = platform::read_u32(this + 0x93C) as usize;
    while node != 0 {
        let actor = platform::read_u32(node + 4) as usize;
        if actor != 0 {
            let kind = DActor::at(actor).kind();
            if kind == 1 || kind == 2 {
                // observed: the vtable lives at +0x60 and slot +0x6C returns a
                // pointer whose first byte is the player slot (0xFF = none).
                let slot = platform::read_u8(actor_method0(actor, 0x6C) as usize);
                if slot != 0xFF {
                    platform::write_u8(this + slot as usize + 0xACC, 1);
                }
            }
        }
        node = platform::read_u32(node + 0xC) as usize;
    }

    let scale = platform::read_f32(crate::platform::rel(0x807C_979C)); // 1/256
    let amplitude = platform::read_f32(crate::platform::rel(0x807C_9754)); // 400.0
    let half = platform::read_f32(crate::platform::rel(0x807C_97A0)); // 0.5
    for index in 0..4usize {
        if platform::read_u8(this + index + 0xAD0) == 1
            && platform::read_u8(this + index + 0xACC) == 0
        {
            let raw = platform::read_u16(this + 0xAB2) as f32;
            let mut value = f32_of_f32(0x8023_7BD0, raw * scale) * amplitude;
            if DActor::at(this).facing() == 0 {
                value = -value;
            }
            platform::write_f32(this + 0xABC + index * 4, value * half);
            platform::write_u32(this + 0xAA8, 1);
        }
    }

    platform::write_u8(this + 0xAD0, platform::read_u8(this + 0xACC));
    platform::write_u8(this + 0xAD1, platform::read_u8(this + 0xACD));
    platform::write_u8(this + 0xAD2, platform::read_u8(this + 0xACE));
    platform::write_u8(this + 0xAD3, platform::read_u8(this + 0xACF));
}

/// Places the actor at its facing offset from the player it follows.
///
/// When the selector byte `+0xAD5` is not `-1`, the routine takes the facing
/// halfword `+0xAB4`, turns `(angle + 0x4000) * 1/256` into a phase, and offsets
/// `+0xAC` and `+0xB0 - 400.0` by `+0xAA0` times the two table probes
/// `0x80237C40` and `0x80237BD0`; `+0xB4` is copied through. The resulting
/// vector is published to the owner returned by `0x8005F900` through
/// `0x80050D40`.
///
/// # Original
/// - Ghidra: `FUN_806830d0` at `0x806830D0` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806830d0_FUN_806830d0.c`
///
/// # Arguments
/// * `this` - live actor; selector `+0xAD5`, angle `+0xAB4`, radius `+0xAA0`,
///   position `+0xAC..+0xB4`, callback block `+0x680`, mode `+0xAD4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80237C40`, `0x80237BD0`, `0x8005F900` and, when the owner exists,
/// `0x80050D40`.
///
/// # Safety
/// `this` must be live and `+0xAD5` must be a valid player index when set.
///
/// # Confidence
/// medium - the `extsb`/`-1` guard, the `psq_l` GQR3 unsigned-halfword phase
/// (`0x00050005`, so just `value as u16 as f32`), the `1/256` constant at
/// `0x807C979C`, the `400.0` at `0x807C9754` and the three stack slots are
/// literal; only the physical roles of `0x80237C40`/`0x80237BD0` (the same
/// table-lookup pair used elsewhere as cosine/sine) are named by use.
pub unsafe fn fn_806830d0(this: usize) {
    let selector = platform::read_u8(this + 0xAD5) as i8;
    if selector == -1 {
        return;
    }

    let x = DBaseActor::at(this).pos().x();
    let y = DBaseActor::at(this).pos().y();
    let z = DBaseActor::at(this).pos().z();

    // observed: `angle + 0x4000` is materialised as `addis -1` / `addi 0x4000`
    // and then truncated by `sth`, so the halfword is `angle + 0x4000`.
    let phase = platform::read_u16(this + 0xAB4)
        .wrapping_add(0x4000) as u16 as f32;
    let radians = phase * platform::read_f32(crate::platform::rel(0x807C_979C)); // 1/256
    let radius = platform::read_f32(this + 0xAA0);

    let placed_x = x + radius * f32_of_f32(0x8023_7C40, radians);
    let placed_y =
        (y - platform::read_f32(crate::platform::rel(0x807C_9754))) + radius * f32_of_f32(0x8023_7BD0, radians);

    let owner = abi_call1!(0x8005_F900, selector) as usize;
    if owner != 0 {
        let position = crate::platform::GuestLocal::new( [placed_x, placed_y, z]);
        abi_call4!(
            0x8005_0D40,
            owner,
            this + 0x680,
            position.as_ptr() as u32,
            platform::read_u8(this + 0xAD4)
        );
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806836c0` at `0x806836C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806836c0_FUN_806836c0.c`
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
/// - Ghidra: `FUN_806836c0` at `0x806836C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806836c0_FUN_806836c0.c`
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
pub unsafe fn fn_806836c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806836f0` at `0x806836F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806836f0_FUN_806836f0.c`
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
/// - Ghidra: `FUN_806836f0` at `0x806836F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806836f0_FUN_806836f0.c`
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
pub unsafe fn fn_806836f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
