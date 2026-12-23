//! `daFloorGyration_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};


/// Loads the `circle_ground` model selected by the actor's variant index.
///
/// # Original
/// `FUN_80681B90`, `0x80681b90`, 192 bytes,
/// `work/ghidra/rel-d_basesNP/export/80681b90_FUN_80681b90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x458` and the
///   variant index is read from `+0x4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Picks the BRRES and pane strings from the pointer tables at `0x807ECE80`
/// and `0x807ECE80 + 0x78` (the `g3d/circle_ground.brres` table at
/// `0x807ECEF8`), stores the container at `+0x474`, and binds the pane from
/// `0x807ECFA8` at `+0x478`.
///
/// # Safety
/// `actor` must be a live actor; `+0x4C4` must index the tables in range.
///
/// # Confidence
/// high - the three indexed tables and the store offsets are explicit.
pub unsafe fn fn_80681b90(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x458,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    let variant = platform::read_i32(actor + 0x4C4) as usize;
    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        platform::read_u32(crate::platform::rel(0x807E_CE80) + variant * 4),
        platform::read_u32(crate::platform::rel(0x807E_CEF8) + variant * 4)
    );
    platform::write_u32(actor + 0x474, resource);

    let pane = platform::read_u32(crate::platform::rel(0x807E_CFA8) + variant * 4);
    let model = abi_call2!(0x8023_9E30, actor + 0x474, pane);
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x478,
        binding.as_mut_ptr() as u32,
        actor + 0x458,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_90E0, actor + 0x458);
}

/// Heap-allocating constructor for the `0x4F8`-byte `circle_ground` board.
///
/// The `+0x60` vtable is `0x807ECFC8`, which sits directly after the
/// `circle_ground` model writer [`fn_80681b90`] in the export, and the two
/// sub-objects it starts (`+0x3E4` and `+0x458`, plus the `+0x478` animator) are
/// the ones that writer fills.
///
/// # Original
/// - Ghidra: `FUN_80681600` at `0x80681600` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80681600_FUN_80681600.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x4F8` bytes, runs the shared base constructor `0x80066FC0`,
/// installs vtable `0x807ECFC8`, starts the `+0x3E4` and `+0x458` sub-objects,
/// clears `+0x474` and starts the `+0x478` animator.
///
/// # Safety
/// Heap and the two constructors must be usable. The C prints the base call
/// without arguments because it has no prototype; `r3` still holds the object.
///
/// # Confidence
/// high - the allocation size, vtable, every sub-object offset and the clearing
/// store are literal; only the class name is inferred from the neighbour.
pub unsafe fn fn_80681600() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x4F8) as usize;
    if object == 0 {
        return 0;
    }

    // observed: the lost `this` argument of the shared base constructor.
    abi_call1!(0x8006_6FC0, object);
    platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_CFC8));

    abi_call1!(0x800D_B6F0, object + 0x3E4);
    abi_call1!(0x8006_9020, object + 0x458);
    platform::write_u32(object + 0x474, 0);
    abi_call1!(0x8016_9CD0, object + 0x478);

    object
}

