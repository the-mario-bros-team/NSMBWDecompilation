//! `daEnBlockSwich_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a23300Owner, ActUnk80a23300OwnerVtable};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor};
use crate::game::layouts::{DaEnBlockSwich, FBase};
use crate::game::layouts::{DaEnBlockSwichEffect};


/// Allocates and initialises block A's `0x700`-byte actor.
///
/// The export allocates `0x700` bytes (`0x801628C0`), runs the base actor
/// constructor `0x80094E80`, writes the base vtable `0x80301EA8`, initialises
/// the animation holder `+0x534` (`0x8007F7A0`), writes the class vtable
/// `0x80B39D9C`, initialises the model holder `+0x698` (`0x800145B0`) and
/// clears the child object `+0x6BC` and the effect height `+0x6C0`.
///
/// The class name `daEnBlockSwich_c` is inferred from the data layout: the
/// vtable sits `0x332` bytes in front of `daEnBlockSwich_c::StateID_Wait` /
/// `_EndWait`, the same distance that separates the already-translated
/// `daEnBlockStaffRoll_c` vtable from its own state names.
///
/// # Original
/// - Ghidra: `FUN_80a23300` at `0x80A23300` (116 bytes)
/// - Symbol: `daEnBlockSwich_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a23300_FUN_80a23300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the allocator takes the size.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x700` bytes and initialises two holders and two words.
///
/// # Safety
/// The allocator and both holder constructors must be callable.
///
/// # Confidence
/// high - the size, both vtable words and every call are literal; only the
/// class name is inferred.
pub unsafe fn class_init_80a23300() -> usize {
    let actor = call1(FN_801628C0, 0x700) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, W76_VT_CLASS_BASE);
        call1(FN_8007F7A0, (actor + 0x534) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(W76_VT_SWICH));
        call1(FN_800145B0, (actor + 0x698) as u32);
        DaEnBlockSwich::at(actor).set_child(0);
        DaEnBlockSwich::at(actor).set_unk_6c0(0);
    }
    actor
}

/// Block A per-frame step (vtable slot `+0x20`): seat the model and retire.
///
/// The owner sub-object `+0x394` is stepped through its vtable slot `+0x10`,
/// the animation holder `+0x534` is advanced (`0x8007FDA0`), the base actor
/// update `0x800217B0` runs, and the model holder `+0x698` receives the
/// position lowered by `(8.0, 16.0)` through `0x800146B0` plus the `+0xDC`
/// scale through `0x800146D0`.
///
/// The tail compares the owner's state object (slot `+0x28` of `+0x394`, then
/// slot `+0x14` of that object) against the records `0x80B6F9A8` and
/// `0x80B6F9E8`. The export nests the two tests and only returns `1` early
/// when *both* comparisons report zero; otherwise `0x80064F50(actor, 0)`
/// retires the actor. The branch nest is preserved verbatim - the export
/// cannot tell whether the original source was a `&&` or a mis-printed `||`,
/// so no operator is invented.
///
/// # Original
/// - Ghidra: `FUN_80a23740` at `0x80A23740` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a23740_FUN_80a23740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: block A instance.
///
/// # Returns
/// Always `1` (the per-frame contract of this vtable slot).
///
/// # Side effects
/// Advances the animation holder, rebuilds the model matrix, and may retire
/// the actor through `0x80064F50`.
///
/// # Safety
/// `actor`, its owner `+0x394` and both holders must be live.
///
/// # Confidence
/// medium - every call, constant and offset is literal; the two-record
/// comparison is printed as a nested `== 0` test whose source form (and hence
/// the exact retire condition) cannot be recovered.
pub unsafe fn update_swich_block_80a23740(actor: usize) -> u32 {
    let owner = actor + DActorMultiState::OFFSET_STATE_MGR;
    let owner_vtable = ActUnk80a23300Owner::at(owner as usize).unk_0() as usize;
    call1(ActUnk80a23300OwnerVtable::at(owner_vtable).unk_10() as usize, owner as u32);

    call1(FN_8007FDA0, (actor + 0x534) as u32);
    call1(W76_FN_800217B0, actor as u32);
    call4_f64x3(
        W76_FN_800146B0,
        (DBaseActor::at(actor).pos().x() - read_f32(crate::platform::rel(W76_DAT_80B2B7E8))) as f64,
        -(read_f32(crate::platform::rel(W76_DAT_80B2B7E4)) + DBaseActor::at(actor).pos().y()) as f64,
        DBaseActor::at(actor).pos().z() as f64,
        (actor + 0x698) as u32,
    );
    call2_f64(
        W76_FN_800146D0,
        DBaseActor::at(actor).scale().x() as f64,
        (actor + 0x698) as u32,
    );

    let get_state = ActUnk80a23300OwnerVtable::at(owner_vtable).unk_28() as usize;
    let mut state = call1(get_state, owner as u32) as usize;
    let mut compare = platform::read_u32(platform::read_u32(state) as usize + 0x14) as usize;
    let first = call2(compare, state as u32, crate::platform::rel(W76_STATE_80B6F9A8));
    if first == 0 {
        let owner_vtable = ActUnk80a23300Owner::at(owner as usize).unk_0() as usize;
        let get_state = ActUnk80a23300OwnerVtable::at(owner_vtable).unk_28() as usize;
        state = call1(get_state, owner as u32) as usize;
        compare = platform::read_u32(platform::read_u32(state) as usize + 0x14) as usize;
        if call2(compare, state as u32, crate::platform::rel(W76_STATE_80B6F9E8)) == 0 {
            return 1;
        }
    }
    call2(FN_80064F50, actor as u32, 0);
    1
}

