//! `daEnTogezo_c`: 10 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Seeds the actor's rotation block from the packed constant record at
/// `0x802EE810`, installs the attitude and animation helpers and forces the
/// three animation scales negative.
///
/// # Original
/// - Ghidra: `FUN_80b14db0` at `0x80B14DB0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14db0_FUN_80b14db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor whose `+0x5F0` rotation record is overwritten.
///
/// # Side effects
/// Copies the constant record at `0x802EE810` field by field into
/// `+0x5F0..+0x610` (the gaps at `+0x602` and `+0x60E` are padding), runs the
/// attitude helper pair at `+0x148`, stores `0x80B321A8`/`0x80B321AC` at
/// `+0x168`, ORs `0x80000000` into the three scale words at `+0x614`,
/// `+0x620` and `+0x630`, builds the animator at `+0x1EC` and sets `+0xB4`.
///
/// # Safety
/// `this` must be a live actor; the constant record must be mapped.
///
/// # Confidence
/// high - every offset, global and call is literal; only the meaning of the
/// constant record is unknown.
pub unsafe fn da_en_togezo_finalize_state_hold_jugem(this: usize) {
    // observed: a packed constant record - word, word, word, word, byte, byte,
    // word, word, half-word, word - with two bytes of padding.
    platform::write_u32(this + 0x5F0, platform::read_u32(EN66_DAT_802EE810));
    platform::write_u32(this + 0x5F4, platform::read_u32(EN66_DAT_802EE814));
    platform::write_u32(this + 0x5F8, platform::read_u32(EN66_DAT_802EE818));
    platform::write_u32(this + 0x5FC, platform::read_u32(EN66_DAT_802EE81C));
    platform::write_u8(this + 0x600, platform::read_u8(EN66_DAT_802EE820));
    platform::write_u8(this + 0x601, platform::read_u8(EN66_DAT_802EE821));
    platform::write_u32(this + 0x604, platform::read_u32(EN66_DAT_802EE824));
    platform::write_u32(this + 0x608, platform::read_u32(EN66_DAT_802EE828));
    platform::write_u16(this + 0x60C, platform::read_u16(EN66_DAT_802EE82C));
    platform::write_u32(this + 0x610, platform::read_u32(EN66_DAT_802EE830));

    call3(
        EN66_FN_8008C3E0,
        (this + 0x148) as u32,
        this as u32,
        (this + 0x5F0) as u32,
    );
    call1(EN66_FN_8008C330, (this + 0x148) as u32);

    crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(f32::from_bits(platform::read_u32(crate::platform::rel(EN66_DAT_80B321A8))));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(f32::from_bits(platform::read_u32(crate::platform::rel(EN66_DAT_80B321AC))));

    let first = platform::read_u32(this + 0x614) | 0x8000_0000;
    let second = platform::read_u32(this + 0x620) | 0x8000_0000;
    let third = platform::read_u32(this + 0x630) | 0x8000_0000;
    platform::write_u32(this + 0x614, first);
    platform::write_u32(this + 0x620, second);
    platform::write_u32(this + 0x630, third);

    call5(
        EN66_FN_8006D090,
        (this + 0x1EC) as u32,
        this as u32,
        (this + 0x620) as u32,
        (this + 0x614) as u32,
        (this + 0x630) as u32,
    );
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(EN66_DAT_80B321B0))));
}


/// Registers the single `daEnTogezo_c` state `Hold_Jugem` (held by a
/// Jugem/cloud), with vtable `0x80B69828` and callback `0x80B151B0`.
///
/// # Original
/// - Ghidra: `FUN_80b150a0` at `0x80B150A0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b150a0_FUN_80b150a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates one `fState` record and link node.
///
/// # Safety
/// Writable BSS/data and readable parameter block/name string.
///
/// # Confidence
/// high - one `daEnTogezo_c::StateID_Hold_Jugem` string.
pub unsafe fn register_togezo_states() {
    register_state(
        crate::platform::rel(0x80B7_8E68),
        crate::platform::rel(0x80B7_8E78),
        crate::platform::rel(0x80B6_9804), // StateID_Hold_Jugem
        crate::platform::rel(0x80B6_9828),
        crate::platform::rel(0x80B6_97E0),
        crate::platform::rel(0x80B1_51B0),
        None,
    );
}