/// Releases an object through two helpers and returns it (duplicate twin).
///
/// Byte-identical to [`fn_80681480`] apart from the relocated branch words: it
/// calls `0x8015F800(this, 0)` when `this` is non-null and `0x802B9280(this, 0)`
/// when `count` is positive, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80681fa0` at `0x80681FA0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80681fa0_FUN_80681fa0.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `count` - release size; the second helper runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Up to two deallocation calls.
///
/// # Safety
/// `this` must be null or a live object owned by this allocator.
///
/// # Confidence
/// high - the words match [`fn_80681480`] instruction for instruction; only the
/// two branch displacements differ.
pub unsafe fn fn_80681fa0(this: usize, count: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if count > 0 {
            abi_call2!(0x802B_9280, this, 0);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// Wave 139: class-C `qr3` bodies (0x80681C50..0x8072E520)
//
// Every `psq_l ...,qr3,w1` load in this block reads a 16-bit source through
// GQR3 = 0x00050005 (type 5 = unsigned 16-bit, scale 0), so the bodies convert
// with `read_u16(..) as f32` and multiply by the image's `1/256` cell. The
// `0x00050005` word is installed by `main.dol` at `0x8025EEEC`; no `mtspr GQRn`
// exists anywhere in `d_basesNP` (see `docs/SPEC_WAVE138_BASES.md`). The
// 256-step period of the sine/cosine helpers at `0x80237BD0`/`0x80237C40` makes
// the unsigned wrap numerically equal to the signed angle.
// ---------------------------------------------------------------------------

/// Recomputes the four gated pivot offsets from the angle at `+0x4D0`.
///
/// Walks the `+0x3F4` node list first and marks every slot named by a live
/// child's vtable slot `+0x6C` result. Then, for each slot listed in the
/// previous `+0x4F0` array but not in the new `+0x4EC` array, it writes a
/// half-amplitude sine offset and raises the `+0x4CC` dirty flag.
///
/// # Original
/// - Ghidra: `FUN_80681c50` at `0x80681C50` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80681c50_FUN_80681c50.c`
///
/// # Arguments
/// * `this` - object with the `+0x3F4` node list, `+0x4CC` dirty flag, `+0x4D0`
///   angle, `+0x4D4` rate, and the `+0x4DC`/`+0x4EC`/`+0x4F0` slot arrays.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x4CC`, `+0x4DC..+0x4E8`, `+0x4EC..+0x4EF` and `+0x4F0..+0x4F3`.
/// Calls the `+0x6C` virtual of each qualifying child and the sine helper
/// `0x80237BD0`.
///
/// # Safety
/// `this+0x3F4` must head a list of `next`/`object` node pairs, and every child
/// must expose a live vtable whose slot `+0x6C` returns a readable byte pointer.
///
/// # Confidence
/// medium - the `qr3` load is u16 (GQR3 = 0x00050005); the `+0x6C` virtual's
/// return byte is only inferred to be a slot index from this function's use.
pub unsafe fn fn_80681c50(this: usize) {
    // observed: the save helper 0x802DCD74 at the head preserves r3, so `this`
    // is the entry argument.
    let zero = platform::read_f32(crate::platform::rel(0x807C_96FC));
    platform::write_u32(this + 0x4CC, 0);
    for slot in 0..4usize {
        platform::write_f32(this + 0x4DC + slot * 4, zero);
        platform::write_u8(this + 0x4EC + slot, 0);
    }

    // observed: the node walk reads `next` at +0x00 and the child at +0x04.
    let mut node = platform::read_u32(this + 0x3F4) as usize;
    while node != 0 {
        let child = platform::read_u32(node + 4) as usize;
        if child != 0 {
            let kind = platform::read_u8(child + 0x38C);
            if kind == 1 || kind == 2 {
                // inferred: the virtual returns a pointer to a one-byte slot
                // index; -1 means "no slot".
                let slot_ptr =
                    abi_call1!(ptr_at(ptr_at(child + 0x60) + 0x6C), child as u32) as usize;
                let index = platform::read_u8(slot_ptr) as i8;
                if index != -1 {
                    platform::write_u8(this + 0x4EC + index as usize, 1);
                }
            }
        }
        node = platform::read_u32(node + 0xC) as usize;
    }

    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_970C));
    let half = platform::read_f32(crate::platform::rel(0x807C_9710));
    for slot in 0..4usize {
        if platform::read_u8(this + 0x4F0 + slot) == 1
            && platform::read_u8(this + 0x4EC + slot) == 0
        {
            // observed: `lha 0x4D0` -> `sth` -> `psq_l ...,qr3`.
            let angle = platform::read_u16(this + 0x4D0);
            let sine = f32_of_f32(0x8023_7BD0, angle as f32 * inverse256);
            let mut value = platform::read_f32(this + 0x4D4) * sine;
            if DActor::at(this).facing() == 0 {
                value = -value;
            }
            platform::write_f32(this + 0x4DC + slot * 4, half * value);
            platform::write_u32(this + 0x4CC, 1);
        }
    }

    // observed: four byte copies, no clear of the source array.
    for slot in 0..4usize {
        platform::write_u8(
            this + 0x4F0 + slot,
            platform::read_u8(this + 0x4EC + slot),
        );
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806820c0` at `0x806820C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806820c0_FUN_806820c0.c`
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
/// - Ghidra: `FUN_806820c0` at `0x806820C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806820c0_FUN_806820c0.c`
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
pub unsafe fn fn_806820c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806820f0` at `0x806820F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806820f0_FUN_806820f0.c`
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
/// - Ghidra: `FUN_806820f0` at `0x806820F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806820f0_FUN_806820f0.c`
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
pub unsafe fn fn_806820f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