/// Block A release step (vtable slot `+0x14`): detach the child and the clip.
///
/// When the child object `+0x6BC` is present its first render request is
/// looked up (`0x80078520(child, 0)`) and popped from the list at `+0x698`
/// (`0x80014860`). The animation holder `+0x534` is then advanced
/// (`0x8007F950`).
///
/// # Original
/// - Ghidra: `FUN_80a23850` at `0x80A23850` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a23850_FUN_80a23850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: block A instance.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Pops one render request from the `+0x698` list and advances `+0x534`.
///
/// # Safety
/// `+0x6BC` must be null or a live object whose `+0x90A40` request table is
/// readable; `+0x698` must be an initialised list.
///
/// # Confidence
/// medium - the calls and offsets are literal; that `0x80014860` pops a node
/// is read from its own export (`0x80014820` is the matching push).
pub unsafe fn release_swich_child_80a23850(actor: usize) -> u32 {
    let child = DaEnBlockSwich::at(actor).child();
    if child != 0 {
        let request = call2(W76_FN_80078520, child, 0) as usize;
        call2(W76_FN_80014860, request as u32, (actor + 0x698) as u32);
    }
    call1(FN_8007F950, (actor + 0x534) as u32);
    1
}

/// Block A costume effect: raises `Wm_en_burst_s` and its sound `0x289`.
///
/// `0x802DCD70` is the `_savegpr_26` prologue; the two live incoming
/// registers are `r3` (the object) and `r4` (the variant tag, big-endian
/// `r3:r4` in the export's `call_u64` model). Three words of the
/// object (`+0x354`, `+0x358`, `+0x35C`) are saved, the effect id
/// `0x80B2B7F0[+0x6F8]` is spawned through `0x80064610`, and the saved words
/// are copied into the spawned effect so a burst keeps its identity.
///
/// The spawn position is the actor position, dropped by `8.0` when the tag is
/// `1` or raised by `24.0` otherwise, with the size word `5500.0`. The body
/// then raises the named effect `Wm_en_burst_s` at that point and submits
/// sound `0x289` through the sound manager.
///
/// # Original
/// - Ghidra: `FUN_80a238b0` at `0x80A238B0` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a238b0_FUN_80a238b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD70` entry call and the `0x802DCDBC` exit
///   call; they are the `_savegpr_26`/`_restgpr_26` pair. The object and tag
///   were the helper's fake `r3:r4` return, so they became the first two
///   parameters.
///
/// # Arguments
/// * `actor` - the live actor (`r3`, `lwz r7,4(r3)`).
/// * `tag` - the variant tag (`r4`, OR-ed with `0x10000` into the effect's
///   identity word).
///
/// # Side effects
/// Spawns one effect, copies three words into it, raises the named effect and
/// plays one sound.
///
/// # Safety
/// `actor` must be a live actor with `+0x6F8` in `0..3`; the spawn latch globals
/// `0x80429D18`/`0x80429D20`/`0x80429D24` must be writable.
///
/// # Confidence
/// medium - every constant, index and call is literal; the five-argument shape
/// of `0x80064610` is inferred from the export's casts.
pub unsafe fn spawn_swich_burst_80a238b0(actor: usize, tag: u32) {
    let saved_354 = platform::read_u16(actor + DActor::OFFSET_UNK_354);
    let saved_358 = platform::read_u32(actor + DActor::OFFSET_UNK_358);
    let saved_35c = DaEnBlockSwich::at(actor).unk_35c();

    // observed 0x80A238D4/0x80A238F4/0x80A23904: the three words also go into
    // the shared spawn latch that 0x80064610 reads before it builds the actor.
    platform::write_u16(0x8042_9D18, saved_354);
    platform::write_u32(0x8042_9D24, saved_35c);
    platform::write_u32(0x8042_9D20, saved_358);

    let variant = DaEnBlockSwich::at(actor).variant() as usize;
    let effect_id = crate::game::layouts::W76Tbl80b2b7f0Record::at(crate::platform::rel(W76_TBL_80B2B7F0)).entry(variant) as u32;
    let effect = call5(
        FN_80064610,
        effect_id,
        FBase::at(actor).params() | tag | 0x1_0000,
        (actor + DBaseActor::OFFSET_POS) as u32,
        0,
        DActor::at(actor).layer() as u32,
    ) as usize;
    if effect != 0 {
        DaEnBlockSwichEffect::at(effect).set_unk_354(saved_354);
        DaEnBlockSwichEffect::at(effect).set_unk_35c(saved_35c);
        DaEnBlockSwichEffect::at(effect).set_unk_358(saved_358);
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = DBaseActor::at(actor).pos().x().to_bits();
    position[1] = if tag == 1 {
        (DBaseActor::at(actor).pos().y() - read_f32(crate::platform::rel(W76_DAT_80B2B7E8))).to_bits()
    } else {
        (DBaseActor::at(actor).pos().y() + read_f32(crate::platform::rel(W76_DAT_80B2B7F8))).to_bits()
    };
    position[2] = platform::read_u32(crate::platform::rel(W76_DAT_80B2B7FC));

    call5(
        FN_8016C890,
        crate::platform::rel(W76_STR_WM_EN_BURST_S),
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    let sound_manager = platform::read_u32(W76_DAT_80429D60);
    let mut sound_position = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(
        FN_8006A4B0,
        sound_position.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32,
    );
    call4(
        FN_80198C30,
        sound_manager,
        0x289,
        sound_position.as_mut_ptr() as u32,
        0,
    );
}

/// Deleting destructor of block B's state class.
///
/// Same two-stage form as [`delete_staff_roll_state_80a23180`]; the second block of the run carries
/// its own copy.
///
/// # Original
/// - Ghidra: `FUN_80a23ec0` at `0x80A23EC0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a23ec0_FUN_80a23ec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: state record to tear down; may be null.
/// - `free_flag`: positive values release the block.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// `0x8015F800(state, 0)`, then `0x802B9280(state)` when the flag is positive.
///
/// # Safety
/// `state` must be a live record of this class or null.
///
/// # Confidence
/// high - byte-identical in shape to [`delete_staff_roll_state_80a23180`].
pub unsafe fn delete_swich_state_80a23ec0(state: usize, free_flag: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if free_flag > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// First `0x802DCBFC` this-adjusting forwarder of block B.
///
/// # Original
/// - Ghidra: `FUN_80a23fe0` at `0x80A23FE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a23fe0_FUN_80a23fe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_keronpa_execute_state`].
///
/// # Confidence
/// medium - the call is literal; the `r12` receiver shuffle is outside the
/// printed body.
pub unsafe fn call_interface_slot_18_80a23fe0(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second `0x802DCBFC` this-adjusting forwarder of block B.
///
/// # Original
/// - Ghidra: `FUN_80a24010` at `0x80A24010` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a24010_FUN_80a24010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_keronpa_execute_state`].
///
/// # Confidence
/// medium - identical to [`call_interface_slot_18_80a23fe0`]; the call itself is literal.
pub unsafe fn call_interface_slot_24_80a24010(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// State `Wait`, entry: does nothing.
///
/// # Original
/// - Address: `0x80A23BF0` (`d_enemiesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_block_swich_initialize_state_wait(_this: usize) {
}

/// State `Wait`, every frame: tail call of `0x80A239F0`.
///
/// # Original
/// - Address: `0x80A23C10` (`d_enemiesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_block_swich_execute_state_wait(this: usize) {
    bump_swich_block_80a239f0(this);
}

/// State `Wait`, leave: does nothing.
///
/// # Original
/// - Address: `0x80A23C00` (`d_enemiesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_block_swich_finalize_state_wait(_this: usize) {
}

/// Handles a hit while the block waits: when the current state is the one at
/// `0x80B6F9A8` and `0x800212C0` reports a hit, hands the message for that side
/// to virtual `+0xD4` and records the bump in `+0x68A`/`+0x689`.
///
/// # Original
/// - Address: `0x80A239F0` (`d_enemiesNP`), 212 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn bump_swich_block_80a239f0(this: usize) {
    let manager = this + 0x394;
    let get_state = crate::platform::read_u32(crate::platform::read_u32(manager) as usize + 0x28);
    let current = crate::platform::call1(get_state as usize, manager as u32);
    let is_same = crate::platform::read_u32(crate::platform::read_u32(current as usize) as usize + 0x14);
    if crate::platform::call2(is_same as usize, current, crate::platform::rel(0x80B6_F9A8)) == 0 {
        return;
    }
    let mode = crate::platform::call1(0x8002_12C0, this as u32) & 0xFF;
    if mode == 0 {
        return;
    }
    if mode == 1 {
        crate::platform::call2(
            crate::platform::read_u32(crate::platform::read_u32(this + 0x60) as usize + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            0x8035_2A34,
        );
        crate::platform::write_u8(this + 0x68A, 2);
        crate::platform::write_u8(this + 0x689, 0);
    } else {
        crate::platform::call2(
            crate::platform::read_u32(crate::platform::read_u32(this + 0x60) as usize + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            0x8035_2A74,
        );
        crate::platform::write_u8(this + 0x68A, 1);
        crate::platform::write_u8(this + 0x689, 1);
    }
}