/// Allocates and constructs one `daEnTogeTekkyu_c` actor (size `0x9E0`).
///
/// This class uses base constructor `0x80037EF0` and a temporary vtable
/// `0x803063F8`. Observed layout: model at `+0x7DC`, owner at `+0x7FC`, a
/// `0x80B330E0` holder at `+0x83C`, an `0x8016A2F0` sub-object at `+0x878`,
/// a `0x80329958` helper at `+0x89C` whose virtual slot `+0x98` is invoked
/// immediately, then final vtable `0x80B694BC`.
///
/// # Original
/// - Ghidra: `FUN_80b146e0` at `0x80B146E0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b146e0_FUN_80b146e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory, runs the base constructors, and makes one virtual
/// call on the helper object.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`]; the virtual slot must be
/// callable.
///
/// # Confidence
/// high - allocation size, vtable stores and the virtual call are explicit.
pub unsafe fn alloc_toge_tekkyu_actor() -> usize {
    let base = call1(FN_801628C0, 0x9E0) as usize;
    if base != 0 {
        call1(FN_80037EF0, base as u32);
        platform::write_u32(base + 0x60, 0x8030_63F8);
        call1(FN_80069020, (base + 0x7DC) as u32);
        platform::write_u32(base + 0x7F8, 0);
        call1(FN_80169CD0, (base + 0x7FC) as u32);
        call1(FN_80168D10, (base + 0x83C) as u32);
        platform::write_u32(base + 0x83C, crate::platform::rel(0x80B3_30E0));
        platform::write_u32(base + 0x874, 0);
        call1(FN_8016A2F0, (base + 0x878) as u32);
        platform::write_u16(base + 0x88C, 0);
        call1(FN_802D7AA0, (base + 0x89C) as u32);
        platform::write_u32(base + 0x9B0, 0);
        platform::write_u32(base + 0x9B4, 0);
        platform::write_u8(base + 0x9B8, 0);
        platform::write_u8(base + 0x9B9, 0);
        platform::write_u32(base + 0x9BC, 0);
        platform::write_u32(base + 0x9C0, 0);

        // 0x8032989C is the helper vtable (the export prints it as the signed
        // literal -0x7FCD6764). Slot +0x98 is then invoked with the helper as
        // its receiver.
        platform::write_u32(base + 0x89C, 0x8032_989C);
        let helper_vtable = platform::read_u32(base + 0x89C) as usize;
        let slot = platform::read_u32(helper_vtable + 0x98) as usize;
        call1(slot, (base + 0x89C) as u32);

        platform::write_u32(base + 0x60, crate::platform::rel(0x80B6_94BC));
        platform::write_u32(base + 0x9D4, 0);
    }
    base
}

/// `daEnTogezo_c` state callback.
///
/// Installed by [`register_togezo_states`] at `0x80B150A0`.
///
/// # Original
/// - Ghidra: `FUN_80b151b0` at `0x80B151B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b151b0_FUN_80b151b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the callback shape is identical to the other translated tables.
pub unsafe fn fn_80b151b0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Copies the referenced actor's position and facing half-word into this
/// actor's motion fields.
///
/// # Original
/// - Ghidra: `FUN_80b14c70` at `0x80B14C70` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14c70_FUN_80b14c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with an enable byte at `+0x9D8` and a reference handle at
///   `+0x9D4`.
///
/// # Side effects
/// When the enable byte is set and `0x80162D00(handle)` returns an object,
/// copies that object's `+0x7F8..+0x800` triple to `+0xAC..+0xB4` and its
/// `+0x102` half-word to `+0x102`.
///
/// # Safety
/// `this` must be a live actor; the resolved object must be readable.
///
/// # Confidence
/// medium - every offset and the guard are literal; the meaning of `+0x9D4`
/// and `+0x9D8` is inferred.
pub unsafe fn fn_80b14c70(this: usize) {
    if platform::read_u8(this + 0x9D8) != 0 {
        let source = call1(EN66_FN_80162D00, platform::read_u32(this + 0x9D4));
        if source != 0 {
            let source = source as usize;
            platform::write_u32(this + 0xAC, platform::read_u32(source + 0x7F8));
            platform::write_u32(this + 0xB0, platform::read_u32(source + 0x7FC));
            platform::write_u32(this + 0xB4, platform::read_u32(source + 0x800));
            platform::write_u16(this + 0x102, platform::read_u16(source + 0x102));
        }
    }
}

/// Returns whether the `+0x394` owner's name object compares equal to the
/// descriptor `0x80B78E78`.
///
/// The export implements the equality as `countLeadingZeros((-x | x) >> 31)
/// >> 5`, which is the compiler's `x == 0`.
///
/// # Original
/// - Ghidra: `FUN_80b14f70` at `0x80B14F70` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14f70_FUN_80b14f70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object carrying the owner pointer at `+0x394`.
///
/// # Returns
/// `1` when the comparison result is zero, `0` otherwise.
///
/// # Side effects
/// Two indirect calls, one through `+0x28` of the owner's vtable and one
/// through `+0x14` of the name object's vtable.
///
/// # Safety
/// The owner and its name object must be live with readable vtables.
///
/// # Confidence
/// medium - the instruction sequence and the `clz` idiom are literal; the
/// vtable slot roles are inferred.
pub unsafe fn fn_80b14f70(this: usize) -> u32 {
    // `lwzu r12,0x394(r3)`: the state holder is embedded at `+0x394` and is
    // the call's `this`.
    let owner = this + 0x394;
    let owner_vtable = platform::read_u32(owner) as usize;
    let get_name = platform::read_u32(owner_vtable + 0x28) as usize;
    let name_object = call1(get_name, owner as u32) as usize;
    let name_vtable = platform::read_u32(name_object) as usize;
    let compare = call2(
        platform::read_u32(name_vtable + 0x14) as usize,
        name_object as u32,
        crate::platform::rel(EN66_DAT_80B78E78) as u32,
    );
    (compare == 0) as u32
}

/// Deleting-destructor forwarder of the door actor; one of the block's
/// 48-byte thunks.
///
/// # Original
/// - Ghidra: `FUN_80b152d0` at `0x80B152D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b152d0_FUN_80b152d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand is modelled by `interface_call`.
///
/// # Confidence
/// low - the visible call is exact, but the callee's role is not established.
pub unsafe fn fn_80b152d0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of [`fn_80b152d0`].
///
/// # Original
/// - Ghidra: `FUN_80b15300` at `0x80B15300` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b15300_FUN_80b15300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand is modelled by `interface_call`.
///
/// # Confidence
/// low - byte-identical to the sibling, same unresolved callee role.
pub unsafe fn fn_80b15300(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 127b.3 `0x80B147D0` `daEnTogeTekkyu_c` variant initialiser -------------

/// Initialises one of the four `daEnTogeTekkyu_c` variants.
///
/// Variant `u32[this+4] & 3` selects one of four straight-line arms. Variants
/// 0, 2 and 3 install the shared collision descriptor at `+0x5F0` and copy the
/// `0x802EE7A0` animation block; variant 1 skips the collision work and copies
/// the `0x802EE7E0` block instead. Variants 0, 2 and 3 also resolve the facing
/// side through `0x80096240`, write the clip through vtable `+0xD4`, and seed
/// the mode word `+0x77C`. The tail binds the `+0x614` block to the `+0x1EC`
/// segment record and copies the x coordinate into `+0x238`.
///
/// # Original
/// - Ghidra: `FUN_80b147d0` at `0x80B147D0` (1184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b147d0_FUN_80b147d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnTogeTekkyu_c` actor; `+0x04` the variant word,
///   `+0x60` the vtable, `+0xAC` the x coordinate.
///
/// # Side effects
/// Writes `+0x5F0..+0x610`, `+0x614..+0x63C`, `+0x348`, `+0xE8`/`+0xEC`,
/// `+0x100`, `+0x238`, `+0x77C` and `+0x7C4`; installs and registers the
/// collision slot at `+0x148`; binds the segment record at `+0x1EC`; plays one
/// clip through vtable `+0xD4`.
///
/// # Safety
/// `this` must be a valid actor with a live vtable and collision slots.
///
/// # Confidence
/// high - four straight-line arms, both main.dol blocks and all four clip
/// addresses are literal in the stream. The tail store is a float copy of
/// `+0xAC` into `+0x238`, not a pointer store.
pub unsafe fn fn_80b147d0(this: usize) {
    let variant = platform::read_u32(this + 4) & 3;

    if variant == 0 {
        w145_copy_collision_descriptor(this);
        call3(
            W145_FN_8008C3E0,
            (this + 0x148) as u32,
            this as u32,
            (this + 0x5F0) as u32,
        );
        call1(W145_FN_8008C330, (this + 0x148) as u32);
        w145_copy_anim_block(this, W145_DAT_802EE7A0);
        let side = call2(W145_FN_80096240, this as u32, (this + 0xAC) as u32) as u8;
        platform::write_u8(this + 0x348, side);
        platform::write_u8(this + 0x7C4, 0);
        platform::write_u32(this + 0x77C, 1);
        write_f32(
            this + 0xE8,
            read_f32(W145_TABLE_8042B6B0 + ((side as usize) << 2 & 0x3FC)),
        );
        let _ = w144_actor_vcall1(this as u32, 0xD4, W145_CLIP_80353CA8);
    } else if variant == 1 {
        w145_copy_anim_block(this, W145_DAT_802EE7E0);
        platform::write_u8(this + 0x7C4, 0);
        platform::write_u32(this + 0x77C, 2);
        let _ = w144_actor_vcall1(this as u32, 0xD4, crate::platform::rel(W145_CLIP_80B78E78));
    } else if variant == 2 {
        w145_copy_collision_descriptor(this);
        call3(
            W145_FN_8008C3E0,
            (this + 0x148) as u32,
            this as u32,
            (this + 0x5F0) as u32,
        );
        call1(W145_FN_8008C330, (this + 0x148) as u32);
        w145_copy_anim_block(this, W145_DAT_802EE7A0);
        let side = call2(W145_FN_80096240, this as u32, (this + 0xAC) as u32) as u8;
        platform::write_u8(this + 0x348, side);
        write_f32(this + 0xEC, read_f32(crate::platform::rel(W145_F32_80B321A8)));
        platform::write_u8(this + 0x7C4, 0);
        platform::write_u32(this + 0x77C, 0);
        let _ = w144_actor_vcall1(this as u32, 0xD4, W145_CLIP_803539E4);
    } else {
        w145_copy_collision_descriptor(this);
        call3(
            W145_FN_8008C3E0,
            (this + 0x148) as u32,
            this as u32,
            (this + 0x5F0) as u32,
        );
        call1(W145_FN_8008C330, (this + 0x148) as u32);
        w145_copy_anim_block(this, W145_DAT_802EE7A0);
        let side = call2(W145_FN_80096240, this as u32, (this + 0xAC) as u32) as u8;
        platform::write_u8(this + 0x348, side);
        platform::write_u16(this + 0x100, 0x8000);
        write_f32(this + 0xEC, read_f32(crate::platform::rel(W145_F32_80B321A8)));
        platform::write_u8(this + 0x7C4, 1);
        platform::write_u32(this + 0x77C, 0);
        let _ = w144_actor_vcall1(this as u32, 0xD4, W145_CLIP_803539E4);
    }

    call5(
        W145_FN_8006D090,
        (this + 0x1EC) as u32,
        this as u32,
        (this + 0x620) as u32,
        (this + 0x614) as u32,
        (this + 0x630) as u32,
    );
    write_f32(this + 0x238, read_f32(this + 0xAC));
}

// --- 137c.5 `0x80B14D80` thrown-object request, factory id `0x39` -----------

/// Requests one thrown object at `out` from the actor's mode word.
///
/// `mode` is masked with `0x1113` (bits 0, 1, 4, 8 and 12) and bit 15 is set,
/// so the shipped callers' `0x1`/`0x11`/`0x21`/`0x31` values become the
/// resource words `0x8001`/`0x8011`/`0x8021`/`0x8011`. The `andi.` sets CR0 but
/// nothing reads it, so it is a plain mask.
///
/// # Original
/// - Ghidra: `FUN_80b14d80` at `0x80B14D80` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b14d80_FUN_80b14d80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `out`: the actor position the factory copies (`this + 0xAC` at the only
///   call site).
/// - `mode`: `(kind & 3) << 4 | 1` from the caller, masked here to `0x1113`.
///
/// # Returns
/// The spawned object that the caller stores at `+0x7F4`.
///
/// # Side effects
/// Tail-branches to `0x80064610(0x39, resource, out, 0, 0)`.
///
/// # Safety
/// `out` must point at the actor position and the factory must be callable.
///
/// # Confidence
/// high - seven literal instructions and a caller that is already translated.
pub unsafe fn fn_80b14d80(out: usize, mode: u32) -> usize {
    // observed: `andi. r0,r4,0x1113` / `ori r4,r0,0x8000`.
    let resource = (mode & 0x1113) | 0x8000;
    call5(FN_80064610, 0x39, resource, out as u32, 0, 0) as usize
}
