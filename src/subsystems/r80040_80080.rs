//! Range lane `0x80040000..0x80080000`: promoted bodies plus Phase 1.5 staging.
//!
//! The promotion passes emptied this file, and its ledger rows point at the
//! semantic modules below. Phase 1.5 now appends untabled `main.dol` starts (no
//! `functions.tsv` row) as staging bodies; each carries
//! `# Original (untabled)` and moves to a semantic module once its subsystem is
//! understood.
//!
//! # Promoted, by destination
//!
//! | Address | Function | New home |
//! |---|---|---|
//! | `0x80040540` | `s_f_state_id_destruct` | [`crate::runtime::cpp`] |
//! | `0x800405A0` | `s_f_state_virtual_id_destruct` | [`crate::runtime::cpp`] |
//! | `0x80040720` | `s_f_state_virtual_id_super_id` | [`crate::runtime::cpp`] |
//! | `0x80040800` | `s_f_state_id_is_same_name` | [`crate::runtime::cpp`] |
//! | `0x800408C0` | `s_f_state_id_execute_state_08c0` | [`crate::runtime::cpp`] |
//! | `0x800483F0` | `s_lib_calc_timer` | [`crate::runtime::cpp`] (appended) |
//! | `0x80048C40` | `da_pl_base_set_vs_pl_hip_attack_effect` | [`crate::game::player`] |
//! | `0x8004B160` | `da_pl_base_check_saka_reverse` | [`crate::game::player`] |
//! | `0x8004B1A0` | `da_pl_base_is_saka` | [`crate::game::player`] |
//! | `0x8004B1C0` | `da_pl_base_is_slip_saka` | [`crate::game::player`] |
//! | `0x8004B520` | `da_pl_base_get_saka_stop_accele` | [`crate::game::player`] |
//! | `0x8004BF00` | `da_pl_base_get_power_change_type` | [`crate::game::player`] |
//! | `0x8004BF80` | `hash_40536_d1_e_9_e6_f1_c48` | [`crate::game::player`] |
//! | `0x8004CD20` | `da_pl_base_set_sand_funsui_land_effect` | [`crate::game::player`] |
//! | `0x8004DE30` | `da_pl_base_is_demo_mode` | [`crate::runtime::cpp`] (appended) |
//! | `0x80041C00` | `da_fly_dokan_create` | [`crate::game::actors::dokan`] |
//! | `0x80041D40` | `da_fly_dokan_create_mdl` | [`crate::game::actors::dokan`] |
//! | `0x80042350` | `da_fly_dokan_fly` | [`crate::game::actors::dokan`] |
//! | `0x80042970` | `da_ice_ashiba_base_do_delete` | [`crate::game::actors::dokan`] |
//! | `0x80042A70` | `da_kawanagare_obj_create` | [`crate::game::actors::dokan`] |
//!
//! # Why the file is empty
//!
//! A range module is extraction staging, not a subsystem (see
//! `docs/ORGANIZATION.md`). Once every sampled function is understood, nothing
//! is left to stage. The ledger rows point at the destinations, and
//! `docs/COVERAGE_r80040_80080.md` keeps the inventory, the clustering and the
//! reading order for the rest of the range.
//!
//! # Range inventory
//!
//! `functions.tsv` lists 1,015 entries in this range; 874 are at least 16 bytes
//! and 141 are shorter. This lane sampled 20 entries for clear evidence rather
//! than address contiguity: all 20 are promoted (19 `translated`, 1 `partial`),
//! none remain staged. The other 854 eligible entries are unclassified; the
//! coverage doc lists the best next reads.
//!
//! # Where to read next
//!
//! * [`crate::game::player`] - the gameplay player's pose/state predicates and
//!   the two effect spawns, beside the sound library's sequence player.
//! * [`crate::runtime::cpp`] - destructor/vtable plumbing and the two generic
//!   byte-field helpers.
//! * [`crate::game::actors::dokan`] - the `obj_dokan` pipe actor.

// ---------------------------------------------------------------------------
// Phase 1.5 staging: untabled `main.dol` starts (no `functions.tsv` row).
//
// These bodies come from `work/phase15/slices/s03.tsv`. Every entry address is
// 4-byte aligned, starts with a standard `stwu r1` prologue and is immediately
// preceded by a zero word, so each is a real function start rather than an
// interior label or a jump-table arm. Extents were measured by walking the
// listing to its own `bclr 20,0`.
// ---------------------------------------------------------------------------

use crate::game::vslot;
use crate::game::layouts::{Obj8006a570Out, Obj8006a570Src};
use crate::game::layouts::{Obj80045f40, Obj80045f40PairB, Obj80062850, Obj800675c0, RecDaSpinChildBaseInitializeStateMove};
use crate::game::layouts::{DAcPy, DBgCtr, DaLiftRemoconMain, DaPlBase, Obj800181f0, Obj80034700, Obj80041920, Obj80042B40, Obj80043820, Obj80043820Camera, Obj80043A30, Obj80043A30Other, Obj80043A30OtherPointer, Obj80044760, Obj80045f40This, Obj80052EF0Second, Obj80059120, Obj80062920, Obj80063090, Obj80063B60, Obj80063C10, Obj800656C0, Obj80069E50, Obj80069E50Manager, Obj8006A570, Obj8006C1C0, Obj8006C1C0Child, Obj8006C1C0Manager, Obj8006C1C0Target, Obj8006c1c0Resolved, Obj8007C950, Obj8007C950B, Obj8007CA30, Obj8007CA30Other, Obj8007E520, Obj8007E520Manager, Obj8007E520Node, Obj8007E520Record, Obj800825E0};
use crate::platform::{self, read_f32, read_u8, read_u16, read_u32, write_f32, write_u8, write_u16, write_u32, GuestLocal, call1, call2, call3, call4, call5};

/// Destroys a `0x42C`-embedded sub-object, then the `+0x3D0` sub-object, and
/// optionally frees the allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80041400`.
/// - Address: `0x80041400`, extent `0xA0` bytes (end `0x800414A0`), ending at the `bclr 20,0`.
/// - Table: slot `16` of `0x80306A28` (word at `0x80306A68`), role unknown.
/// - Observed: `stwu r1,-0x20`; `mflr`; null test on `r3`; saves `r29/r30/r31`;
///   `r30 = r4`, `r29 = r3`; `addic. r31,r3,0x42C` guards the member teardown;
///   stores `0x80329958` at `r31`; `bl 0x8016D4B0(r31)`; a second `r31 != 0`
///   test guards `bl 0x802D7B20(r31,0)`; `bl 0x80069060(r29+0x3D0,-1)`;
///   `bl 0x800671B0(r29,0)`; `free_it > 0` guards `bl 0x80162920(r29)`; returns
///   `r29`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `free_it`: positive to release the object through `0x80162920` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the member destructor, installs its vtable, tears down the `+0x3D0`
/// child and may free the whole object.
///
/// # Safety
/// A non-null `this` must be a live object whose `+0x42C` and `+0x3D0` members
/// were constructed.
///
/// # Confidence
/// medium - the null guard, vtable store, member offsets and all four calls are
/// literal; the member roles come from the destructor shape only.
pub unsafe fn destroy_with_member_80041400(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let t = this as usize;
        let member = t + 0x42C;
        if member != 0 {
            write_u32(member, 0x8032_9958);
            platform::call1(0x8016_D4B0, member as u32);
            if member != 0 {
                platform::call2(0x802D_7B20, member as u32, 0);
            }
        }
        platform::call2(0x8006_9060, (t + 0x3D0) as u32, 0xFFFF_FFFF);
        platform::call2(0x8006_71B0, this, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

/// Destroys one object through the base destructor and optionally frees it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80041860`.
/// - Address: `0x80041860`, extent `0x58` bytes (end `0x800418B8`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x80306CB4` (word at `0x80306CB4`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; null test on `r3`; `r31 = r4`, `r30 = r3`;
///   `bl 0x8015F800(r30,0)`; `cmpwi r31,0` + `bc 4,1` guard; `bl 0x802B9280(r30)`;
///   epilogue returns `r30`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `free_it`: positive to release the object through `0x802B9280` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the `0x8015F800` destructor and possibly the shared deallocator.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x8015F800`.
///
/// # Confidence
/// high - the null gate, both calls and the `free_it > 0` test are literal.
pub unsafe fn release_object_80041860(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Walks up to five `+0x30` links while each child's virtual `+0x0C` test
/// returns zero, then finishes through `0x80041A00` and `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80041920`.
/// - Address: `0x80041920`, extent `0xDC` bytes (end `0x800419FC`), ending at the `bclr 20,0`.
/// - Table: slot `7` of `0x80306C80` (word at `0x80306C9C`), role unknown.
/// - Observed: five repetitions of `lwz r3,0x30(r31)` / `lwz r12,0(r3)` /
///   `lwz r12,0xC(r12)` / `bcctr 20,0`; each non-zero result branches to the
///   epilogue with the parent in `r31`, each zero result advances `r31`; after
///   the fifth zero the code loads the next child, calls `0x80041A00(child)`
///   and replaces `r31`; the epilogue calls `0x8015F930(r31)` and returns its
///   result.
///
/// # Arguments
/// - `this`: head of the linked chain (`r3`). Each node stores its next node at
///   `+0x30` and a vtable at `+0`.
///
/// # Returns
/// The word at `+0x08` of the node that `0x8015F930` receives (`0x8015F930`
/// itself is `lwz r3,0x8(r3); blr`).
///
/// # Side effects
/// Up to six virtual calls through slot `+0x0C`, one `0x80041A00` call and one
/// `0x8015F930` call.
///
/// # Safety
/// Every node reached must be live and every `+0x30` child must expose a
/// readable vtable with a callable `+0x0C` slot.
///
/// # Confidence
/// medium - the depth of five, the `+0x30` link, the `+0x0C` virtual slot and
/// the two tail helpers are literal; the meaning of the per-node test is
/// inferred from the chain shape (`0x80041A00` repeats the same probe).
pub unsafe fn get_base_state_number_80041920(this: u32) -> u32 {
    let mut node = this as usize;
    let mut probe = 0;
    while probe < 5 {
        let child = Obj80041920::at(node).child() as usize;
        if crate::game::bases::vmethod0(child, 0x0C) != 0 {
            return platform::call1(0x8015_F930, node as u32);
        }
        probe += 1;
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe < 5 {
            node = Obj80041920::at(node).child() as usize;
        }
    }
    let child = Obj80041920::at(node).child() as usize;
    let tail = platform::call1(0x8004_1A00, child as u32) as usize;
    platform::call1(0x8015_F930, tail as u32)
}

/// Forwards `(a, b)` to the `0x802DCBFC` dispatcher, with `a` also used as the
/// descriptor carrier and `a + 0x0C` as the descriptor offset.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80041B70`.
/// - Address: `0x80041B70`, extent `0x30` bytes (end `0x80041BA0`), ending at the `bclr 20,0`.
/// - Table: slot `8` of `0x80306C80` (word at `0x80306CA0`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r5 = r3`, `r3 = r4`,
///   `r12 = r5 + 0x0C`; `bl 0x802DCBFC`; `ori r0,r0,0` (nop); epilogue returns
///   the callee's `r3`.
///
/// # Arguments
/// - `a`: interface object (`r3`); its `+0x0C` descriptor is dispatched.
/// - `b`: receiver (`r4`), also left in `r4` for the selected method.
///
/// # Returns
/// The selected method's `r3`.
///
/// # Side effects
/// Whatever the selected interface method does.
///
/// # Safety
/// `a` must expose a live interface descriptor at `+0x0C`, and `b` the vtable
/// the dispatcher walks.
///
/// # Confidence
/// high - the argument shuffle, `+0x0C` offset and dispatcher address are
/// literal; the dispatcher's register contract is documented on
/// [`crate::game::bases::interface_call_thunk`].
pub unsafe fn call_interface_slot_c_80041b70(a: u32, b: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x0C)
}

/// Destroys one object through `0x800671B0` and optionally frees it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042EC0`.
/// - Address: `0x80042EC0`, extent `0x58` bytes (end `0x80042F18`), ending at the `bclr 20,0`.
/// - Table: slot `16` of `0x80307070` (word at `0x803070B0`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; null test on `r3`; `r31 = r4`, `r30 = r3`;
///   `bl 0x800671B0(r30,0)`; `cmpwi r31,0` + `bc 4,1` guard;
///   `bl 0x80162920(r30)`; epilogue returns `r30`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `free_it`: positive to release the object through `0x80162920` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs `0x800671B0(this,0)` and possibly `0x80162920(this)`.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x800671B0`.
///
/// # Confidence
/// high - the null gate, both calls and the `free_it > 0` test are literal.
pub unsafe fn release_object_80042ec0(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8006_71B0, this, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

/// Forwards `(a, b)` to the `0x802DCBFC` dispatcher at descriptor offset
/// `a + 0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80043740`.
/// - Address: `0x80043740`, extent `0x30` bytes (end `0x80043770`), ending at the `bclr 20,0`.
/// - Table: slot `8` of `0x8030735C` (word at `0x8030737C`), role unknown.
/// - Observed: the same twelve-instruction body as [`call_interface_slot_c_80041b70`]: `r5 = r3`,
///   `r3 = r4`, `r12 = r5 + 0x0C`, `bl 0x802DCBFC`, return the callee's `r3`.
///
/// # Arguments
/// - `a`: interface object (`r3`), descriptor at `+0x0C`.
/// - `b`: receiver (`r4`), forwarded unchanged.
///
/// # Returns
/// The selected method's `r3`.
///
/// # Side effects
/// Whatever the selected interface method does.
///
/// # Safety
/// Same contract as [`call_interface_slot_c_80041b70`].
///
/// # Confidence
/// high - byte-for-byte the same thunk as [`call_interface_slot_c_80041b70`].
pub unsafe fn call_interface_slot_c_80043740(a: u32, b: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x0C)
}

/// Destroys one object through `0x800DAE00` and optionally frees it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80044400`.
/// - Address: `0x80044400`, extent `0x58` bytes (end `0x80044458`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x80318E48` (word at `0x80318E48`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; null test on `r3`; `r31 = r4`, `r30 = r3`;
///   `bl 0x800DAE00(r30,0)`; `cmpwi r31,0` + `bc 4,1` guard;
///   `bl 0x802B9280(r30)`; epilogue returns `r30`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `free_it`: positive to release the object through `0x802B9280` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs `0x800DAE00(this,0)` and possibly the shared deallocator.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x800DAE00`.
///
/// # Confidence
/// high - the null gate, both calls and the `free_it > 0` test are literal.
pub unsafe fn release_object_80044400(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x800D_AE00, this, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Initialises a `0x44E`-sized object: runs two base constructors, then stamps
/// the `+0x3F8` self pointer, the `+0x3FC` float default and the `+0x400` byte.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80044760`.
/// - Address: `0x80044760`, extent `0x58` bytes (end `0x800447B8`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x803074B0` (word at `0x803074B0`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r3`; `bl 0x80044460(r31)`;
///   `sth 0x4000` to `+0x44E`; `bl 0x80044550(r31)`;
///   `lfs f0, r2-0x789C`; `stw r31+0x404` at `+0x3F8`; `stfs f0` at `+0x3FC`;
///   `stb 9` at `+0x400`; `li r3,1`; `blr`.
///
/// # Arguments
/// - `this`: object base (`r3`), already allocated.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes the `+0x3F8..+0x401` initialisation block and calls both base
/// constructors.
///
/// # Safety
/// `this` must be writable for at least `0x44E` bytes and accepted by both
/// constructors.
///
/// # Confidence
/// high - every store, offset and the single `r2` float load are literal.
pub unsafe fn init_object_fields_80044760(this: u32) -> u32 {
    let t = this as usize;
    let t_view = Obj80044760::at(t);
    platform::call1(0x8004_4460, this);
    t_view.set_unk_44e(0x4000);
    platform::call1(0x8004_4550, this);
    let default = read_f32(crate::boot::entry::SDA2_BASE - 0x789C);
    t_view.set_unk_3f8((t + 0x404) as u32);
    t_view.set_unk_3fc(default);
    t_view.set_unk_400(9);
    1
}

/// Calls `0x8016A5D0`, and when its result differs from `+0x3BC`, invokes the
/// `+0x3C8` sub-object's virtual `+0x10` method; always returns `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80044850`.
/// - Address: `0x80044850`, extent `0x50` bytes (end `0x800448A0`), ending at the `bclr 20,0`.
/// - Table: slot `3` of `0x803074B0` (word at `0x803074BC`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r3`; `bl 0x8016A5D0` (the callee
///   only reads `r13-0x5298` and returns it); `lwz r0,0x3BC(r31)`;
///   `cmpl cr0,r0,r3`; `beq` the virtual call; otherwise
///   `lwz r12,0x3C8(r31)`, `lwz r12,0x10(r12)`, `bcctr` with `r3 = r31+0x3C8`;
///   `li r3,1`; epilogue.
///
/// # Arguments
/// - `this`: object base (`r3`).
///
/// # Returns
/// `1`.
///
/// # Side effects
/// One call to `0x8016A5D0` and possibly one virtual call through `+0x3C8`.
///
/// # Safety
/// `this` must be readable through `+0x3C8`, and the `+0x3C8` sub-object's
/// vtable must expose a callable `+0x10` slot.
///
/// # Confidence
/// high - the comparison, the unconditional `1` return and both call sites are
/// literal.
pub unsafe fn refresh_on_change_80044850(this: u32) -> u32 {
    let t = this as usize;
    let t_view = Obj80044760::at(t);
    let current = platform::call1(0x8016_A5D0, this);
    if t_view.unk_3bc() != current {
        crate::game::bases::vmethod0(t + 0x3C8, 0x10);
    }
    1
}

/// Tears down the `+0x4E4` child and returns `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80045CD0`.
/// - Address: `0x80045CD0`, extent `0x28` bytes (end `0x80045CF8`), ending at the `bclr 20,0`.
/// - Table: slot `2` of `0x80307A7C` (word at `0x80307A84`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `addi r3,r3,0x4E4`; `bl 0x8007F950`;
///   `li r3,1`; epilogue.
///
/// # Arguments
/// - `this`: object base (`r3`); `0x8007F950` reads only `r3`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Unlinks and destroys the `+0x4E4` child through `0x8007F950`.
///
/// # Safety
/// `this+0x4E4` must be a live child accepted by `0x8007F950`.
///
/// # Confidence
/// high - the single call, the `+0x4E4` bias and the `1` return are literal.
pub unsafe fn forward_to_d_bg_ctr_release_80045cd0(this: u32) -> u32 {
    platform::call1(0x8007_F950, this + 0x4E4);
    1
}

/// Destroys the `+0x3E0` sub-object, then the base object, and optionally frees
/// the allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80046000`.
/// - Address: `0x80046000`, extent `0x70` bytes (end `0x80046070`), ending at the `bclr 20,0`.
/// - Table: slot `16` of `0x80307B50` (word at `0x80307B90`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; null test on `r3`; `r31 = r4`, `r30 = r3`;
///   `bl 0x8007F810(r30+0x3E0,-1)`; a repeated `r30 != 0` test guards
///   `bl 0x800671B0(r30,0)`; `free_it > 0` guards `bl 0x80162920(r30)`;
///   epilogue returns `r30`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `free_it`: positive to release the object through `0x80162920` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Destroys the `+0x3E0` child and the base object; may free the allocation.
///
/// # Safety
/// A non-null `this` must be a live object whose `+0x3E0` child was constructed.
///
/// # Confidence
/// high - the offsets, the `-1` argument, the redundant null re-test and the
/// `free_it > 0` guard are literal.
pub unsafe fn release_object_80046000(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let t = this as usize;
        platform::call2(0x8007_F810, (t + 0x3E0) as u32, 0xFFFF_FFFF);
        if this != 0 {
            platform::call2(0x8006_71B0, this, 0);
        }
        if free_it > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

/// Destroys a six-element array at `+0x74`, runs the `0x80197380` destructor,
/// and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800465F0`.
/// - Address: `0x800465F0`, extent `0x80` bytes (end `0x80046670`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x803089C8` (word at `0x803089C8`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; null test on `r3`; `r31 = r4`, `r30 = r3`;
///   three extra `beq` re-tests of the same `r3 == 0` compare (unreachable after
///   the first gate); `bl 0x802DCA98(r3+0x74, 0x80046490, 8, 6)`;
///   `bl 0x80197380(r30,0)`; `free_it > 0` guard; `bl 0x802B9280(r30)`;
///   epilogue returns `r30`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `free_it`: positive to release the object through `0x802B9280` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Destroys the six `0x08`-byte elements at `+0x74`, runs the cue destructor and
/// may free the object.
///
/// # Safety
/// A non-null `this` must be a live object with a six-element array at `+0x74`
/// built by `0x80046490`.
///
/// # Confidence
/// high - the array helper, element dtor, count/stride pair, destructor and
/// free guard are literal; the three repeated `beq`s are noted as dead.
pub unsafe fn release_object_800465f0(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let t = this as usize;
        platform::call4(0x802D_CA98, (t + 0x74) as u32, 0x8004_6490, 8, 6);
        platform::call2(0x8019_7380, this, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Stores `other` in the free slot at `+0x0C` after the `+0x0C` virtual test
/// succeeds, returning the slot address; otherwise returns zero.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80059120`.
/// - Address: `0x80059120`, extent `0x60` bytes (end `0x80059180`), ending at the `bclr 20,0`.
/// - Table: slot `1` of `0x80308988` (word at `0x8030898C`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r4`, `r30 = r3`; `r3 = r31`;
///   `lwz r12,0(r31)` / `lwz r12,0xC(r12)` / `bcctr`; on a non-zero result
///   `li r3,0`, otherwise `stw r31,0xC(r30)` and `addi r3,r30,4`; epilogue.
///
/// # Arguments
/// - `this`: container (`r3`), writes its `+0x0C` slot.
/// - `other`: candidate object (`r4`), also the virtual-call receiver.
///
/// # Returns
/// `this + 4` on success, `0` when the virtual test is non-zero.
///
/// # Side effects
/// One virtual call and, on success, one store.
///
/// # Safety
/// `other` must expose a readable vtable with a callable `+0x0C` slot; `this`
/// must be writable at `+0x0C`.
///
/// # Confidence
/// high - the branch polarity, the `+0x0C` store and the two return values are
/// literal.
pub unsafe fn store_object_if_refused_80059120(this: u32, other: u32) -> u32 {
    let t = this as usize;
    let t_view = Obj80059120::at(t);
    if crate::game::bases::vmethod0(other as usize, 0x0C) == 0 {
        t_view.set_unk_c(other);
        (t + 4) as u32
    } else {
        0
    }
}

/// Destroys one object through `0x8015F800` and optionally frees it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8005B090`.
/// - Address: `0x8005B090`, extent `0x58` bytes (end `0x8005B0E8`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x803095DC` (word at `0x803095DC`), role unknown.
/// - Observed: instruction-for-instruction [`release_object_80041860`]: null gate on `r3`,
///   `bl 0x8015F800(r30,0)`, `free_it > 0` guard and `bl 0x802B9280(r30)`.
///
/// # Arguments
/// - `this`: object base, or zero (`r3`).
/// - `free_it`: positive to release the object through `0x802B9280` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the `0x8015F800` destructor and possibly the shared deallocator.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x8015F800`.
///
/// # Confidence
/// high - the body matches [`release_object_80041860`] word for word.
pub unsafe fn release_object_8005b090(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Destroys one object through `0x800671B0` and optionally frees it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80061B00`.
/// - Address: `0x80061B00`, extent `0x58` bytes (end `0x80061B58`), ending at the `bclr 20,0`.
/// - Table: slot `16` of `0x80309760` (word at `0x803097A0`), role unknown.
/// - Observed: instruction-for-instruction [`release_object_80042ec0`]: null gate on `r3`,
///   `bl 0x800671B0(r30,0)`, `free_it > 0` guard and `bl 0x80162920(r30)`.
///
/// # Arguments
/// - `this`: object base, or zero (`r3`).
/// - `free_it`: positive to release the object through `0x80162920` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs `0x800671B0(this,0)` and possibly `0x80162920(this)`.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x800671B0`.
///
/// # Confidence
/// high - the body matches [`release_object_80042ec0`] word for word.
pub unsafe fn release_object_80061b00(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8006_71B0, this, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// Phase 1.5 staging, slice s04: untabled `main.dol` starts (no tsv row).
//
// Every entry address below is 4-byte aligned, opens with a standard `stwu r1`
// prologue and is immediately preceded by a zero word; extents were measured
// by walking the listing to its own terminal `bclr 20,0` / tail `bcctr`.
// ---------------------------------------------------------------------------

/// Advances every record of the array at `+0x3DC` through `0x8007FDA0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062920`.
/// - Address: `0x80062920`, extent `0x54` bytes (end `0x80062974`), ending at the `bclr 20,0`.
/// - Table: slot `6` of `0x80309A1C` (word at `0x80309A34`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `lwz r0,0x3D8(r3)`;
///   `cmpi cr0,r0,0`; `beq` past the whole walk when the word is zero;
///   `r31 = *(r3+0x3DC)`, `r30 = *(r3+0x3E0)`; `bl 0x8007FDA0(r31)`;
///   `r31 += 0xE4`; `cmpl r31,r30`; `blt` the loop; epilogue with no explicit
///   `r3` assignment.
///
/// # Arguments
/// * `this` - object base (`r3`); `+0x3D8` is the gate word and
///   `+0x3DC..+0x3E0` the record array bounds.
///
/// # Returns
/// None observed; the original leaves `r3` as whatever the last loop call
/// returned.
///
/// # Side effects
/// Calls `0x8007FDA0` once per `0xE4`-byte record.
///
/// # Safety
/// A non-zero `+0x3D8` word requires `+0x3DC`/`+0x3E0` to bound a live array of
/// `0xE4`-byte records accepted by `0x8007FDA0`.
///
/// # Confidence
/// medium - the guard polarity, bounds, stride and call are literal; the
/// record role is inferred from the stride and the callee.
pub unsafe fn run_track_records_80062920(this: u32) {
    let t = this as usize;
    let t_view = Obj80062920::at(t);
    if t_view.unk_3d8() != 0 {
        let mut record = t_view.track_begin() as u32;
        let end = t_view.track_end() as u32;
        loop {
            platform::call1(0x8007_FDA0, record as u32);
            record = record.wrapping_add(0xE4);
            if record >= end {
                break;
            }
        }
    }
}

/// Walks the `+0x30` child chain to the first node whose child answers
/// nonzero from its `+0x0C` slot, and returns that node's `+0x08` word.
///
/// # Original (untabled)
/// - `0x80062C20`, with its recursive helper at `0x80062D00`; `0x8015F930`
///   is `lwz r3,0x8(r3)`.
///
/// # Safety
/// The chain must end in a child that answers nonzero.
pub unsafe fn forward_member30_vslot0c_80062c20(this: u32, _arg: u32) -> u32 {
    let mut node = this as usize;
    loop {
        let child = Obj80041920::at(node).child() as usize;
        let vtable = read_u32(child) as usize;
        let entry = read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize;
        if platform::call1(entry, child as u32) != 0 {
            break;
        }
        // 0x80062C50: `+0x30` is loaded again after the probe.
        node = Obj80041920::at(node).child() as usize;
    }
    read_u32(node + 8)
}

/// Forwards a two-word call to the `0x802DCBFC` dispatcher at `first + 0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062E70`.
/// - Address: `0x80062E70`, extent `0x30` bytes (end `0x80062EA0`), ending at the `bclr 20,0`.
/// - Table: slot `8` of `0x80309BD8` (word at `0x80309BF8`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r5 = r3`; `r3 = r4`;
///   `r12 = r5 + 0x0C`; `bl 0x802DCBFC`; `ori r0,r0,0` (nop); epilogue.
///   `r4` still holds `second`, so the selected method receives it twice.
///
/// # Arguments
/// * `first` - interface object (`r3`); its `+0x0C` descriptor selects the method.
/// * `second` - receiver in `r3`/`r4`, also passed as the second method word.
///
/// # Returns
/// The dispatcher's `r3` is left in place; no explicit return is observed.
///
/// # Side effects
/// Whatever the selected interface method does.
///
/// # Safety
/// `first+0x0C` must be a live descriptor and `second` must be the object the
/// selected method expects.
///
/// # Confidence
/// high - every register move, the `+0x0C` offset and the dispatcher address
/// are literal, matching the documented `interface_call3` thunk shape.
pub unsafe fn call_member_pointer_at_0c_80062e70(first: u32, second: u32) {
    let _ = crate::game::bases::interface_call3::<u32>(
        first as usize,
        second,
        0x0C,
        second,
        first,
    );
}

/// Releases the 32 part models and two model records when the stream word is
/// stale, then returns `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063630`.
/// - Address: `0x80063630`, extent `0xA8` bytes (end `0x800636D8`), ending at the `bclr 20,0`.
/// - Table: slot `3` of `0x80309CB0` (word at `0x80309CBC`), role unknown.
/// - Observed: `stwu r1,-0x20`; `bl 0x8007F950(this+0x558)`; `bl 0x8016A5D0`
///   with the previous `r3` still live; `cmpl` the result against `+0x3A8`;
///   when different, a 32-iteration loop over `+0x3C0` (stride `0xC`) calls
///   each record's `+0x10` virtual slot, then the same slot on `+0x3B4` and
///   `+0x540`; `li r3,1`; epilogue.
///
/// # Arguments
/// * `this` - object base (`r3`); `+0x558` linked node, `+0x3A8` stream word,
///   `+0x3C0` part array, `+0x3B4`/`+0x540` model records.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// One `0x8007F950` unlink, one stream query and up to 34 virtual releases.
///
/// # Safety
/// `this` must be live with valid vtables on every part and model record.
///
/// # Confidence
/// high - the comparison, count, stride and all call sites are literal.
pub unsafe fn call_part_model_slot10_80063630(this: u32) -> u32 {
    let t = this as usize;
    let t_view = Obj80044760::at(t);
    let unlinked = platform::call1(0x8007_F950, (t + 0x558) as u32);
    let stream = platform::call1(0x8016_A5D0, unlinked);
    if t_view.unk_3a8() != stream {
        let mut part = t + 0x3C0;
        let mut index = 0;
        while index < 32 {
            let vtable = read_u32(part) as usize;
            let release = read_u32(vtable + 0x10) as usize;
            platform::call1(release, part as u32);
            part += 0x0C;
            index += 1;
        }
        for model in [t + 0x3B4, t + 0x540] {
            let vtable = read_u32(model) as usize;
            let release = read_u32(vtable + 0x10) as usize;
            platform::call1(release, model as u32);
        }
    }
    1
}

/// Tears down the `+0x558` node, the `+0x540`/`+0x3B4` models, the `+0x3C0`
/// part array and the `+0x394` context, then optionally releases the base.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063770`.
/// - Address: `0x80063770`, extent `0xA4` bytes (end `0x80063814`), ending at the `bclr 20,0`.
/// - Table: slot `16` of `0x80309CB0` (word at `0x80309CF0`), role unknown.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; `r31 = r4`, `r30 = r3`;
///   `bl 0x8007F810(+0x558,-1)`; `bl 0x8016A340(+0x540,-1)`;
///   `bl 0x802DCA98(+0x3C0,0x8016A340,0xC,0x20)`; `bl 0x8016A340(+0x3B4,-1)`;
///   `bl 0x80069060(+0x394,-1)`; `bl 0x800642B0(this,0)`;
///   `free_it > 0` guards `bl 0x80162920(this)`; epilogue returns `r30`.
///
/// # Arguments
/// * `this` - object base, or zero (`r3`).
/// * `free_it` - positive to run the `0x80162920` base release (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Releases four members, runs the array destructor and may release the base.
///
/// # Safety
/// A non-null `this` must be a live object with the listed members constructed.
///
/// # Confidence
/// high - every offset, element destructor, count and stride is literal.
pub unsafe fn destroy_with_members_80063770(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let t = this as usize;
        platform::call2(0x8007_F810, (t + 0x558) as u32, 0xFFFF_FFFF);
        platform::call2(0x8016_A340, (t + 0x540) as u32, 0xFFFF_FFFF);
        platform::call4(0x802D_CA98, (t + 0x3C0) as u32, 0x8016_A340, 12, 32);
        platform::call2(0x8016_A340, (t + 0x3B4) as u32, 0xFFFF_FFFF);
        platform::call2(0x8006_9060, (t + 0x394) as u32, 0xFFFF_FFFF);
        platform::call2(0x8006_42B0, this, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

/// Reports whether `0x80064540` succeeds and the `+0x3D0` word is non-zero.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063B60`.
/// - Address: `0x80063B60`, extent `0x4C` bytes (end `0x80063BAC`), ending at the `bclr 20,0`.
/// - Table: slot `10` of `0x80307B50` (word at `0x80307B78`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r3`; `bl 0x80064540`;
///   `beq` the zero return; otherwise `lwz r3,0x3D0(r31)`, `neg r0,r3`,
///   `or r0,r0,r3`, `rlwinm r3,r0,1,31,31`, which is non-zero exactly when
///   the word is non-zero; epilogue.
///
/// # Arguments
/// * `this` - object base (`r3`).
///
/// # Returns
/// `1` when the callee answers non-zero and `+0x3D0` is non-zero; otherwise
/// `0`.
///
/// # Side effects
/// One `0x80064540` call.
///
/// # Safety
/// `this` must be accepted by `0x80064540` and readable at `+0x3D0`.
///
/// # Confidence
/// high - the branch polarity and the `(-v | v) >> 31` idiom are literal.
pub unsafe fn check_pre_draw_and_member3d0_80063b60(this: u32) -> u32 {
    let t = this as usize;
    let t_view = Obj80063B60::at(t);
    if platform::call1(0x8006_4540, this) == 0 {
        0
    } else {
        (t_view.unk_3d0() != 0) as u32
    }
}

/// Forwards a two-word call to the `0x802DCBFC` dispatcher at `first + 0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063EF0`.
/// - Address: `0x80063EF0`, extent `0x30` bytes (end `0x80063F20`), ending at the `bclr 20,0`.
/// - Table: slot `8` of `0x80309F20` (word at `0x80309F40`), role unknown.
/// - Observed: the same twelve-instruction body as [`call_member_pointer_at_0c_80062e70`]:
///   `r5 = r3`, `r3 = r4`, `r12 = r5 + 0x0C`, `bl 0x802DCBFC`, nop, epilogue.
///
/// # Arguments
/// * `first` - interface object (`r3`), descriptor at `+0x0C`.
/// * `second` - receiver (`r4`), forwarded unchanged.
///
/// # Returns
/// The dispatcher's `r3` is left in place.
///
/// # Side effects
/// Whatever the selected interface method does.
///
/// # Safety
/// Same contract as [`call_member_pointer_at_0c_80062e70`].
///
/// # Confidence
/// high - byte-for-byte the same thunk as [`call_member_pointer_at_0c_80062e70`].
pub unsafe fn call_member_pointer_at_0c_80063ef0(first: u32, second: u32) {
    let _ = crate::game::bases::interface_call3::<u32>(
        first as usize,
        second,
        0x0C,
        second,
        first,
    );
}

/// Frees the object when both it and the size selector are positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80067060`.
/// - Address: `0x80067060`, extent `0x40` bytes (end `0x800670A0`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x8030EE00` (word at `0x8030EE00`), role unknown.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; `cmpi cr0,r4,0` + `ble`
///   skip; `bl 0x802B9280`; epilogue returns `r31 = this`.
///
/// # Arguments
/// * `this` - object base, or zero (`r3`).
/// * `free_it` - positive to release the object (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Possibly one `0x802B9280` release.
///
/// # Safety
/// A non-null `this` must be a live allocation accepted by `0x802B9280`.
///
/// # Confidence
/// high - both guards and the free call are literal.
pub unsafe fn release_object_80067060(this: u32, free_it: i32) -> u32 {
    if this != 0 && free_it > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Destroys the `+0x58` and `+0x1C` sub-objects and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80067320`.
/// - Address: `0x80067320`, extent `0x8C` bytes (end `0x800673AC`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x80311E80` (word at `0x80311E80`), role unknown.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; repeated `r3 == 0` tests
///   (dead after the first gate); `addic. r0,r3,0x40` then `addic. r3,r0,0x18`
///   guard `bl 0x8015F9F0(+0x58,0)`; `addic. r0,r30,4` then `addic. r3,r0,0x18`
///   guard `bl 0x8015F9F0(+0x1C,0)`; `free_it > 0` guards `bl 0x802B9280`;
///   epilogue returns `r30`.
///
/// # Arguments
/// * `this` - object base, or zero (`r3`).
/// * `free_it` - positive to release the object (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Up to two sub-object destructor calls and one free.
///
/// # Safety
/// A non-null `this` must be live with initialized `+0x58` and `+0x1C` members.
///
/// # Confidence
/// high - the offsets, the two `0x8015F9F0` calls and the free guard are
/// literal; the repeated null tests are dead on the non-null path.
pub unsafe fn release_members_80067320(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let t = this as usize;
        if this != 0 {
            if t + 0x40 != 0 && t + 0x58 != 0 {
                platform::call2(0x8015_F9F0, (t + 0x58) as u32, 0);
            }
            if t + 4 != 0 && t + 0x1C != 0 {
                platform::call2(0x8015_F9F0, (t + 0x1C) as u32, 0);
            }
        }
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Runs the `+0x30` release and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80067AE0`.
/// - Address: `0x80067AE0`, extent `0x58` bytes (end `0x80067B38`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x8030EF60` (word at `0x8030EF60`), role unknown.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; `r31 = r4`, `r30 = r3`;
///   `li r4,0`; `bl 0x8015F800(r30,0)`; `free_it > 0` guards `bl 0x802B9280`;
///   epilogue returns `r30`.
///
/// # Arguments
/// * `this` - object base, or zero (`r3`).
/// * `free_it` - positive to release the object (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// One `0x8015F800` destructor call and possibly one free.
///
/// # Safety
/// A non-null `this` must be accepted by `0x8015F800`.
///
/// # Confidence
/// high - both calls and the free guard are literal.
pub unsafe fn release_object_80067ae0(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Destroys the 14-element array at `+0x64`, runs `0x80197380`, and optionally
/// frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80069AE0`.
/// - Address: `0x80069AE0`, extent `0x78` bytes (end `0x80069B58`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x8032E008` (word at `0x8032E008`), role unknown.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; repeated `r3 == 0` test;
///   `bl 0x802DCA98(r3+0x64,0x80069A00,0x14,0x0E)`; `bl 0x80197380(r30,0)`
///   after `li r4,0`; `free_it > 0` guards `bl 0x802B9280`; epilogue returns
///   `r30`.
///
/// # Arguments
/// * `this` - object base, or zero (`r3`).
/// * `free_it` - positive to release the object (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the array destructor over 14 `0x14`-byte elements, the `0x80197380`
/// destructor and possibly one free.
///
/// # Safety
/// A non-null `this` must be live with a 14-element array at `+0x64` built by
/// `0x80069A00`.
///
/// # Confidence
/// high - the element destructor, count/stride pair, destructor and free guard
/// are literal; the repeated null test is dead on the non-null path.
pub unsafe fn release_array_object_80069ae0(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let t = this as usize;
        if this != 0 {
            platform::call4(0x802D_CA98, (t + 0x64) as u32, 0x8006_9A00, 20, 14);
            platform::call2(0x8019_7380, this, 0);
        }
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Runs the `0x80198BB0` release and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80069D70`.
/// - Address: `0x80069D70`, extent `0x58` bytes (end `0x80069DC8`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x8030F0C0` (word at `0x8030F0C0`), role unknown.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; `li r4,0`;
///   `bl 0x80198BB0(r30,0)`; `free_it > 0` guards `bl 0x802B9280`; epilogue
///   returns `r30`.
///
/// # Arguments
/// * `this` - object base, or zero (`r3`).
/// * `free_it` - positive to release the object (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// One `0x80198BB0` release and possibly one free.
///
/// # Safety
/// A non-null `this` must be accepted by `0x80198BB0`.
///
/// # Confidence
/// high - the release call, the explicit zero and the free guard are literal.
pub unsafe fn release_object_80069d70(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8019_8BB0, this, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Orders two actors by the adjusted `+0x152C` value, greater first.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8007C950`.
/// - Address: `0x8007C950`, extent `0x64` bytes (end `0x8007C9B4`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x802EF8B0` (word at `0x802EF8B0`), the four-entry
///   comparator table indexed by the selection byte in `d_bg_c_update_player_scroll_extents`.
/// - Observed: `stwu r1,-0x20`; `r5 = r3`, `r31 = r4`; loads
///   `G_CAMERA_OWNER` (`r13-0x58B0`); calls `0x8007C7D0` twice with `r3` =
///   manager and `f1` = each actor's `+0x152C` float; `fmr f31` the first
///   result; `fcmpo f31,f1`; `mfcr r3`; `rlwinm r3,r3,2,31,31` extracts the
///   greater-than bit; epilogue.
///
/// # Arguments
/// * `a` - first actor (`r3`).
/// * `b` - second actor (`r4`).
///
/// # Returns
/// `1` when the adjusted `a+0x152C` value is greater than `b`'s; otherwise `0`.
///
/// # Side effects
/// Two `0x8007C7D0` depth adjustments.
///
/// # Safety
/// Both actors must be readable at `+0x152C` and the camera owner at
/// `G_CAMERA_OWNER` must be live for `0x8007C7D0`.
///
/// # Confidence
/// high - the two loads, the manager argument, the compare and the extracted
/// CR bit are literal.
pub unsafe fn compare_camera_depth_gt_8007c950(a: u32, b: u32) -> u32 {
    let a_view = Obj8007C950::at(a as usize);
    let b_view = Obj8007C950B::at(b as usize);
    let manager = read_u32(crate::game::stage::G_CAMERA_OWNER) as usize;
    let first = crate::game::stage::camera_depth_nudge_outside_x_window(a_view.unk_152c(), manager);
    let second = crate::game::stage::camera_depth_nudge_outside_x_window(b_view.unk_152c(), manager);
    (first > second) as u32
}

/// Orders two actors by the adjusted `+0x152C` value, lesser first.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8007C9C0`.
/// - Address: `0x8007C9C0`, extent `0x64` bytes (end `0x8007CA24`), ending at the `bclr 20,0`.
/// - Table: slot `2` of `0x802EF8B0` (word at `0x802EF8B8`), the four-entry
///   comparator table indexed by the selection byte in `d_bg_c_update_player_scroll_extents`.
/// - Observed: the same body as [`compare_camera_depth_gt_8007c950`], except the final
///   `rlwinm r3,r3,1,31,31` extracts the less-than bit instead of the
///   greater-than bit.
///
/// # Arguments
/// * `a` - first actor (`r3`).
/// * `b` - second actor (`r4`).
///
/// # Returns
/// `1` when the adjusted `a+0x152C` value is less than `b`'s; otherwise `0`.
///
/// # Side effects
/// Two `0x8007C7D0` depth adjustments.
///
/// # Safety
/// Same contract as [`compare_camera_depth_gt_8007c950`].
///
/// # Confidence
/// high - only the extracted CR bit differs from [`compare_camera_depth_gt_8007c950`].
pub unsafe fn compare_camera_depth_lt_8007c9c0(a: u32, b: u32) -> u32 {
    let a_view = Obj8007C950::at(a as usize);
    let b_view = Obj8007C950B::at(b as usize);
    let manager = read_u32(crate::game::stage::G_CAMERA_OWNER) as usize;
    let first = crate::game::stage::camera_depth_nudge_outside_x_window(a_view.unk_152c(), manager);
    let second = crate::game::stage::camera_depth_nudge_outside_x_window(b_view.unk_152c(), manager);
    (first < second) as u32
}

// ---------------------------------------------------------------------------
// 0x800413D0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800413D0`.
/// - Address: `0x800413D0`, extent `4` bytes, the single word `blr` at
///   `0x800413D0`; the preceding word is zero and the following word is zero.
/// - Table: slot `78` of `0x80306A28` (word at `0x80306B5C`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_800413d0() {}

// ---------------------------------------------------------------------------
// 0x800413E0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800413E0`.
/// - Address: `0x800413E0`, extent `4` bytes, the single word `blr` at
///   `0x800413E0`; the preceding word is zero and the following word is zero.
/// - Table: slot `77` of `0x80306A28` (word at `0x80306B58`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_800413e0() {}

// ---------------------------------------------------------------------------
// 0x800423C0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800423C0`.
/// - Address: `0x800423C0`, extent `4` bytes, the single word `blr` at
///   `0x800423C0`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of `0x80306E38` (word at `0x80306E3C`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_800423c0() {}

// ---------------------------------------------------------------------------
// 0x800423D0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800423D0`.
/// - Address: `0x800423D0`, extent `4` bytes, the single word `blr` at
///   `0x800423D0`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80306E38` (word at `0x80306E38`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_800423d0() {}

// ---------------------------------------------------------------------------
// 0x80044AB0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80044AB0`.
/// - Address: `0x80044AB0`, extent `4` bytes, the single word `blr` at
///   `0x80044AB0`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: slot `166` of `0x80307588` (word at `0x8030781C`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80044ab0() {}

// ---------------------------------------------------------------------------
// 0x80044B70 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80044B70`.
/// - Address: `0x80044B70`, extent `4` bytes, the single word `blr` at
///   `0x80044B70`; the preceding word is zero and the following word is zero.
/// - Table: slot `165` of `0x80307588` (word at `0x80307818`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80044b70() {}

// ---------------------------------------------------------------------------
// 0x80061A60 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80061A60`.
/// - Address: `0x80061A60`, extent `4` bytes, the single word `blr` at
///   `0x80061A60`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: slot `1` of `0x80309868` (word at `0x80309868`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn da_light_base_initialize_state_search_id() {}

// ---------------------------------------------------------------------------
// 0x80061A70 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80061A70`.
/// - Address: `0x80061A70`, extent `4` bytes, the single word `blr` at
///   `0x80061A70`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80309850` (word at `0x80309850`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn da_light_base_finalize_state_search_id() {}

// ---------------------------------------------------------------------------
// 0x80061AD0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80061AD0`.
/// - Address: `0x80061AD0`, extent `4` bytes, the single word `blr` at
///   `0x80061AD0`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: slot `1` of `0x8030983C` (word at `0x8030983C`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80061ad0() {}

// ---------------------------------------------------------------------------
// 0x80061AE0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80061AE0`.
/// - Address: `0x80061AE0`, extent `4` bytes, the single word `blr` at
///   `0x80061AE0`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of `0x8030983C` (word at `0x80309844`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80061ae0() {}

// ---------------------------------------------------------------------------
// 0x80062810 - empty leaf (two pointer tables)
// ---------------------------------------------------------------------------

/// Empty leaf named by two pointer tables; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062810`.
/// - Address: `0x80062810`, extent `4` bytes, the single word `blr` at
///   `0x80062810`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of `0x80309A1C` (word at `0x80309A20`) and a second
///   reference at `0x80309B28`; role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, both pointer words name it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80062810() {}

// ---------------------------------------------------------------------------
// 0x80062820 - empty leaf (two pointer tables)
// ---------------------------------------------------------------------------

/// Empty leaf named by two pointer tables; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062820`.
/// - Address: `0x80062820`, extent `4` bytes, the single word `blr` at
///   `0x80062820`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of `0x80309A1C` (word at `0x80309A24`) and a second
///   reference at `0x80309B2C`; role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, both pointer words name it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80062820() {}

// ---------------------------------------------------------------------------
// 0x80062830 - empty leaf (two pointer tables)
// ---------------------------------------------------------------------------

/// Empty leaf named by two pointer tables; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062830`.
/// - Address: `0x80062830`, extent `4` bytes, the single word `blr` at
///   `0x80062830`; the preceding word is zero and the following word is zero.
/// - Table: slot `5` of `0x80309A1C` (word at `0x80309A2C`) and a second
///   reference at `0x80309B34`; role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, both pointer words name it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80062830() {}

// ---------------------------------------------------------------------------
// 0x80062910 - empty leaf (two pointer tables)
// ---------------------------------------------------------------------------

/// Empty leaf named by two pointer tables; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062910`.
/// - Address: `0x80062910`, extent `4` bytes, the single word `blr` at
///   `0x80062910`; the preceding word is zero and the following word is zero.
/// - Table: slot `8` of `0x80309A1C` (word at `0x80309A38`) and a second
///   reference at `0x80309B40`; role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, both pointer words name it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80062910() {}

// ---------------------------------------------------------------------------
// 0x80063070 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063070`.
/// - Address: `0x80063070`, extent `4` bytes, the single word `blr` at
///   `0x80063070`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: slot `3` of `0x80309D84` (word at `0x80309D8C`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80063070() {}

// ---------------------------------------------------------------------------
// 0x80063080 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063080`.
/// - Address: `0x80063080`, extent `4` bytes, the single word `blr` at
///   `0x80063080`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80309D84` (word at `0x80309D84`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80063080() {}

// ---------------------------------------------------------------------------
// 0x80063620 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063620`.
/// - Address: `0x80063620`, extent `4` bytes, the single word `blr` at
///   `0x80063620`; the preceding word is zero and the following word is zero.
/// - Table: slot `13` of `0x80309CB0` (word at `0x80309CE0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80063620() {}

// ---------------------------------------------------------------------------
// 0x80063740 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063740`.
/// - Address: `0x80063740`, extent `4` bytes, the single word `blr` at
///   `0x80063740`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80309D94` (word at `0x80309D94`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80063740() {}

// ---------------------------------------------------------------------------
// 0x80063750 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063750`.
/// - Address: `0x80063750`, extent `4` bytes, the single word `blr` at
///   `0x80063750`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of `0x80309D94` (word at `0x80309D98`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80063750() {}

// ---------------------------------------------------------------------------
// 0x80063760 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063760`.
/// - Address: `0x80063760`, extent `4` bytes, the single word `blr` at
///   `0x80063760`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of `0x80309D94` (word at `0x80309D9C`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80063760() {}

// ---------------------------------------------------------------------------
// 0x80063BC0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063BC0`.
/// - Address: `0x80063BC0`, extent `4` bytes, the single word `blr` at
///   `0x80063BC0`; the preceding word is zero and the following word is zero.
/// - Table: slot `56` of `0x80309DA8` (word at `0x80309E84`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80063bc0() {}

// ---------------------------------------------------------------------------
// 0x80063BD0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063BD0`.
/// - Address: `0x80063BD0`, extent `4` bytes, the single word `blr` at
///   `0x80063BD0`; the preceding word is zero and the following word is zero.
/// - Table: slot `57` of `0x80309DA8` (word at `0x80309E88`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80063bd0() {}

// ---------------------------------------------------------------------------
// 0x80063BE0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063BE0`.
/// - Address: `0x80063BE0`, extent `4` bytes, the single word `blr` at
///   `0x80063BE0`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80309EAC` (word at `0x80309EAC`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn da_spin_child_base_initialize_state_search_id() {}

// ---------------------------------------------------------------------------
// 0x80063BF0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063BF0`.
/// - Address: `0x80063BF0`, extent `4` bytes, the single word `blr` at
///   `0x80063BF0`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80309E94` (word at `0x80309E94`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn da_spin_child_base_finalize_state_search_id() {}

// ---------------------------------------------------------------------------
// 0x80063C30 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063C30`.
/// - Address: `0x80063C30`, extent `4` bytes, the single word `blr` at
///   `0x80063C30`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80309EC4` (word at `0x80309EC4`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn da_spin_child_base_execute_state_move() {}

//
// Phase 1.5 lane P22: 4-byte `blr` leaves referenced by data pointers.
//
// ---------------------------------------------------------------------------
// 0x80040AF0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80040AF0`.
/// - Address: `0x80040AF0`, extent `4` bytes, the single word `blr` at
///   `0x80040AF0`; the preceding word is zero and the following word is zero.
/// - Table: slot `68` of the function-pointer array at `0x80306A28`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80040af0() {}

// ---------------------------------------------------------------------------
// 0x80040D70 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80040D70`.
/// - Address: `0x80040D70`, extent `4` bytes, the single word `blr` at
///   `0x80040D70`; the preceding word is `blr` and the following word is zero.
/// - Table: slot `70` of the function-pointer array at `0x80306A28`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_80040d70() {}

// ---------------------------------------------------------------------------
// 0x800412B0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800412B0`.
/// - Address: `0x800412B0`, extent `4` bytes, the single word `blr` at
///   `0x800412B0`; the preceding word is zero and the following word is zero.
/// - Table: slot `54` of the function-pointer array at `0x80306A28`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_800412b0() {}

// ---------------------------------------------------------------------------
// 0x800412C0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800412C0`.
/// - Address: `0x800412C0`, extent `4` bytes, the single word `blr` at
///   `0x800412C0`; the preceding word is zero and the following word is zero.
/// - Table: slot `56` of the function-pointer array at `0x80306A28`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_800412c0() {}

// ---------------------------------------------------------------------------
// 0x800412D0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800412D0`.
/// - Address: `0x800412D0`, extent `4` bytes, the single word `blr` at
///   `0x800412D0`; the preceding word is zero and the following word is zero.
/// - Table: slot `55` of the function-pointer array at `0x80306A28`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn noop_800412d0() {}

// ---------------------------------------------------------------------------
// Lane P38 (refslice r04, `0x800636FC..0x80087CB0`): untabled starts that no
// data word names. Eleven verified starts are staged here; the rest of the
// slice are interior returns or bodies too oblique to settle and are recorded
// in `work/phase15/lane-P38.md`.
// ---------------------------------------------------------------------------

/// Empty leaf at the end of a switch case.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x80066214`, extent `4` bytes, ending at the `blr` at `0x80066214`.
/// - Table: none - unreferenced by data; the preceding word is the `b` at
///   `0x80066210` (target `0x80066120`) and the two following words are zero.
/// - Observed: the whole body is `blr` (`0x4E800020`); no argument register is
///   read.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the body is exactly one `blr`, isolated by a branch before it and
/// zero padding after it.
pub unsafe fn noop_80066214() {}

/// Empty leaf after the `0x80066380..0x800663CC` function's epilogue.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800663D0`, extent `4` bytes, ending at the `blr` at `0x800663D0`.
/// - Table: none - unreferenced by data; the preceding word is the `blr` at
///   `0x800663CC` and the three following words are zero.
/// - Observed: the whole body is `blr` (`0x4E800020`); no argument register is
///   read.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the body is exactly one `blr`, isolated by the previous epilogue and
/// zero padding.
pub unsafe fn noop_800663d0() {}

/// Empty leaf skipped by the branch at `0x80068134`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x80068138`, extent `4` bytes, ending at the `blr` at `0x80068138`.
/// - Table: none - unreferenced by data; the preceding word is the `b` at
///   `0x80068134` (target `0x800681F0`) and the following word is zero.
/// - Observed: the whole body is `blr` (`0x4E800020`); no argument register is
///   read.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the body is exactly one `blr`, isolated by a branch before it and
/// zero padding after it.
pub unsafe fn noop_80068138() {}

/// Empty leaf skipped by the branch at `0x800681E4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800681E8`, extent `4` bytes, ending at the `blr` at `0x800681E8`.
/// - Table: none - unreferenced by data; the preceding word is the `b` at
///   `0x800681E4` (target `0x80068230`) and the following word is zero.
/// - Observed: the whole body is `blr` (`0x4E800020`); no argument register is
///   read.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the body is exactly one `blr`, isolated by a branch before it and
/// zero padding after it.
pub unsafe fn noop_800681e8() {}

/// Allocates and initialises four `0x70`-byte objects into the array at
/// `0x80355EF8`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x80069E50`, extent `0xC8` bytes (end `0x80069F18`), ending at
///   the `bclr 20,0`.
/// - Table: none - unreferenced by data; the preceding word is the `blr` at
///   `0x80069E48` and the following word is zero.
/// - Observed: `stwu r1,-0x30`; save `r23..r31`; point `r24` at `0x80355EF8`,
///   `r27/r28` at `0x80079F20`/`0x80079F30`, `r29 = 3`, `r30 = 1`; loop
///   `r23 = 0..4`: `li r3,0x70` + `bl 0x802B9210`; if non-null, load
///   `*(r13-0x51F8)`, take its `+0x5BC` word, `bl 0x80197300(obj,1,word)`,
///   store `0x8031F188` at `+0`, `bl 0x802DC9A0(obj+0x64, 0x80079F20,
///   0x80079F30, 4, 3)`, `bl 0x80275570(obj,0,1)`, store `3`/`1` at
///   `+0x54`/`+0x58` and `0x8031F088` at `+0`; store the (possibly null)
///   object at `0x80355EF8 + r23*4`; after the fourth iteration restore the
///   stack and return.
///
/// # Arguments
/// None; all argument registers are set inside the body before their calls.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates four objects, runs three calls per object and publishes them in
/// the `0x80355EF8` array.
///
/// # Safety
/// `*(r13-0x51F8)` must point at a live manager whose `+0x5BC` word is valid,
/// and the allocator `0x802B9210` must be able to return or fail gracefully.
///
/// # Confidence
/// medium - the loop bound, allocation size, every store offset and all four
/// call targets are literal; the object roles are inferred from the vtable
/// stores and the fixed `3`/`1` fields.
pub unsafe fn create_four_objects_80069e50() {
    let mut slot = 0x8035_5EF8usize;
    for _ in 0..4 {
        let obj = platform::call1(0x802B_9210, 0x70);
        let obj_view = Obj80069E50::at(obj as usize);
        if obj != 0 {
            let manager = read_u32(crate::boot::entry::SDA1_BASE - 0x51F8) as usize;
            let manager_view = Obj80069E50Manager::at(manager);
            platform::call3(0x8019_7300, obj, 1, manager_view.unk_5bc());
            obj_view.set_unk_0(0x8030_F188);
            platform::call5(
                0x802D_C9A0,
                obj + 0x64,
                0x8006_9F20,
                0x8006_9F30,
                4,
                3,
            );
            platform::call3(0x8027_5570, obj, 0, 1);
            obj_view.set_unk_54(3);
            obj_view.set_unk_58(1);
            obj_view.set_unk_0(0x8030_F088);
        }
        write_u32(slot, obj);
        slot += 4;
    }
}

/// Fills two scale factors from a source point and the current screen size.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8006A570`, extent `0x64` bytes (end `0x8006A5D8`), ending at
///   the `bclr 20,0`.
/// - Table: none - unreferenced by data; the two preceding words are zero and
///   the following word is zero.
/// - Observed: `stwu r1,-0x20` (no `mflr`, no `mtspr lr`); `f5 = 2.0f`
///   (`lfs r2-0x7480`); `r5 = *(r13-0x5200)`; `r6 = *(r5)`; reads `u16` at
///   `r6+6` and `r6+4` through the `0x43300000` / `2^52` double bias; reads
///   `f32` at `r4+4` and `r4+0`; `f2 = (2*f4)/(u16 at r6+6)` stored at
///   `r3+4`; `f0 = (2*f0)/(u16 at r6+4)` stored at `r3+0`; `addi r1,r1,0x20`;
///   `bclr`.
///
/// # Arguments
/// * `out` - destination for the two `f32` results (`r3`); the first is written
///   at `+0`, the second at `+4`.
/// * `src` - two `f32` inputs read at `+0` and `+4` (`r4`).
///
/// # Returns
/// Nothing; the results are written through `out`.
///
/// # Safety
/// `out` must point at two writable floats, `src` at two readable floats, and
/// the global at `0x8042A480` must name a record with readable `u16`s at
/// `+4`/`+6`.
///
/// # Confidence
/// medium - every load, the `2.0f` factor, the `2^52` bias and both stores are
/// literal; the meaning of the `+4`/`+6` halfwords is inferred from their use
/// as the second and first denominators.
pub unsafe fn normalize_xy_to_dims_8006a570(out: u32, src: u32) {
    let out_view = Obj8006a570Out::at(out as usize);
    let src_view = Obj8006a570Src::at(src as usize);
    let dims = read_u32(crate::boot::entry::SDA1_BASE - 0x5200) as usize;
    let dims_view = Obj8006A570::at(platform::read_u32(dims) as usize);
    let width = dims_view.unk_4() as f32;
    let height = dims_view.unk_6() as f32;
    let x = src_view.unk_0();
    let y = src_view.unk_4();
    // `fmuls` (single) by the `2.0f` loaded from `r2-0x7480`, then `fdivs`.
    let two_x = platform::fmuls(2.0, x as f64) as f32;
    let two_y = platform::fmuls(2.0, y as f64) as f32;
    out_view.set_unk_4(two_y / height);
    out_view.set_unk_0(two_x / width);
}

/// Empty leaf surrounded by zero words.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8006C680`, extent `4` bytes, ending at the `blr` at `0x8006C680`.
/// - Table: none - unreferenced by data; the preceding word is zero and the
///   three following words are zero.
/// - Observed: the whole body is `blr` (`0x4E800020`); no argument register is
///   read.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the body is exactly one `blr`, isolated by zero words on both sides.
pub unsafe fn noop_8006c680() {}

/// Empty leaf skipped by the tail branch at `0x8006FA90`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8006FA94`, extent `4` bytes, ending at the `blr` at `0x8006FA94`.
/// - Table: none - unreferenced by data; the preceding word is the `b` at
///   `0x8006FA90` (target `0x8006FAA0`) and the two following words are zero.
/// - Observed: the whole body is `blr` (`0x4E800020`); no argument register is
///   read.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the body is exactly one `blr`, isolated by a branch before it and
/// zero padding after it.
pub unsafe fn noop_8006fa94() {}

/// Empty leaf surrounded by zero words.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x80077390`, extent `4` bytes, ending at the `blr` at `0x80077390`.
/// - Table: none - unreferenced by data; the preceding word is zero and the
///   three following words are zero.
/// - Observed: the whole body is `blr` (`0x4E800020`); no argument register is
///   read.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the body is exactly one `blr`, isolated by zero words on both sides.
pub unsafe fn noop_80077390() {}

/// Empty leaf skipped by the branch at `0x800782F4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800782F8`, extent `4` bytes, ending at the `blr` at `0x800782F8`.
/// - Table: none - unreferenced by data; the preceding word is the `b` at
///   `0x800782F4` (target `0x80077860`) and the following word is zero.
/// - Observed: the whole body is `blr` (`0x4E800020`); no argument register is
///   read.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the body is exactly one `blr`, isolated by a branch before it and
/// zero padding after it.
pub unsafe fn noop_800782f8() {}

/// Empty leaf surrounded by zero words.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8007F800`, extent `4` bytes, ending at the `blr` at `0x8007F800`.
/// - Table: none - unreferenced by data; the preceding word is zero and the
///   three following words are zero.
/// - Observed: the whole body is `blr` (`0x4E800020`); no argument register is
///   read.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the body is exactly one `blr`, isolated by zero words on both sides.
pub unsafe fn noop_8007f800() {}

/// Empty leaf skipped by the branch at `0x8007F99C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8007F9A0`, extent `4` bytes, ending at the `blr` at `0x8007F9A0`.
/// - Table: none - unreferenced by data; the preceding word is the `b` at
///   `0x8007F99C` (target `0x8007F8A0`) and the three following words are zero.
/// - Observed: the whole body is `blr` (`0x4E800020`); no argument register is
///   read.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the body is exactly one `blr`, isolated by a branch before it and
/// zero padding after it.
pub unsafe fn noop_8007f9a0() {}

// ---------------------------------------------------------------------------
// Unreferenced `.text` starts (slice `r02`, no data pointer names them)
// ---------------------------------------------------------------------------

/// Latches a contact-fall state and spawns one of two `0x80078410` effects.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80043820`.
/// - Address: `0x80043820`, extent `396` bytes, ending at the `bclr 20,0` at
///   `0x800439A8`.
/// - Table: none - no data pointer names this start; it was found by
///   `scan-text.mjs` as a prologue-shaped `.text` entry.
/// - Observed: `f30 = f1`, `f31 = f2`; `bl 0x80075270(terrain,f1,
///   *(f32)(this+0xB0))`; the result is `3` and `*(f32)(cam+0x3C) -
///   *(f32)(cam+0x44) <= 0` and `*(f32)(this+0xEC) < 0` arms the state; with
///   `+0x3D0 == 0` it builds `(f1,0,6500)`, a `(1,1,1)` vector and
///   `bl 0x800929F0(manager,pos,(terrain<<16)|4,-1,dir)`, then
///   `bl 0x80078410(manager2, f2 <= 48 ? 16 : 14, pos.x, pos.y)` and sets
///   `+0x3D0 = 1`; the opposite state clears `+0x3D0`.
///
/// # Arguments
/// * `this` - actor whose `+0x38F` terrain, `+0xEC` timer and `+0x3D0` latch
///   are used.
/// * `f1` - X coordinate of the effect (also the first `0x80075270` argument).
/// * `f2` - selects effect variant `16` (`<= 48`) or `14`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be live and the camera/manager globals at `0x80429E00`,
/// `0x80429EE8` and `0x80429DD0` must be current.
///
/// # Confidence
/// medium - the two globals, constants and branch polarity are literal; the
/// effect ids and the `+0x3D0` latch role are inferred.
pub unsafe fn update_water_splash_latch_80043820(this: usize, f1: f32, f2: f32) {
    let obj80043820 = Obj80043820::at(this);
    let terrain = obj80043820.terrain() as u32;
    // r4 is an out slot the probe may overwrite (0x80075344); r2-0x78D0 seeds it.
    let mut level = crate::platform::GuestLocal::new(platform::read_f32(0x8042_B7B0));
    let probe = crate::platform::guest_fn!(0x8007_5270, fn(u32, u32, f32, f32) -> u32)(
        terrain,
        level.as_mut_ptr() as u32,
        f1,
        obj80043820.unk_b0(),
    );
    let camera = platform::read_u32(0x8042_9E00) as usize;
    let camera_view = Obj80043820Camera::at(camera);
    let near = camera_view.unk_3c() - camera_view.unk_44();
    let active = probe == 3
        && near <= *level
        && obj80043820.unk_ec() < 0.0f32;
    let state = obj80043820.unk_3d0();
    if state == 0 && active {
        let flags = (obj80043820.terrain() as u32) << 16 | 4;
        let pos = crate::platform::GuestLocal::new([f1, 0.0f32, 6500.0f32]);
        let dir = crate::platform::GuestLocal::new([1.0f32; 3]);
        platform::call5(
            0x8009_29F0,
            platform::read_u32(0x8042_9EE8),
            pos.as_mut_ptr() as u32,
            flags,
            0xFFFF_FFFF,
            dir.as_mut_ptr() as u32,
        );
        let variant = if f2 <= 48.0f32 { 16 } else { 14 };
        crate::platform::guest_fn!(0x8007_8410, fn(u32, u32, f32, f32))(
            platform::read_u32(0x8042_9DD0),
            variant,
            pos[0],
            pos[1],
        );
        obj80043820.set_unk_3d0(1);
    } else if state != 0 && !active {
        obj80043820.set_unk_3d0(0);
    }
}

/// Inserts a value at the head of the `+0x442` byte list, compacted to six
/// entries.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80043F10`.
/// - Address: `0x80043F10`, extent `424` bytes, ending at the `bclr 20,0` at
///   `0x800440B4`.
/// - Table: none - no data pointer names this start.
/// - Observed: `bl 0x80043EB0(this,value)`; scans `*(i8)(this+0x442..0x449)` for the
///   first `-1` and takes the index, or `8` when all are used; an index above
///   `6` is capped at `6`; the bytes `[0..index]` are shifted to `[1..index+1]`
///   (unrolled by eight) and `*(u8)(this+0x442)` receives `r4`.
///
/// # Arguments
/// * `this` - actor owning the eight-byte list at `+0x442`.
/// * `value` - byte inserted at the head (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this + 0x442` must have room for the shifted entries the original writes.
///
/// # Confidence
/// medium - the search, the `6` clamp and the unrolled shift are literal; the
/// list's meaning is inferred.
pub unsafe fn push_byte_list_head_80043f10(this: usize, value: u32) {
    let da_lift_remocon_main = DaLiftRemoconMain::at(this);
    platform::call2(0x8004_3EB0, this as u32, value);
    let mut index = 0usize;
    while index < 8 && DaLiftRemoconMain::at(this).unk_442_by_1(index) as i8 != -1 {
        index += 1;
    }
    if index > 6 {
        index = 6;
    }
    let mut i = index as i32;
    while i >= 0 {
        let byte = platform::read_u8(this + 0x442 + i as usize);
        platform::write_u8(this + 0x443 + i as usize, byte);
        i -= 1;
    }
    da_lift_remocon_main.set_unk_442(value as u8);
}

// ---------------------------------------------------------------------------
// 0x80045F40 - construct the +0x3E0 sub-object and stamp the handler slots
// ---------------------------------------------------------------------------

/// Builds the `+0x3E0` sub-object from two float pairs, registers three
/// handler functions and stamps the `+0x42C..+0x434` words plus `+0x4B0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80045F40`.
/// - Address: `0x80045F40`, extent `180` bytes, ending at the `bclr 20,0` at
///   `0x80045FF0`.
/// - Table: none - no data word in `main.dol` or the four REL images names
///   this address (found by `work/phase15/scan-text.mjs`).
/// - Observed: `lfs` reads `[r4]`/`[r4+4]` and `[r5]`/`[r5+4]`; the four
///   singles are stored at `r1+0x18..0x1C` (the `r4` pair) and
///   `r1+0x10..0x14` (the `r5` pair); `r1+8` and `r1+0xC` are zeroed;
///   `0x8007FAD0` is called with `(r3 = this+0x3E0, r4 = this,
///   r5 = r1+0x18, r6 = r1+0x10, r7 = 0x80045D20, r8 = 0x80045D80,
///   r9 = 0x80045DE0, r10 = 3)` and reads its two stack words as zero; the
///   three handler words `0x80045E70`, `0x80045E90`, `0x80045EB0` are then
///   stored at `+0x42C`, `+0x430`, `+0x434` and `0x39` at `+0x4B0`.
///
/// # Arguments
/// * `this` - object being initialised (r3).
/// * `pair_a` - pointer to two `f32` values for the first point (r4).
/// * `pair_b` - pointer to two `f32` values for the second point (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every load, stack store, call argument and post-call store is
/// literal; the pair order comes from the registers, not a name table.
pub unsafe fn init_bg_ctr_80045f40(this: u32, pair_a: u32, pair_b: u32) {
    let pair_a_view = Obj80045f40::at(pair_a as usize);
    let pair_b_view = Obj80045f40PairB::at(pair_b as usize);
    let obj80045f40_this = Obj80045f40This::at(this as usize);
    let first = GuestLocal::at_frame(
        0x18,
        [
            pair_a_view.unk_0(),
            pair_a_view.unk_4(),
        ],
    );
    let second = GuestLocal::at_frame(
        0x10,
        [
            pair_b_view.unk_0(),
            pair_b_view.unk_4(),
        ],
    );
    crate::stage::bg_ctr::d_bg_ctr_set_vec2(
        this.wrapping_add(0x3E0),
        this,
        first.as_ptr() as usize,
        second.as_ptr() as usize,
        0x8004_5D20,
        0x8004_5D80,
        0x8004_5DE0,
        3,
        0,
        0,
    );
    obj80045f40_this.set_unk_42c(0x8004_5E70);
    obj80045f40_this.set_unk_430(0x8004_5E90);
    obj80045f40_this.set_unk_434(0x8004_5EB0);
    obj80045f40_this.set_unk_4b0(0x0038_0001);
}

// ---------------------------------------------------------------------------
// 0x80052EF0 - virtual sub-object hand-off and mode dispatch
// ---------------------------------------------------------------------------

/// Runs the `this+0x1418` sub-object's virtual slot `+0x28`, checks a second
/// virtual through the returned object, then applies `arg6`'s mode: store
/// `arg5`, initialise one of two states and optionally call virtual slot
/// `+0x294`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80052EF0`.
/// - Address: `0x80052EF0`, extent `236` bytes, ending at the `bclr 20,0` at
///   `0x80052FD8`.
/// - Table: none - no data word in `main.dol` or the four REL images names
///   this address (found by `work/phase15/scan-text.mjs`).
/// - Observed: `bl 0x802DCD74` saves r27..r31; `r12 = [this+0x1418]`,
///   `r12 = [r12+0x28]`, `bcctr` with `r3 = this+0x1418` and `r4`/`r5`/`r6`
///   preserved; `r12 = [result]`, slot `+0x10` called with
///   `r4 = 0x80354B6C`; a non-zero result returns; otherwise
///   `r5 = r4 | ((r6 & 0xFF) << 8)` calls `0x8004E290(this,0x80354B6C,r5)`;
///   `arg5` is stored at `+0x145C`; `arg6 == 3` calls
///   `0x80057E70(this,0xC4,0)`; `arg6 == 1` clears the `+0x1460` byte,
///   calls `0x80056CF0(this,0x3C)`, and a zero result calls virtual slot
///   `+0x294` of the actor vtable at `this+0x60` with
///   `(this,0x8035431C,0)`; `bl 0x802DCDC0` restores r27..r31.
///
/// # Arguments
/// * `this` - object being updated (r3).
/// * `arg4` - word forwarded to both virtual calls and ORed into `r5` (r4).
/// * `arg5` - word stored at `+0x145C` (r5).
/// * `arg6` - mode selector `1`/`3`; its low byte is shifted into `r5` (r6).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every branch, store and call target is literal; the second
/// virtual call is passed only `r3`/`r4` because the original leaves `r5` as
/// the first call left it, and the `arg4`/`arg5`/`arg6` roles are inferred
/// from their uses.
pub unsafe fn change_player_demo_state_with_mode_80052ef0(this: u32, arg4: u32, arg5: u32, arg6: u32) {
    let da_pl_base = DaPlBase::at(this as usize);
    let sub = this.wrapping_add(0x1418);
    let vtable = read_u32(sub as usize);
    let method = read_u32(vtable as usize + 0x28);
    let object = platform::call4(method as usize, sub, arg4, arg5, arg6);
    let second = read_u32(object as usize);
    let second_view = Obj80052EF0Second::at(second as usize);
    let second_method = second_view.unk_10();
    if platform::call2(second_method as usize, object, 0x8035_4B6C) == 0 {
        let combined = arg4 | ((arg6 & 0xFF) << 8);
        platform::call3(0x8004_E290, this, 0x8035_4B6C, combined);
        da_pl_base.set_unk_145c(arg5);
        if arg6 == 3 {
            platform::call3(0x8005_7E70, this, 0xC4, 0);
        } else if arg6 == 1 {
            da_pl_base.set_unk_1460(0);
            if platform::call2(0x8005_6CF0, this, 0x3C) == 0 {
                let actor_vtable = da_pl_base.unk_60();
                let method = read_u32(actor_vtable as usize + vslot::DA_PL_BASE_CHANGE_STATE);
                platform::call3(method as usize, this, 0x8035_431C, 0);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80049260 - empty leaf (unreferenced; 16-byte slot after a tail branch)
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80049260`.
/// - Address: `0x80049260`, extent `4` bytes, the single word `blr` at
///   `0x80049260`; the preceding word is the tail `b` at `0x8004925C` and
///   the following twelve bytes are zero.
/// - Table: none - no data word in `main.dol` or the four REL images names
///   this address (found by `work/phase15/scan-text.mjs`).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register. The address is 16-byte aligned like every other
///   function start in this range, and the previous function ends with the
///   unconditional `b` at `0x8004925C`.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the 4-byte body and the 16-byte slot are literal; the body has no
/// data pointer or branch reference, so it is read as an unreferenced empty
/// function rather than padding because padding in this image is zero.
pub unsafe fn noop_80049260() {}

// ---------------------------------------------------------------------------
// 0x8005B5B0 - empty leaf (unreferenced; 16-byte slot after a tail branch)
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8005B5B0`.
/// - Address: `0x8005B5B0`, extent `4` bytes, the single word `blr` at
///   `0x8005B5B0`; the preceding word is the tail `b` at `0x8005B5AC` and
///   the following twelve bytes are zero.
/// - Table: none - no data word in `main.dol` or the four REL images names
///   this address (found by `work/phase15/scan-text.mjs`).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register. The address is 16-byte aligned, the next function
///   starts at `0x8005B5C0`, and the `b` at `0x8005B5AC` leaves the slot
///   unreachable by fallthrough.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the 4-byte body and the 16-byte slot are literal; no reference
/// names it, so the empty-function reading rests on the non-zero slot.
pub unsafe fn noop_8005b5b0() {}

// ---------------------------------------------------------------------------
// 0x8005B830 - empty leaf (unreferenced; 16-byte slot after a tail branch)
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8005B830`.
/// - Address: `0x8005B830`, extent `4` bytes, the single word `blr` at
///   `0x8005B830`; the preceding word is the tail `b` at `0x8005B82C` and
///   the following twelve bytes are zero.
/// - Table: none - no data word in `main.dol` or the four REL images names
///   this address (found by `work/phase15/scan-text.mjs`).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register. The address is 16-byte aligned, the next function
///   starts at `0x8005B840`, and the `b` at `0x8005B82C` leaves the slot
///   unreachable by fallthrough.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the 4-byte body and the 16-byte slot are literal; no reference
/// names it, so the empty-function reading rests on the non-zero slot.
pub unsafe fn noop_8005b830() {}

// ---------------------------------------------------------------------------
// 0x80060740 - empty leaf (unreferenced; 16-byte slot after a tail branch)
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80060740`.
/// - Address: `0x80060740`, extent `4` bytes, the single word `blr` at
///   `0x80060740`; the preceding word is the tail `b` at `0x8006073C` and
///   the following twelve bytes are zero.
/// - Table: none - no data word in `main.dol` or the four REL images names
///   this address (found by `work/phase15/scan-text.mjs`).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register. The address is 16-byte aligned, the next function
///   starts at `0x80060750`, and the `b` at `0x8006073C` leaves the slot
///   unreachable by fallthrough.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the 4-byte body and the 16-byte slot are literal; no reference
/// names it, so the empty-function reading rests on the non-zero slot.
pub unsafe fn noop_80060740() {}

// ---------------------------------------------------------------------------
// 0x80060850 - empty leaf (unreferenced; 16-byte slot after a tail branch)
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80060850`.
/// - Address: `0x80060850`, extent `4` bytes, the single word `blr` at
///   `0x80060850`; the preceding word is the tail `b` at `0x8006084C` and
///   the following twelve bytes are zero.
/// - Table: none - no data word in `main.dol` or the four REL images names
///   this address (found by `work/phase15/scan-text.mjs`).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register. The address is 16-byte aligned, the next function
///   starts at `0x80060860`, and the `b` at `0x8006084C` leaves the slot
///   unreachable by fallthrough.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the 4-byte body and the 16-byte slot are literal; no reference
/// names it, so the empty-function reading rests on the non-zero slot.
pub unsafe fn noop_80060850() {}

// ===========================================================================
// Lane P60 (`work/phase15/u2/u01.tsv`) - chain walkers, a transform body, a
// member forwarder and a deleting destructor
// ===========================================================================
//
// The remaining data-referenced standard-prologue starts of the Phase 1.5
// pool above `0x80040000`. Every address is preceded by a zero word and
// starts with `stwu r1`; extents run to the body's own `bclr 20,0`. Shape
// twins left unclaimed are listed in `work/phase15/lane-P60.md`.

// ---------------------------------------------------------------------------
// 0x80040640 - five-link `+0x30` chain walker, recursion target 0x80040720
// ---------------------------------------------------------------------------

/// Probes five `+0x30` children through their virtual `+0x0C`, then finishes
/// through `0x80040720` and `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80040640`.
/// - Address: `0x80040640`, extent `216` bytes, ending at the `bclr 20,0` at
///   `0x80040718`; one zero word follows.
/// - Table: slot `7` of `0x80306998` (word at `0x803069B4`), role unknown.
/// - Observed: five unrolled `lwz r3,0x30(r31)` / vtable `+0x0C` probes; a
///   non-zero result branches to the epilogue with the parent in `r31`; after
///   the fifth zero `bl 0x80040720`, `mr r31,r3`, then the common
///   `0x8015F930(r31)` tail returning its `r3`.
///
/// # Arguments
/// * `this` - head of the chain (`r3`); each node stores the next at `+0x30`.
///
/// # Returns
/// The word at `+0x08` of the node `0x8015F930` receives.
///
/// # Safety
/// Every node reached must be live and expose a readable vtable with a
/// callable `+0x0C` slot; the chain must terminate.
///
/// # Confidence
/// high - the five probes, the `0x80040720` call and the `0x8015F930` tail are
/// literal; the slot meanings are inferred.
pub unsafe fn walk_child_chain_80040640(this: usize) -> u32 {
    let mut parent = this;
    for step in 0..5 {
        let child = Obj80041920::at(parent).child() as usize;
        if crate::game::bases::vmethod0(child, 0x0C) != 0 {
            return platform::call1(0x8015_F930, parent as u32);
        }
        if step != 4 {
            parent = Obj80041920::at(parent).child() as usize;
        }
    }
    let child = Obj80041920::at(parent).child() as usize;
    let found = platform::call1(0x8004_0720, child as u32) as usize;
    platform::call1(0x8015_F930, found as u32)
}

// ---------------------------------------------------------------------------
// 0x800447C0 - position normalise, 1.0 vector build and effect update
// ---------------------------------------------------------------------------

/// Normalises the `+0x7C` matrix position, builds a `(1,1,1)` vector and runs
/// the `+0x3C8` effect.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800447C0`.
/// - Address: `0x800447C0`, extent `128` bytes, ending at the `bclr 20,0` at
///   `0x80044840`; three zero words follow.
/// - Table: slot `9` of `0x803074B0` (word at `0x803074D4`), role unknown.
/// - Observed: `lfs f1/f2/f3` from `this+0xAC/B0/B4`;
///   `bl 0x801C0BD0(this+0x7C, f1, f2, f3)`; `lfs f1` of `1.0` at
///   `0x8042B800`; `bl 0x801C0C60(r1+8, 1.0, 1.0, 1.0)`;
///   `bl 0x801C0540(this+0x7C, r1+8, this+0x7C)`;
///   `bl 0x8016A170(this+0x3C8, this+0x7C)`; virtual `+0x14` of `this+0x3C8`;
///   the epilogue returns `1`.
///
/// # Arguments
/// * `this` - actor whose `+0x7C` matrix/position and `+0x3C8` effect are used.
///
/// # Returns
/// `1`.
///
/// # Safety
/// `this` must be live, the `+0x7C` block must be a position the callees
/// accept, and `this+0x3C8` must carry a valid vtable with slot `+0x14`.
///
/// # Confidence
/// medium - every call, offset and the `1.0` constant are literal; the roles
/// of the `+0x7C`/`+0x3C8` sub-objects are inferred.
pub unsafe fn update_local_matrix_800447c0(this: usize) -> u32 {
    let obj80044760 = Obj80044760::at(this);
    let x = obj80044760.unk_ac();
    let y = obj80044760.unk_b0();
    let z = obj80044760.unk_b4();
    crate::platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32))(
        (this + 0x7C) as u32,
        x,
        y,
        z,
    );
    let mut local = GuestLocal::new([0u32; 8]);
    crate::platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32))(
        local.as_mut_ptr() as u32,
        1.0f32,
        1.0f32,
        1.0f32,
    );
    platform::call3(
        0x801C_0540,
        (this + 0x7C) as u32,
        local.as_mut_ptr() as u32,
        (this + 0x7C) as u32,
    );
    platform::call2(0x8016_A170, (this + 0x3C8) as u32, (this + 0x7C) as u32);
    crate::game::bases::vmethod0(this + 0x3C8, 0x14);
    1
}

// ---------------------------------------------------------------------------
// 0x80044F10 - five-link `+0x30` chain walker, recursion target 0x80044FF0
// ---------------------------------------------------------------------------

/// Probes five `+0x30` children through their virtual `+0x0C`, then finishes
/// through `0x80044FF0` and `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80044F10`.
/// - Address: `0x80044F10`, extent `216` bytes, ending at the `bclr 20,0` at
///   `0x80044FE8`; one zero word follows.
/// - Table: slot `7` of `0x803078B0` (word at `0x803078CC`), role unknown.
/// - Observed: five unrolled `lwz r3,0x30(r31)` / vtable `+0x0C` probes;
///   after the fifth zero `bl 0x80044FF0`, `mr r31,r3`, then the common
///   `0x8015F930` tail; identical to [`walk_child_chain_80040640`] apart from the recursion
///   target.
///
/// # Arguments
/// * `this` - head of the chain (`r3`).
///
/// # Returns
/// The word at `+0x08` of the node `0x8015F930` receives.
///
/// # Safety
/// Same chain contract as [`walk_child_chain_80040640`].
///
/// # Confidence
/// high - same shape as [`walk_child_chain_80040640`] with only the helper address changed.
pub unsafe fn walk_child_chain_80044f10(this: usize) -> u32 {
    let mut parent = this;
    for step in 0..5 {
        let child = Obj80041920::at(parent).child() as usize;
        if crate::game::bases::vmethod0(child, 0x0C) != 0 {
            return platform::call1(0x8015_F930, parent as u32);
        }
        if step != 4 {
            parent = Obj80041920::at(parent).child() as usize;
        }
    }
    let child = Obj80041920::at(parent).child() as usize;
    let found = platform::call1(0x8004_4FF0, child as u32) as usize;
    platform::call1(0x8015_F930, found as u32)
}

// ---------------------------------------------------------------------------
// 0x80045160 - member forwarder at interface + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `interface + 0x0C`, passing `object`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80045160`.
/// - Address: `0x80045160`, extent `44` bytes, ending at the `bclr 20,0` at
///   `0x8004518C`; the `+0x18` and `+0x24` siblings follow immediately.
/// - Table: slots `8` and `21` of `0x803078B0` (words at `0x803078D0` and
///   `0x80307904`), role unknown.
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,12`;
///   `bl 0x802DCBFC`; nop; epilogue; identical to
///   [`crate::subsystems::r80014_80040::call_interface_slot_c_80027260`].
///
/// # Arguments
/// * `interface` - object whose `+0x0C` descriptor selects the member (`r3`).
/// * `object` - receiver forwarded as the call's `this` (`r4`).
///
/// # Returns
/// Whatever the selected member returns in `r3`.
///
/// # Safety
/// `interface` must expose a live descriptor at `+0x0C` and `object` the
/// vtable the dispatcher walks.
///
/// # Confidence
/// high - the argument shuffle, descriptor offset and dispatcher address are
/// literal.
pub unsafe fn call_interface_slot_c_80045160(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x0C)
}

// ---------------------------------------------------------------------------
// 0x80045650 - deleting destructor through 0x8007F810
// ---------------------------------------------------------------------------

/// Tears the object down through `0x8007F810`, three `0x802DCA98` blocks and
/// `0x80069060`, then optionally frees it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80045650`.
/// - Address: `0x80045650`, extent `184` bytes, ending at the `bclr 20,0` at
///   `0x80045708`; three zero words follow.
/// - Table: slot `15` of `0x80307A7C` (word at `0x80307AB8`), role unknown.
/// - Observed: null guard on `r3`; `bl 0x8007F810(this+0x4E4, -1)`; three
///   `bl 0x802DCA98(this+0x48C|0x434|0x3B4, 0x801676A0|0x80166A70|0x80169D20,
///   0x2C|0x2C|0x40, 2)`; `bl 0x80069060(this+0x394, -1)`;
///   `bl 0x800642B0(this, 0)`; `cmpi` on `r31` then `bc 4,1` skips the free
///   for `r31 <= 0`; `bl 0x80162920(this)`; epilogue returns `this`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null.
/// * `free_it` - `r4`; only a positive value releases the allocation.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be a live object with constructed `+0x394`, `+0x3B4`,
/// `+0x434`, `+0x48C` and `+0x4E4` members.
///
/// # Confidence
/// medium - the null gate, four block calls, the base teardown and the signed
/// release test are literal; the member roles are inferred from the shape.
pub unsafe fn destroy_object_80045650(this: usize, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8007_F810, (this + 0x4E4) as u32, 0xFFFF_FFFF);
        platform::call4(
            0x802D_CA98,
            (this + 0x48C) as u32,
            0x8016_76A0,
            0x2C,
            2,
        );
        platform::call4(
            0x802D_CA98,
            (this + 0x434) as u32,
            0x8016_6A70,
            0x2C,
            2,
        );
        platform::call4(
            0x802D_CA98,
            (this + 0x3B4) as u32,
            0x8016_9D20,
            0x40,
            2,
        );
        platform::call2(0x8006_9060, (this + 0x394) as u32, 0xFFFF_FFFF);
        platform::call2(0x8006_42B0, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this as u32
}

// ---------------------------------------------------------------------------
// Lane P61 (slice u02): twelve untabled standard-prologue starts referenced by
// data pointer tables (three more are in `r80080_800c0.rs`). Every entry was
// re-read from `work/dol/main.elf`: the
// first word is `stwu r1`, and the word before it is either zero or the `bctrl`
// of a noreturn virtual thunk. Extents were measured by recursive descent to
// the function's own `bclr 20,0`, following conditional branches and treating
// `bcctrl` as a call. No ledger row, `generated.rs` adapter or `#[no_mangle]`
// name was added.
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` links while each child's vtable slot `+0x0C` tests
/// zero, then hands the fifth child to `tail` and returns `0x8015F930` of that
/// result.
///
/// # Safety
/// Every node reached must be live and expose a callable `+0x0C` slot; `tail`
/// must be the probe's companion constructor.
unsafe fn lane_p61_chain_tail(this: u32, tail: usize) -> u32 {
    let mut node = this as usize;
    for _ in 0..5 {
        let child = Obj80041920::at(node).child() as usize;
        if crate::game::bases::vmethod0(child, 0x0C) != 0 {
            return platform::call1(0x8015_F930, node as u32);
        }
        // 0x8005B180, 0x80061E40: `+0x30` is loaded again after the probe.
        node = Obj80041920::at(node).child() as usize;
    }
    // 0x8005B204, 0x80061EC4: the tail gets the fifth child, the last one tested.
    let result = platform::call1(tail, node as u32) as usize;
    platform::call1(0x8015_F930, result as u32)
}

/// Rebuilds the two model matrices of a fireball actor and publishes the
/// default effect transform the first time it runs.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80045B50`.
/// - Address: `0x80045B50`, extent `0x178` bytes (end `0x80045CC8`), ending at
///   the `bclr 20,0` at `0x80045CC4`.
/// - Table: slot `8` of `0x80307A7C` (word at `0x80307A9C`), role unknown.
/// - Observed: reads `+0x5C8` (a scale), a signed halfword at `+0x104`, and
///   the position `+0xAC/+0xB0/+0xB4`; builds the `+0x7C` matrix through
///   `0x801C0BD0`, rotates it with `0x8016EEF0`, builds a Y-scaled matrix from
///   the SDA2 floats at `0x8042B82C`/`0x8042B830`, concatenates it with
///   `0x801C0540`, attaches the `+0x3F4` node through `0x8016A170`/`0x8016A150`
///   and calls its vtable `+0x14`; repeats for the `+0x3B4` node, but with the
///   raw scale on Y and the global `0x80354200` triple as the attached source;
///   finally initialises `0x80354200..0x80354208` (and the `r13-0x5A00` guard
///   byte) to `0x8042B824` and returns `1`.
///
/// # Arguments
/// * `this` - the fireball actor (`r3`).
///
/// # Returns
/// The literal `1`.
///
/// # Side effects
/// Writes both matrices under `this`, two layout nodes, and the shared
/// `0x80354200` triple on the first call.
///
/// # Safety
/// `this` must be a live actor with a constructed model at `+0x3B4`/`+0x3F4`.
///
/// # Confidence
/// medium - every call, offset and constant is literal; the node roles are
/// inferred from `0x8016A170`/`0x8016A150`, and the second block only differs
/// from the first by the omitted `0x8042B830` factor.
pub unsafe fn update_twin_local_matrices_80045b50(this: usize) -> u32 {
    let obj80044760 = Obj80044760::at(this);
    let matrix = this + 0x7C;
    let rate = read_f32(0x8042_B82C);
    let y_base = read_f32(0x8042_B830);
    let scale = obj80044760.unk_5c8();
    let translate = crate::platform::guest_fn!(0x801C_0BD0, fn(f32, f32, f32, u32) -> u32);
    let angle = GuestLocal::new([obj80044760.unk_104()]);
    translate(
        obj80044760.unk_ac(),
        obj80044760.unk_b0(),
        obj80044760.unk_b4(),
        matrix as u32,
    );
    platform::call2(0x8016_EEF0, matrix as u32, angle.as_ptr() as u32);
    let scale_matrix = GuestLocal::new([0u32; 12]);
    translate(
        rate,
        y_base * scale,
        rate,
        scale_matrix.as_mut_ptr() as u32,
    );
    platform::call3(
        0x801C_0540,
        matrix as u32,
        scale_matrix.as_ptr() as u32,
        matrix as u32,
    );
    let upper = this + 0x3F4;
    platform::call2(0x8016_A170, upper as u32, matrix as u32);
    platform::call2(0x8016_A150, upper as u32, (this + 0xDC) as u32);
    crate::game::bases::vmethod0(upper, 0x14);

    let angle2 = GuestLocal::new([obj80044760.unk_104()]);
    translate(
        obj80044760.unk_ac(),
        obj80044760.unk_b0(),
        obj80044760.unk_b4(),
        matrix as u32,
    );
    platform::call2(0x8016_EEF0, matrix as u32, angle2.as_ptr() as u32);
    let scale_matrix2 = GuestLocal::new([0u32; 12]);
    translate(rate, scale, rate, scale_matrix2.as_mut_ptr() as u32);
    platform::call3(
        0x801C_0540,
        matrix as u32,
        scale_matrix2.as_ptr() as u32,
        matrix as u32,
    );
    let lower = this + 0x3B4;
    platform::call2(0x8016_A170, lower as u32, matrix as u32);
    if read_u8(0x8042_9C80) == 0 {
        let zero = read_f32(0x8042_B824);
        write_f32(0x8035_4200, zero);
        write_f32(0x8035_4204, zero);
        write_f32(0x8035_4208, zero);
        write_u8(0x8042_9C80, 1);
    }
    platform::call2(0x8016_A150, lower as u32, 0x8035_4200);
    crate::game::bases::vmethod0(lower, 0x14);
    1
}

/// Forwards the `+0x24` interface method through the `0x802DCBFC` dispatcher.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80059230`.
/// - Address: `0x80059230`, extent `0x30` bytes (end `0x80059260`), ending at
///   the `bclr 20,0` at `0x8005925C`.
/// - Table: slot `10` of `0x803095A8` (word at `0x803095D0`), and also slot
///   `10` of `0x803095DC` (word at `0x80309604`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r5 = r3`, `r3 = r4`,
///   `r12 = r5 + 0x24`; `bl 0x802DCBFC`; `nop`; epilogue returns the callee's
///   `r3`. The preceding word is the `bctrl` of the `0x80059220` virtual thunk.
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor selects the method (`r3`).
/// * `object` - receiver left in `r4`.
///
/// # Returns
/// The selected method's `r3`.
///
/// # Safety
/// `interface` must expose a live descriptor at `+0x24`.
///
/// # Confidence
/// high - the register shuffle, offset and dispatcher address are literal.
pub unsafe fn call_interface_slot_24_80059230(interface: u32, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface as usize, object, 0x24)
}

/// Probes up to five `+0x30` children, then finishes through `0x8005B230`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8005B150`.
/// - Address: `0x8005B150`, extent `0xDC` bytes (end `0x8005B22C`), ending at
///   the `bclr 20,0` at `0x8005B228`.
/// - Table: slot `7` of `0x803095A8` (word at `0x803095C4`), role unknown.
/// - Observed: five repetitions of `lwz r3,0x30(r31)` / `lwz r12,0(r3)` /
///   `lwz r12,0xC(r12)` / `bcctr 20,0`; a non-zero result returns the parent,
///   a zero result advances the parent; after the fifth zero the child is
///   passed to `0x8005B230` and the result to `0x8015F930`.
///
/// # Arguments
/// * `this` - head of the linked chain (`r3`).
///
/// # Returns
/// The `0x8015F930` result for the node selected by the probe.
///
/// # Safety
/// Every reached node must be live and expose a callable `+0x0C` slot.
///
/// # Confidence
/// medium - the depth five, the `+0x30` link, the `+0x0C` slot and both tail
/// helpers are literal; the per-node test is only known to be a probe.
pub unsafe fn call_lane_p61_chain_tail_8005b150(this: u32) -> u32 {
    lane_p61_chain_tail(this, 0x8005_B230)
}

/// Same five-step `+0x30` chain probe as [`call_lane_p61_chain_tail_8005b150`], with `0x80061EF0`
/// as the tail helper for the fifth child.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80061E10`.
/// - Address: `0x80061E10`, extent `0xDC` bytes (end `0x80061EEC`), ending at
///   the `bclr 20,0` at `0x80061EE8`.
/// - Table: slot `7` of `0x803098D4` (word at `0x803098F0`), role unknown.
/// - Observed: instruction-identical to `0x8005B150` except that the fifth
///   child is passed to `0x80061EF0`; both tails return the node for
///   `0x8015F930`.
///
/// # Arguments
/// * `this` - head of the linked chain (`r3`).
///
/// # Returns
/// The `0x8015F930` result for the selected node.
///
/// # Safety
/// Same as [`call_lane_p61_chain_tail_8005b150`].
///
/// # Confidence
/// medium - the literal body matches `0x8005B150`; only the constructor's role
/// is inferred.
pub unsafe fn call_lane_p61_chain_tail_80061e10(this: u32) -> u32 {
    lane_p61_chain_tail(this, 0x8006_1EF0)
}

/// Forwards the `+0x0C` interface method through the `0x802DCBFC` dispatcher.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062060`.
/// - Address: `0x80062060`, extent `0x30` bytes (end `0x80062090`), ending at
///   the `bclr 20,0` at `0x8006208C`.
/// - Table: slot `8` of `0x803098D4` (word at `0x803098F4`), and slot `8` of
///   `0x80309908` (word at `0x80309928`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r5 = r3`, `r3 = r4`,
///   `r12 = r5 + 0x0C`; `bl 0x802DCBFC`; `nop`; epilogue returns the callee's
///   `r3`. Instruction-identical to `0x80041B70`.
///
/// # Arguments
/// * `interface` - object whose `+0x0C` descriptor selects the method (`r3`).
/// * `object` - receiver left in `r4`.
///
/// # Returns
/// The selected method's `r3`.
///
/// # Safety
/// `interface` must expose a live descriptor at `+0x0C`.
///
/// # Confidence
/// high - the register shuffle, offset and dispatcher address are literal.
pub unsafe fn call_interface_slot_c_80062060(interface: u32, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface as usize, object, 0x0C)
}

/// Initialises every track record in the `+0x3DC..+0x3E0` run from the
/// `+0x3E4` source records.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062850`.
/// - Address: `0x80062850`, extent `0xB8` bytes (end `0x80062908`), ending at
///   the `bclr 20,0` at `0x80062904`.
/// - Table: slot `5` of `0x80309A1C` (word at `0x80309A30`), and slot `5` of
///   `0x80309B24` (word at `0x80309B38`), role unknown.
/// - Observed: `+0x3D8` gates the whole loop; `r28 = +0x3DC`, `r29 = +0x3E4`,
///   `r27 = +0x3E0`; each iteration copies four source floats into two stack
///   pairs, calls `0x8007FAD0(track, this, pair1, pair2, 0, 0, 0, 3, 0, 0)`,
///   stores `1` at `track + 0xD0`, calls `0x8007F900(track)`, then advances
///   `track` by `0xE4` and the source by `0x10`.
///
/// # Arguments
/// * `this` - owner of the track array (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// When `+0x3D8` is set, at least one writable track and one 16-byte source
/// record are required. The loop tests the end only after processing a track.
///
/// # Confidence
/// medium - the gate, strides, four-float copy and both calls are literal;
/// the track record layout beyond the initialised `+0xD0` word is inferred.
pub unsafe fn init_track_entries_80062850(this: usize) {
    let obj80062920 = Obj80062920::at(this);
    if obj80062920.unk_3d8() == 0 {
        return;
    }
    let mut track = obj80062920.track_begin() as usize;
    let mut source = obj80062920.unk_3e4() as usize;
    let end = obj80062920.track_end() as usize;
    let initialize = crate::platform::guest_fn!(
        0x8007_FAD0,
        fn(f32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32)
    );
    loop {
        let pair1 = GuestLocal::at_frame(
            0x18,
            [
                Obj80062850::at(source).unk_0(),
                Obj80062850::at(source).unk_4(),
            ],
        );
        let pair2 = GuestLocal::at_frame(
            0x10,
            [
                Obj80062850::at(source).unk_8(),
                Obj80062850::at(source).unk_c(),
            ],
        );
        initialize(
            pair2[0],
            track as u32,
            this as u32,
            pair1.as_ptr() as u32,
            pair2.as_ptr() as u32,
            0,
            0,
            0,
            3,
            0,
            0,
        );
        DBgCtr::at(track).set_flags(1);
        platform::call1(0x8007_F900, track as u32);
        track = (track as u32).wrapping_add(0xE4) as usize;
        source = (source as u32).wrapping_add(0x10) as usize;
        if track >= end {
            break;
        }
    }
}

/// Prepares a state record from the word at `+0x04`, runs the actor's
/// `+0x60` vtable `+0xE0` hook, and stores the selected position at `+0x3D8`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800639E0`.
/// - Address: `0x800639E0`, extent `0xE0` bytes (end `0x80063AC0`), ending at
///   the `bclr 20,0` at `0x80063ABC`.
/// - Table: slot `0` of `0x80307B50` (word at `0x80307B50`), and slot `0` of
///   `0x80309DA8` (word at `0x80309DA8`), role unknown.
/// - Observed: `0x4330` + the `r2-0x7590` double and `fsubs` turn bit 8 of
///   `+0x04` into the single stored at `+0x3D4`; the top nibble of `+0x04`
///   goes to `+0x3DC`, `3` to `+0x3DD`, zero to `+0x3D0`; the `+0x60` vtable
///   `+0xE0` call must return non-zero; `+0x3DD > 1` selects `+0xB0`, else
///   `+0xAC`, into `+0x3D8`; `0x80063960(this, nibble)` returning zero calls
///   slot `+0x18` of the object at `+0x394` with `0x80355DD0`; returns `1`.
///
/// # Arguments
/// * `this` - actor base (`r3`).
///
/// # Returns
/// `0` when the vtable hook fails, otherwise `1`.
///
/// # Side effects
/// Writes the five `+0x3D0..+0x3DD` fields and may run the state handler.
///
/// # Safety
/// `this` must be a live actor with the `+0x60` and `+0x394` vtables.
///
/// # Confidence
/// medium - every field, mask, branch and call is literal; the `+0x3D0` block
/// and `0x80355DD0` handler are only known by shape.
pub unsafe fn init_spin_child_from_param_800639e0(this: usize) -> u32 {
    let obj80063_b60 = Obj80063B60::at(this);
    let word = obj80063_b60.unk_4();
    let flag = ((word >> 8) & 1) as f32;
    let index = word >> 28;
    obj80063_b60.set_unk_3d0(0);
    obj80063_b60.set_unk_3d4(flag);
    obj80063_b60.set_unk_3dc(index as u8);
    obj80063_b60.set_unk_3dd(3);
    let actor_vtable = obj80063_b60.unk_60() as usize;
    let prepare = read_u32(actor_vtable + 0xE0) as usize;
    if crate::platform::guest_fn!(prepare, fn(u32) -> u32)(this as u32) == 0 {
        return 0;
    }
    let position = if obj80063_b60.unk_3dd() > 1 {
        obj80063_b60.unk_b0()
    } else {
        obj80063_b60.unk_ac()
    };
    obj80063_b60.set_unk_3d8(position);
    if platform::call2(0x8006_3960, this as u32, index) == 0 {
        crate::game::bases::vmethod1(this + 0x394, 0x18, 0x8035_5DD0);
    }
    1
}

/// Tests whether the virtual name after its `:` equals `name` after its own
/// `:`, returning `1` on equality.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063E60`.
/// - Address: `0x80063E60`, extent `0x88` bytes (end `0x80063EE8`), ending at
///   the `bclr 20,0` at `0x80063EE4`.
/// - Table: slot `5` of `0x80309F20` (word at `0x80309F34`), role unknown.
/// - Observed: `0x802E1C40(name, ':')`, and a non-null result advances `r31`
///   past the colon; vtable slot `+0x20` of `this` returns the other string;
///   `0x802E1C40(that, ':')` then `0x802E1AB4(colon + 1, r31)`; the epilogue
///   returns `1` when the compare is zero and `0` otherwise.
///
/// # Arguments
/// * `this` - object whose virtual `+0x20` returns a name (`r3`).
/// * `name` - string to compare (`r4`).
///
/// # Returns
/// `1` when the two colon-stripped suffixes compare equal, else `0`.
///
/// # Safety
/// Both strings must be readable and contain a `:`, because the original adds
/// one to the first colon without a null guard.
///
/// # Confidence
/// medium - all calls, the slot and the compare are literal; the string roles
/// are inferred from the `:` handling.
pub unsafe fn match_name_suffix_80063e60(this: usize, name: u32) -> u32 {
    let find_colon = crate::platform::guest_fn!(0x802E_1C40, fn(u32, u32) -> u32);
    let compare = crate::platform::guest_fn!(0x802E_1AB4, fn(u32, u32) -> u32);
    let mut suffix = name;
    let colon = find_colon(name, 0x3A);
    if colon != 0 {
        suffix = colon + 1;
    }
    let virtual_name = crate::game::bases::vmethod0(this, 0x20);
    let other_colon = find_colon(virtual_name, 0x3A);
    if compare(other_colon + 1, suffix) == 0 {
        1
    } else {
        0
    }
}

/// Destroys the two embedded members at `+0x58` and `+0x1C` and optionally
/// frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800673B0`.
/// - Address: `0x800673B0`, extent `0x88` bytes (end `0x80067438`), ending at
///   the `bclr 20,0` at `0x80067434`.
/// - Table: slot `0` of `0x80311EC0` (word at `0x80311EC0`), role unknown.
/// - Observed: null gate on `r3`; `addic.` address tests on `+0x40`/`+0x58`
///   and on `+0x04`/`+0x1C`; the two members go to `0x8015F9F0(member, 0)`;
///   `free_it > 0` calls `0x802B9280(this)`; returns `this`.
///
/// # Arguments
/// * `this` - object base, or zero to return immediately (`r3`).
/// * `free_it` - positive to release the object (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be a constructed object whose two members are live.
///
/// # Confidence
/// high - the null gate, both member calls and the `free_it > 0` test are
/// literal; the duplicate address tests are compiler-generated and written once.
pub unsafe fn destroy_object_800673b0(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let base = this as usize;
        if base + 0x40 != 0 && base + 0x58 != 0 {
            platform::call2(0x8015_F9F0, (base + 0x58) as u32, 0);
        }
        if base + 4 != 0 && base + 0x1C != 0 {
            platform::call2(0x8015_F9F0, (base + 0x1C) as u32, 0);
        }
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Destroys the member at `+0x18` and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80067440`.
/// - Address: `0x80067440`, extent `0x64` bytes (end `0x800674A4`), ending at
///   the `bclr 20,0` at `0x800674A0`.
/// - Table: slot `0` of `0x80311F00` (word at `0x80311F00`), role unknown.
/// - Observed: null gate on `r3`; a redundant duplicate null test; `addic.`
///   test on `+0x18`; `0x8015F9F0(this+0x18, 0)`; `free_it > 0` calls
///   `0x802B9280(this)`; returns `this`.
///
/// # Arguments
/// * `this` - object base, or zero to return immediately (`r3`).
/// * `free_it` - positive to release the object (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be a constructed object.
///
/// # Confidence
/// high - the null gate, member call and `free_it > 0` test are literal.
pub unsafe fn destroy_object_80067440(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let base = this as usize;
        if base + 0x18 != 0 {
            platform::call2(0x8015_F9F0, (base + 0x18) as u32, 0);
        }
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Destroys the member at `+0x18` and optionally frees the object (the
/// single-member variant of `0x80067440`).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800674B0`.
/// - Address: `0x800674B0`, extent `0x60` bytes (end `0x80067510`), ending at
///   the `bclr 20,0` at `0x8006750C`.
/// - Table: slot `0` of `0x80311F30` (word at `0x80311F30`), role unknown.
/// - Observed: null gate on `r3`; `addic.` test on `+0x18`; the member goes
///   to `0x8015F9F0(member, 0)`; `free_it > 0` calls `0x802B9280(this)`;
///   returns `this`.
///
/// # Arguments
/// * `this` - object base, or zero to return immediately (`r3`).
/// * `free_it` - positive to release the object (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be a constructed object.
///
/// # Confidence
/// high - the whole body is literal and only omits the second member of
/// `0x80067440`.
pub unsafe fn destroy_object_800674b0(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let base = this as usize;
        if base + 0x18 != 0 {
            platform::call2(0x8015_F9F0, (base + 0x18) as u32, 0);
        }
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Probes a child object's vtable slot `+0x0C` and stores it at `+0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80067620`.
/// - Address: `0x80067620`, extent `0x60` bytes (end `0x80067680`), ending at
///   the `bclr 20,0` at `0x8006767C`.
/// - Table: slot `1` of `0x8030EDE8` (word at `0x8030EDEC`), role unknown.
/// - Observed: `r31 = r4`, `r30 = r3`; the child's vtable `+0x0C` runs with
///   `r3 = child`; a non-zero result stores the child at `+0x0C` and returns
///   `this + 4`; otherwise the result is `0`. The preceding word is the
///   `bctrl` of the `0x80067610` thunk.
///
/// # Arguments
/// * `this` - owner object (`r3`).
/// * `child` - candidate child (`r4`).
///
/// # Returns
/// `this + 4` when the child accepted, else `0`.
///
/// # Safety
/// `child` must be non-null and expose the `+0x0C` slot.
///
/// # Confidence
/// high - the branch, store and returned address are literal.
pub unsafe fn attach_child_80067620(this: u32, child: u32) -> u32 {
    let obj80059120 = Obj80059120::at(this as usize);
    // observed 0x80067654: `bc 4,2` branches to the return-0 path when the
    // slot call does NOT return zero, so the child is stored (and this+4
    // returned) exactly when the call returns 0.
    if crate::game::bases::vmethod0(child as usize, 0x0C) == 0 {
        obj80059120.set_unk_c(child);
        this + 4
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// Lane P71 (v01) - unreferenced `.text` starts at 0x80042540..0x80045378
// ---------------------------------------------------------------------------

// Three unreferenced `.text` starts whose whole body is one `blr`
// (`0x4E800020`). Each is preceded by the unconditional tail branch
// `b 0x80056370` of the neighbouring argument-shuffle thunk, followed by zero
// padding, so the extent is exactly four bytes. They have no `functions.tsv`
// row and are not pointer-table slots. See `work/phase15/lane-P71.md`.

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042540`.
/// - Address: `0x80042540`, extent `4` bytes, the single word `blr` at
///   `0x80042540`; the preceding word is the neighbour's tail `b 0x80056370`
///   and the following three words are zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_80042540() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800425C8`.
/// - Address: `0x800425C8`, extent `4` bytes, the single word `blr` at
///   `0x800425C8`; the preceding word is the neighbour's tail `b 0x80056370`
///   and the following word is zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_800425c8() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80045378`.
/// - Address: `0x80045378`, extent `4` bytes, the single word `blr` at
///   `0x80045378`; the preceding word is the neighbour's tail `b 0x80056370`
///   and the following word is zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_80045378() {}

// ---------------------------------------------------------------------------
// Lane P72 (v02) - unreferenced `.text` starts in 0x80045xxx..0x8007Exxx
// ---------------------------------------------------------------------------
//
// Slice `work/phase15/v2/v02.tsv` holds 28 prologue-shaped starts that no data
// word names. Ten are single-word `blr` leaves whose preceding word is the
// neighbouring thunk's unconditional tail branch (`b 0x80056370` or one of its
// siblings); they pass the entry test and are written as empty leaves below,
// exactly like lane P71's three `0x800425xx`/`0x80045378` starts. The other 14
// `blr` words in the slice are interior return sites: their preceding word is
// a *conditional* branch (`bc ...`) that falls through onto the `blr`, or (in
// one case) the `blr` is the epilogue of `0x8007D930`. Those are not function
// starts and are skipped (see `work/phase15/lane-P72.md`). The three `stwu`
// starts in the slice are transcribed at the end; the fourth, `0x8007D930`
// (0x7B0 bytes, six-way switch with four unrolled 16-cell loops), is deferred
// as too large to settle safely.

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80045D78`.
/// - Address: `0x80045D78`, extent `4` bytes (end `0x80045D7C`), the single
///   word `blr` at `0x80045D78`; the preceding word is the neighbouring thunk's
///   tail `b 0x80056370` at `0x80045D74` and the following word is zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan, `work/phase15/scan-text.mjs`).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_80045d78() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80045DD8`.
/// - Address: `0x80045DD8`, extent `4` bytes (end `0x80045DDC`), the single
///   word `blr` at `0x80045DD8`; the preceding word is the neighbouring thunk's
///   tail `b 0x80056370` at `0x80045DD4` and the following word is zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_80045dd8() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80045E6C`.
/// - Address: `0x80045E6C`, extent `4` bytes (end `0x80045E70`), the single
///   word `blr` at `0x80045E6C`; the preceding word is the neighbouring thunk's
///   tail `b 0x80056370` at `0x80045E68`; the next word starts another
///   untabled leaf at `0x80045E70` (`lfs r1,0xC8(r3)`).
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the preceding word is a tail
/// branch and the next word is the following body.
pub unsafe fn noop_80045e6c() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80047D74`.
/// - Address: `0x80047D74`, extent `4` bytes (end `0x80047D78`), the single
///   word `blr` at `0x80047D74`; the preceding word is the tail
///   `b 0x80056CB0` at `0x80047D70` and the following two words are zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_80047d74() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80047F04`.
/// - Address: `0x80047F04`, extent `4` bytes (end `0x80047F08`), the single
///   word `blr` at `0x80047F04`; the preceding word is the forward branch
///   `b 0x80047F10` at `0x80047F00` and the following two words are zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// branch and zero padding.
pub unsafe fn noop_80047f04() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8004AA78`.
/// - Address: `0x8004AA78`, extent `4` bytes (end `0x8004AA7C`), the single
///   word `blr` at `0x8004AA78`; the preceding word is the tail
///   `b 0x80056C70` at `0x8004AA74` and the following word is zero before the
///   `stwu` body at `0x8004AA80`.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_8004aa78() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800582E4`.
/// - Address: `0x800582E4`, extent `4` bytes (end `0x800582E8`), the single
///   word `blr` at `0x800582E4`; the preceding word is the tail
///   `b 0x802BC980` at `0x800582E0` and the following two words are zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_800582e4() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8005E768`.
/// - Address: `0x8005E768`, extent `4` bytes (end `0x8005E76C`), the single
///   word `blr` at `0x8005E768`; the preceding word is the tail
///   `b 0x8005E580` at `0x8005E764` and the following word is zero before the
///   `b 0x8005E580` body at `0x8005E770`.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_8005e768() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8005E8A8`.
/// - Address: `0x8005E8A8`, extent `4` bytes (end `0x8005E8AC`), the single
///   word `blr` at `0x8005E8A8`; the preceding word is the tail
///   `b 0x8005E4F0` at `0x8005E8A4` and the following word is zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_8005e8a8() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80060718`.
/// - Address: `0x80060718`, extent `4` bytes (end `0x8006071C`), the single
///   word `blr` at `0x80060718`; the preceding word is the tail
///   `b 0x8019BC50` at `0x80060714` and the following word is zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_80060718() {}

/// Breaks a stack of live players' multi-player boxes: emits the
/// `Wm_en_burst_s` effect at `position + offset`, bumps the respawn state and
/// reports a notice through one of the two `0x800E20A0`/`0x800E23C0` spawners.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800656C0`.
/// - Address: `0x800656C0`, extent `0x154` bytes (end `0x80065814`), ending at
///   the `bclr 20,0` at `0x80065810`; zero padding follows.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: `stwu r1,-0x40`; saves `r27..r31`; copies `this+0xAC..0xB4` and
///   `this+0xD0..0xD8` into two stack triples; stores byte `1` at `this+0x390`;
///   loops `i < *(0x80429CA0)` (signed), each turn resolving `0x8005F900(i)`,
///   then `*(actor+0x2A78)` through `0x80162D00`, and calling
///   `0x8012E510(actor,this)` when the result is `this`; sums the two triples
///   and calls `0x8016C890(0x80309F5C,0,&sum,0,0)` (`0x80309F5C` is
///   `"Wm_en_burst_s"`), then `0x80064D10(this,1)`; when `r5 == 0`, calls
///   `0x800E20A0` for a non-negative `extsb r4` or `0x800E23C0` for a negative
///   one with `(*(0x8042A050), this, 1, kind, f1, f2)`, where `f1`/`f2` are the
///   floats at `0x8042CC88`/`0x8042CC8C`.
///
/// # Arguments
/// * `this` - breaking block (`r3`); uses `+0xAC..+0xB4`, `+0xD0..+0xD8` and
///   `+0x390`.
/// * `kind` - signed byte sign-extended into `r6` of the notice spawner (`r4`).
/// * `gate` - when non-zero the notice spawner is skipped (`r5`).
///
/// # Returns
/// Nothing; the body only writes state and calls out.
///
/// # Side effects
/// One effect emit, one respawn-state bump and one notice spawn.
///
/// # Safety
/// `this` must be live; the player count and owner globals must be current.
///
/// # Confidence
/// medium - every offset, call target and branch is literal; the actor/effect
/// roles come from the sibling spawner sites, and the callee choice is the
/// sign of the `extsb` byte.
pub unsafe fn burst_object_and_award_score_800656c0(this: u32, kind: u32, gate: u32) {
    let base = this as usize;
    let base_view = Obj800656C0::at(base);
    let mut position = GuestLocal::new([
        base_view.unk_ac(),
        base_view.unk_b0(),
        base_view.unk_b4(),
    ]);
    let offset = [
        base_view.unk_d0(),
        base_view.unk_d4(),
        base_view.unk_d8(),
    ];
    base_view.set_unk_390(1);

    let mut index = 0i32;
    // The count is loaded again before every test.
    while index < read_u32(0x8042_9CA0) as i32 {
        let actor = platform::call1(0x8005_F900, index as u32);
        let actor_view = DAcPy::at(actor as usize);
        if actor != 0 {
            let holder = actor_view.unk_2a78();
            if platform::call1(0x8016_2D00, holder) == this {
                platform::call2(0x8012_E510, actor, this);
            }
        }
        index += 1;
    }

    position[0] += offset[0];
    position[1] += offset[1];
    position[2] += offset[2];
    platform::call5(
        0x8016_C890,
        0x8030_9F5C,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
    platform::call2(0x8006_4D10, this, 1);

    if gate == 0 {
        let signed_kind = (kind & 0xFF) as u8 as i8 as i32;
        let sample_x = read_f32(0x8042_CC88) as f64;
        let sample_y = read_f32(0x8042_CC8C) as f64;
        let owner = read_u32(0x8042_A050);
        if signed_kind >= 0 {
            let notice = crate::platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f64, f64));
            notice(owner, this, 1, signed_kind as u32, sample_x, sample_y);
        } else {
            let notice = crate::platform::guest_fn!(0x800E_23C0, fn(u32, u32, u32, u32, f64, f64));
            notice(owner, this, 1, signed_kind as u32, sample_x, sample_y);
        }
    }
}

/// Spawns the Mushroom bubbles (actor `221`) that help small players: counts down
/// `this+0x18` and only goes on with more than one player and while the previous
/// bubble is gone.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8006C1C0`.
/// - Address: `0x8006C1C0`, extent `0x23C` bytes (end `0x8006C3FC`), ending at
///   the `bclr 20,0` at `0x8006C3F8`; zero padding follows.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: `stwu r1,-0x30`; `mflr`; saves `r27..r31`; returns when bit
///   `0x10` of `*(0x80429F80)` is clear or `0x8005FEF0()` returns `1`; returns
///   when byte `+0xBCA` of `*(0x80429D48)` is set; when
///   `*(*(0x80429D40)+0x18)` resolves through `0x80162D00` and its `+0x5F8`
///   child has a non-positive `+4`, stores `1` at `this+0x20`; otherwise, if
///   `this+0x20 == 0`, either scans four slots (mask byte `0x80429CA8` bit 0)
///   with `0x8005F900`, `0x80056CF0(actor,4)` and actor vtable `+0x120` to set
///   `this+0x1C`, or, with `this+0x1C != 0`, caps `this+0x18` at `1800`,
///   resolves/clears `this+0`, calls `0x8006C120(this)`, counts four slots whose
///   `+0x1090` low byte is zero, and past `1200`/`900`/`600` (count 1/2/3+)
///   spawns `0x80064610(221,256,&(0,0,7300),0,0)` and keeps its first word at
///   `this+0`.
///
/// # Arguments
/// * `this` - timer object (`r3`); uses `+0x18`, `+0x1C`, `+0x20` and `+0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May arm the object, release its `+0` handle and spawn actor `221`.
///
/// # Safety
/// The three SDA globals must be current and every resolved pointer live.
///
/// # Confidence
/// medium - every offset, mask, branch and threshold is literal; the global
/// roles (flag word, manager pair, slot mask) are inferred from the sibling
/// player scans.
pub unsafe fn tick_spawn_timer_8006c1c0(this: u32) {
    let base = this as usize;
    let base_view = Obj8006C1C0::at(base);
    if read_u32(0x8042_9F80) & 0x10 == 0 {
        return;
    }
    if platform::call1(0x8005_FEF0, this) == 1 {
        return;
    }
    let manager = read_u32(0x8042_9D48) as usize;
    let manager_view = Obj8006C1C0Manager::at(manager);
    if manager_view.unk_bca() != 0 {
        return;
    }

    let target = read_u32(0x8042_9D40) as usize;
    let target_view = Obj8006C1C0Target::at(target);
    let armed = target_view.unk_18();
    if armed != 0 {
        // +0x18 is a pointer; the actor ID is the word at +0x3D8 behind it.
        let resolved = platform::call1(0x8016_2D00, read_u32(armed as usize + 0x3D8));
        let resolved_view = Obj8006c1c0Resolved::at(resolved as usize);
        if resolved != 0 {
            let child = resolved_view.unk_5f8() as usize;
            let child_view = Obj8006C1C0Child::at(child);
            if (child_view.unk_4() as i32) <= 0 {
                base_view.set_unk_20(1);
                return;
            }
        }
    }

    if base_view.unk_20() != 0 {
        return;
    }

    if base_view.unk_1c() == 0 {
        let mut found = 0u32;
        let mut slot = 0u32;
        while slot < 4 {
            if read_u8(0x8042_9CA8) & 1 != 0 {
                let actor = platform::call1(0x8005_F900, slot);
                if actor != 0 {
                    if platform::call2(0x8005_6CF0, actor, 4) != 0 {
                        found = 1;
                    }
                    if crate::game::bases::actor_method0(actor as usize, 0x120) != 0 {
                        found = 1;
                    }
                }
            }
            slot += 1;
        }
        if found != 0 {
            base_view.set_unk_1c(1);
        }
        return;
    }

    let mut timer = base_view.timer().wrapping_add(1);
    if timer >= 1800 {
        timer = 1800;
    }
    base_view.set_timer(timer);

    let handle = base_view.base_id();
    if handle != 0 {
        if platform::call1(0x8016_2D00, handle) != 0 {
            return;
        }
        base_view.set_base_id(0);
    }
    if platform::call1(0x8006_C120, this) != 0 {
        return;
    }

    let mut live = 0u32;
    let mut bit = 1u8;
    let mut slot = 0u32;
    while slot < 4 {
        if bit & read_u8(0x8042_9CA8) != 0 {
            let actor = platform::call1(0x8005_F900, slot);
            if actor != 0 && DaPlBase::at(actor as usize).unk_1090() == 0 {
                live += 1;
            }
        }
        slot += 1;
        bit = (bit << 1) & 0xFE;
    }
    if live == 0 {
        return;
    }
    let threshold = if live >= 3 {
        600
    } else if live >= 2 {
        900
    } else {
        1200
    };
    if (base_view.timer() as i32) < threshold {
        return;
    }

    let mut position = GuestLocal::new([0.0f32, 0.0f32, 7300.0f32]);
    let spawned = platform::call5(
        0x8006_4610,
        221,
        256,
        position.as_ptr() as u32,
        0,
        0,
    );
    if spawned != 0 {
        base_view.set_base_id(read_u32(spawned as usize));
    }
}

/// Tests every live background-actor cell against the query rectangle and
/// spawns/releases the marker held at cell `+0x8`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8007E520`.
/// - Address: `0x8007E520`, extent `0x2CC` bytes (end `0x8007E7EC`), ending at
///   the `bclr 20,0` at `0x8007E7E8`; zero padding follows.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan); the word at `0x8007E51C` is `b 0x8007E520`.
/// - Observed: `stwu r1,-0xE0`; saves `f29..f31` and `r26..r31`; returns when
///   `this+0x38 == 0`; scales `*(0x80429DD0)+0x8FE64`/`+0x8FE6C` by `1/16`
///   (`0x8042BE54`) into the signed cell origin; copies `this+0x20..0x28` and
///   `this+0x2C..0x34` into two query words; loops `i < *(this+0x3C)` over the
///   `0xC`-byte records at `this+0x38`, skipping `0xFFFF`; reads the node at
///   `*(0x80429DDC)+record.hw0*0x20` (`+8/+0xC` position, `+0x14/+0x18` size),
///   turns `(origin + hw2) << 4 & 0x0FFFFFFF` (and the `neg hw4` variant) into
///   floats with the `2^52 + 2^31` bias, builds the two corners
///   `(x0 ± w/2, y0 ± h/2, 0)` from `0x8042BE58` (`0.5`), and calls
///   `0x800B3100(first,second,&this+0x20,&this+0x2C)`; a hit with no `+0x8`
///   handle calls `0x8007EA80(record,0,&(x0,y0,0))`, while a miss with a handle
///   calls `0x8007EB70(record)`.
///
/// # Arguments
/// * `this` - grid owner (`r3`); uses `+0x20..+0x34`, `+0x38` and `+0x3C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May create or release one marker actor per overlapping grid cell.
///
/// # Safety
/// `this+0x38` must point at `*(this+0x3C)` `0xC`-byte records and the globals
/// at `0x80429DD0`/`0x80429DDC` must be live.
///
/// # Confidence
/// medium - every load, constant, mask and branch is literal; the marker and
/// grid roles are inferred from the `0x8007EA80`/`0x8007EB70` pair.
pub unsafe fn sync_bg_obj_actors_8007e520(this: u32) {
    let base = this as usize;
    let base_view = Obj8007E520::at(base);
    let records = base_view.records() as usize;
    if records == 0 {
        return;
    }
    let count = base_view.record_count() as i32;
    let nodes = read_u32(0x8042_9DDC) as usize;
    let manager = read_u32(0x8042_9DD0) as usize;
    let manager_view = Obj8007E520Manager::at(manager);
    let origin_x = (manager_view.unk_8fe64() * 0.0625f32) as i32;
    let origin_y = (manager_view.unk_8fe6c() * 0.0625f32) as i32;

    let query_a = GuestLocal::new([
        base_view.unk_20(),
        base_view.unk_24(),
        base_view.unk_28(),
    ]);
    let query_b = GuestLocal::new([
        base_view.unk_2c(),
        base_view.unk_30(),
        base_view.unk_34(),
    ]);

    let mut index = 0i32;
    while index < count {
        let record = records + index as usize * 12;
        let record_view = Obj8007E520Record::at(record);
        if record_view.node_index() != 0xFFFF {
            let node = nodes + record_view.node_index() as usize * 0x20;
            let node_view = Obj8007E520Node::at(node);
            let node_x = node_view.x();
            let node_y = node_view.y();
            let width = node_view.width();
            let height = node_view.height();
            let shifted_x = ((origin_x + record_view.cell_x() as i32) as u32) << 4;
            let shifted_y = ((origin_y - record_view.cell_y() as i32) as u32) << 4;
            let cell_x = (shifted_x & 0xFFFF_FFF0) as i32 as f32;
            let cell_y = (shifted_y & 0xFFFF_FFF0) as i32 as f32;
            let x = node_x + cell_x;
            let y = node_y + cell_y;

            let first = GuestLocal::new([x - 0.5f32 * width, y - 0.5f32 * height, 0.0f32]);
            let second = GuestLocal::new([
                x + 0.5f32 * width,
                y + 0.5f32 * height,
                0.0f32,
            ]);
            let hit = platform::call4(
                0x800B_3100,
                first.as_ptr() as u32,
                second.as_ptr() as u32,
                query_a.as_ptr() as u32,
                query_b.as_ptr() as u32,
            );
            if record_view.unk_8() != 0 {
                if hit == 0 {
                    platform::call1(0x8007_EB70, record as u32);
                }
            } else if hit != 0 {
                let position = GuestLocal::new([x, y, 0.0f32]);
                platform::call3(0x8007_EA80, record as u32, 0, position.as_ptr() as u32);
            }
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P90: deferred starts from `work/phase15/deferred/d01.tsv`.
//
// Every address below begins with `stwu r1,...` and is immediately preceded by
// a `bclr 20,0` or a zero word. Extents were measured by walking the listing to
// its own `bclr 20,0`/tail terminator. No data word points at these starts.
// ---------------------------------------------------------------------------

/// Walks the `+0x30` chain to the first node whose child answers its slot
/// `+0x0C` probe, and returns the word at `+0x08` of that node (the twin of
/// [`get_base_state_number_80041920`], with `0x80067C80` as the tail walker).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80067BA0`.
/// - Address: `0x80067BA0`, extent `0xDC` bytes (end `0x80067C7C`), ending at
///   the `bclr 20,0` at `0x80067C78`. The word before the entry is
///   `bclr 20,0` at `0x80067B98` and `0x80067B9C` is zero.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred/d01.tsv`.
/// - Observed (`main.dol`): five repetitions of `lwz r3,0x30(r31)` /
///   `lwz r12,0(r3)` / `lwz r12,0xC(r12)` / `bctrl` (`4E800421`, a call, not
///   a tail dispatch); each non-zero result branches to `0x80067C60` with the
///   parent in `r31`, each zero result advances `r31`; after the fifth zero
///   `lwz r3,0x30(r31)` / `bl 0x80067C80` / `mr r31,r3`; at `0x80067C60`
///   `mr r3,r31` / `bl 0x8015F930`, and the epilogue leaves its `r3`.
///
/// # Arguments
/// * `this` - head of the chain (`r3`); each node links its next node at
///   `+0x30` and has a vtable at `+0`.
///
/// # Returns
/// `0x8015F930`'s result (`lwz r3,0x8(r3)`) for the node found.
///
/// # Side effects
/// Up to five virtual calls through slot `+0x0C`, one `0x80067C80` call and
/// one `0x8015F930` call.
///
/// # Safety
/// Every node reached must be live and every `+0x30` child must expose a
/// readable vtable with a callable `+0x0C` slot.
///
/// # Confidence
/// high - the depth of five, the `+0x30` link, the slot and both callees are
/// literal in the listing.
pub unsafe fn call_child_method_0c_80067ba0(this: u32) -> u32 {
    let mut node = this as usize;
    let mut probe = 0;
    while probe < 5 {
        let child = Obj80041920::at(node).child() as usize;
        if crate::game::bases::vmethod0(child, vslot::S_STATE_ID_IS_NULL) != 0 {
            return platform::call1(0x8015_F930, node as u32);
        }
        // 0x80067BD0: `+0x30` is loaded again after the probe.
        node = Obj80041920::at(node).child() as usize;
        probe += 1;
    }
    // 0x80067C54: the tail walker gets the fifth child, the last one tested.
    let tail = platform::call1(0x8006_7C80, node as u32) as usize;
    platform::call1(0x8015_F930, tail as u32)
}

/// Deleting destructor that releases the embedded child at `this + 8` first.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80077E30`.
/// - Address: `0x80077E30`, extent `0x78` bytes (end `0x80077EA8`), ending at
///   the `bclr 20,0` at `0x80077EA4`; the two words before the entry are zero.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred/d01.tsv`.
/// - Observed: `stwu r1,-0x10`; `mflr`; `cmpwi r3,0`; `beq` the epilogue;
///   `r31 = deleting`; `r30 = this`; a second (redundant) `beq` on the same
///   `r3`; `li r4,-1`; `addi r3,r3,8`; `bl 0x8016A630`; two more `r3` tests;
///   `li r4,0`; `bl 0x8016A030`; `cmpwi r31,0`; `ble` skips `bl 0x802B9280`;
///   the epilogue returns `this`.
///
/// # Arguments
/// * `this` - object whose `+8` child and own storage are released; null is
///   accepted.
/// * `deleting` - the allocation is freed through `0x802B9280` only when this
///   is positive.
///
/// # Returns
/// `this`, as the original leaves it in `r3`.
///
/// # Confidence
/// medium - every branch, offset and call target is literal; `0x8016A630` is
/// the child destructor with "do not delete", matching the shape of
/// `destroy_object_8008c0b0`.
pub unsafe fn destroy_object_80077e30(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A630, this.wrapping_add(8), 0xFFFF_FFFF);
        platform::call2(0x8016_A030, this, 0);
    }
    if deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Advances a menu/screen step when a `0x8016A110(6, out)` lookup succeeds and
/// the `+0x34` state word is `2`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800825E0`.
/// - Address: `0x800825E0`, extent `0x70` bytes (end `0x80082650`), ending at
///   the `bclr 20,0` at `0x80082650`; the two words before the entry are zero.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred/d01.tsv`.
/// - Observed: `stwu r1,-0x20`; `mflr`; `li r4,6`; `addi r5,r1,8`;
///   `bl 0x8016A110`; if `r3 != 0` and `[r1+8] != 0` the body returns;
///   otherwise `lhz r0,0x34(this)` must equal `2`, then
///   `bl 0x80082740(this,[this+0x28])`, `bl 0x80164F50`, `li r3,1` +
///   `bl 0x802D2F80`, `li r3,1` + `bl 0x802D2F20`, epilogue.
///
/// # Arguments
/// * `this` - object owning the `+0x28` payload and the `+0x34` state.
///
/// # Returns
/// Nothing; the epilogue leaves the last callee's `r3`, which callers ignore.
///
/// # Confidence
/// medium - the branches, offsets and call targets are literal; the callee
/// roles are inferred from their argument shapes.
pub unsafe fn draw_bg_tex_buffer_unless_option6_800825e0(this: u32) {
    let obj800825_e0 = Obj800825E0::at(this as usize);
    let mut out = GuestLocal::at_frame(8, [0u32; 1]);
    let result = platform::call3(0x8016_A110, this, 6, out.as_mut_ptr() as u32);
    if result != 0 && out[0] != 0 {
        return;
    }
    if obj800825_e0.unk_34() == 2 {
        let payload = obj800825_e0.unk_28();
        let result = platform::call2(0x8008_2740, this, payload);
        platform::call1(0x8016_4F50, result);
        platform::call1(0x802D_2F80, 1);
        platform::call1(0x802D_2F20, 1);
    }
}

/// Advances a second menu/screen step, for the `7` lookup and a `+0x34` state
/// other than `2`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80082660`.
/// - Address: `0x80082660`, extent `0x5C` bytes (end `0x800826BC`), ending at
///   the `bclr 20,0` at `0x800826BC`; the two words before the entry are zero.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred/d01.tsv`.
/// - Observed: `stwu r1,-0x20`; `mflr`; `li r4,7`; `addi r5,r1,8`;
///   `bl 0x8016A110`; if `r3 != 0` and `[r1+8] != 0` the body returns;
///   otherwise `lhz r0,0x34(this)` is compared with `2` and, when it is not
///   `2`, `bl 0x80082740(this,[this+0x28])`; epilogue.
///
/// # Arguments
/// * `this` - object owning the `+0x28` payload and the `+0x34` state.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the two tests, the state compare and the call are literal.
pub unsafe fn draw_bg_tex_buffer_unless_option7_80082660(this: u32) {
    let obj800825_e0 = Obj800825E0::at(this as usize);
    let mut out = GuestLocal::at_frame(8, [0u32; 1]);
    let result = platform::call3(0x8016_A110, this, 7, out.as_mut_ptr() as u32);
    if result != 0 && out[0] != 0 {
        return;
    }
    if obj800825_e0.unk_34() != 2 {
        let payload = obj800825_e0.unk_28();
        platform::call2(0x8008_2740, this, payload);
    }
}

// ---------------------------------------------------------------------------
// Phase 1.5 P96: 0x800434F0 (slice work/phase15/w2/w00.tsv)
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` links, probes each child's virtual `+0x0C`, and
/// hands the surviving node to `0x8015F930`.
///
/// Same body as `r80014_80040::get_base_state_number_8002ec70` with the sixth-level recursion at
/// `0x800435D0`; each class's table run installs its own copy.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800434F0`.
/// - Address: `0x800434F0`, extent `220` bytes, ending at the `bclr 20,0` at
///   `0x800435C8`; one zero word then the recursive twin `0x800435D0`.
/// - Table: slot `7` of `0x8030735C` (word at `0x80307378`), an 11-slot run.
/// - Observed: five repetitions of `lwz r3,0x30(r31)`, `lwz r12,0(r3)`,
///   `lwz r12,0x0C(r12)`, `bcctr` with `r3 = child`; a non-zero answer jumps
///   to the common tail with `r31` still the parent, a zero answer does
///   `lwz r31,0x30(r31)` and continues. After the fifth zero answer
///   `lwz r3,0x30(r31)` + `bl 0x800435D0` replaces `r31`; the tail calls
///   `0x8015F930(r31)` and returns its `r3`.
///
/// # Arguments
/// * `this` - head of the `+0x30` object chain (r3).
///
/// # Returns
/// The `0x8015F930` result for the surviving parent or recursion result.
///
/// # Safety
/// Every reachable `+0x30` must be a live object with a valid first-word
/// vtable and a callable `+0x0C` slot; the chain must terminate.
///
/// # Confidence
/// high - the five unrolled probes, the sixth-level `0x800435D0` call and the
/// `0x8015F930` tail are literal; the node roles are not named.
pub unsafe fn get_base_state_number_800434f0(this: usize) -> u32 {
    let mut parent = this;
    let mut result = 0u32;
    for probe in 0..5 {
        let child = Obj80041920::at(parent).child();
        let vtable = read_u32(child as usize) as usize;
        result = platform::call1(read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize, child);
        if result != 0 {
            break;
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe != 4 {
            parent = Obj80041920::at(parent).child() as usize;
        }
    }
    let final_node = if result == 0 {
        let child = Obj80041920::at(parent).child();
        platform::call1(0x8004_35D0, child)
    } else {
        parent as u32
    };
    platform::call1(0x8015_F930, final_node)
}

// ===========================================================================
// Lane P101 (unreferenced `.text` slice `x2/x00`) - two empty leaves in
// `0x800413C4..0x80042AC0`
// ===========================================================================
//
// Refreshed prologue-shaped starts that no data word names, re-read from
// `work/dol/main.elf`. Each body is exactly one `bclr 20,0` (`0x4E800020`);
// the preceding word is an unconditional tail branch (or zero after the
// neighbouring body's `blr`), and the following words are zero or the next
// body's first instruction. No argument is invented.
// ---------------------------------------------------------------------------
// 0x800413C4 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800413C4`.
/// - Address: `0x800413C4`, extent `4` bytes, the single word `blr` at
///   `0x800413C4`; the preceding word is `b 0x80162510` and the next word
///   `0x800413C8` is zero (two more empty leaves follow at `0x800413D0` and
///   `0x800413E0`).
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, preceded by a tail branch and
/// followed by zero padding.
pub unsafe fn noop_800413c4() {}

// ---------------------------------------------------------------------------
// 0x80042AC0 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042AC0`.
/// - Address: `0x80042AC0`, extent `4` bytes, the single word `blr` at
///   `0x80042AC0`; the preceding word `0x80042ABC` is zero after the
///   `li r3,1; blr` body at `0x80042AB0`, three zero words follow and the
///   next body starts at `0x80042AD0` (`li r3,1; blr`).
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, surrounded by zero padding and
/// the neighbouring stubs.
pub unsafe fn noop_80042ac0() {}

// ===========================================================================
// Lane P102 (refreshed unreferenced `.text` slice `x2/x01`) - two four-byte
// empty leaves in `0x8004526C`/`0x800452D4`
// ===========================================================================
//
// This slice is the leftover set of the earlier unreferenced lanes v01/v02/v03:
// 27 of its 28 starts are single `blr` words and one is the large `0x8007D930`
// body. Only these two are isolated leaf bodies that earlier lanes identified
// as valid but left unstaged for their 15-body cap (`work/phase15/lane-P71.md`);
// the rest are interior returns, loop epilogues or padding, recorded in
// `work/phase15/lane-P102.md`. Each extent below is the single `blr` word.

// ---------------------------------------------------------------------------
// 0x8004526C - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8004526C`.
/// - Address: `0x8004526C`, extent `4` bytes, ending at the `bclr 20,0` at
///   `0x8004526C`; the preceding word `0x80045268` is the neighbouring
///   thunk's tail `b 0x80056370`, and the next routine starts at `0x80045270`
///   (`lbz r5,0x38c(r4)`).
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, preceded by an unconditional
/// tail branch and followed immediately by the next routine.
pub unsafe fn noop_8004526c() {}

// ---------------------------------------------------------------------------
// 0x800452D4 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800452D4`.
/// - Address: `0x800452D4`, extent `4` bytes, ending at the `bclr 20,0` at
///   `0x800452D4`; the preceding word `0x800452D0` is the neighbouring
///   thunk's tail `b 0x80056370`, the two following words are zero, and the
///   next routine starts at `0x800452E0` (`lbz r6,0x38c(r4)`).
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, between a tail branch and zero
/// padding.
pub unsafe fn noop_800452d4() {}

// ---------------------------------------------------------------------------
// Lane P114 (deferred2 slice e00): large/oblique starts in 0x80041xxx/0x80042b40
// ---------------------------------------------------------------------------


/// Turns a 20-bit record id into a facing byte and a quarter-step offset, then
/// publishes it through the embedded object's virtual slot `+0x18`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042B40`.
/// - Address: `0x80042B40`, extent `0x12C` bytes (end `0x80042C6C`), ending at
///   the `bclr 20,0` at `0x80042C6C`; the word at `0x80042B3C` is zero and the
///   preceding routine ends with `bclr` at `0x80042B38`.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred2/e00.tsv`.
/// - Observed: `r6 = this[4]`; `r7 = rlwinm(r6,12,29,31)` (bits 20-22);
///   if `r7 >= 4` it stores `1` at `this[0x3D8]`, picks the `0x8035_414C`
///   record and tail-dispatches slot `+0x18` of `[this+0x394]` with
///   `r3 = this+0x394`; otherwise `r4 = rlwinm(r6,16,28,31)+1` (bits 16-19),
///   converts it through the `0x43300000` bias, multiplies by `0.125`, stores
///   `this[0xAC]`/`this[0xB0]` copies at `+0x3D0`/`+0x3D4`, the facing byte at
///   `+0x348`, one of `+0xE8`/`+0xEC` from the `facing` switch, bits 4-7
///   (`rlwinm r0,r6,28,28,31`) at `+0x3D9`, and dispatches `+0x18` with the `0x8035_40CC` record when bit
///   8 of `r6` is set, else `0x8035_400C`; returns `1`.
///
/// # Arguments
/// * `this` - record owner; `+4` holds the packed id, `+0x394` the embedded
///   object, and `+0xAC`/`+0xB0` its position.
///
/// # Returns
/// `1` on both arms.
///
/// # Confidence
/// medium - every mask, offset, record address and virtual slot is literal;
/// only the meaning of the `0x80354000` records is inferred.
pub unsafe fn set_facing_motion_80042b40(this: u32) -> u32 {
    let obj80042_b40 = Obj80042B40::at(this as usize);
    let flags = obj80042_b40.unk_4();
    let facing = (flags >> 20) & 7;
    if facing >= 4 {
        obj80042_b40.set_unk_3d8(1);
        let object = this.wrapping_add(0x394);
        let vtable = read_u32(object as usize) as usize;
        let change = read_u32(vtable + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize;
        platform::call2(change, object, 0x8035_414C);
    } else {
        let step = ((flags >> 16) & 0xF) + 1;
        let amount = platform::fmuls(0.125, f64::from(step));
        let x = obj80042_b40.unk_ac();
        let y = obj80042_b40.unk_b0();
        obj80042_b40.set_unk_3d0(x);
        obj80042_b40.set_unk_3d4(y);
        obj80042_b40.set_unk_348(facing as u8);
        let (dx, dy) = match facing {
            0 => (amount, 0.0),
            1 => (-amount, 0.0),
            2 => (0.0, amount),
            _ => (0.0, -amount),
        };
        obj80042_b40.set_unk_e8(dx);
        obj80042_b40.set_unk_ec(dy);
        obj80042_b40.set_unk_3d9(((flags >> 4) & 0xF) as u8);
        let name = if flags & 0x100 != 0 {
            0x8035_40CC
        } else {
            0x8035_400C
        };
        let object = this.wrapping_add(0x394);
        let vtable = read_u32(object as usize) as usize;
        let change = read_u32(vtable + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize;
        platform::call2(change, object, name);
    }
    1
}

/// Emits two effect records at the object's `+0xAC` position and sets its
/// `+0x408` busy word.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80041000`.
/// - Address: `0x80041000`, extent `0xF0` bytes (end `0x800410EC`), ending at
///   the `bclr 20,0` at `0x800410EC`; the word at `0x80040FFC` is zero and the
///   preceding routine ends with `bclr` at `0x80040FF4`.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred2/e00.tsv`.
/// - Observed: `stwu r1,-0x50`; `f31 = f1`; `r30 = this`;
///   `0x8006A4B0(r1+8, this+0xAC)`; `0x80198C30([0x80429D60], 615, r1+8, 0)`;
///   writes `{this[0xAC], f1, 5500.0}` at `r1+0x28` and `{1.0,1.0,1.0}` at
///   `r1+0x1C`; calls `0x800929F0([0x80429EE8], r1+0x28, tag|2, -1,
///   r1+0x1C)` with `tag = (byte this[0x38F]) << 16`; rewrites `r1+0x10`
///   with three `1.0`s and calls `0x800929F0(..., tag|3, -1, r1+0x10)`;
///   `0x80078410([0x80429DD0], 8, this[0xAC], this[0xB0])`;
///   `this[0x408] = 1`; epilogue.
///
/// # Arguments
/// * `this` - effect owner; `+0xAC`/`+0xB0` are its position and `+0x38F` the
///   tag byte.
/// * `speed` - `f1`, copied into the first emitted vector.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every offset, constant and call target is literal; the stack
/// vectors live at the original frame slots `0x08`, `0x10`, `0x1C` and `0x28`.
pub unsafe fn spawn_water_splash_80041000(this: u32, speed: f32) {
    let obj80043820 = Obj80043820::at(this as usize);
    let mut frame = GuestLocal::at_frame(0x08, [0f32; 12]);
    platform::call2(
        0x8006_A4B0,
        frame.elem_ptr(0) as u32,
        this.wrapping_add(0xAC),
    );
    frame[8] = obj80043820.unk_ac();
    frame[9] = speed;
    frame[10] = 5500.0;
    frame[5] = 1.0;
    frame[6] = 1.0;
    frame[7] = 1.0;
    let tag = u32::from(obj80043820.terrain()) << 16;
    platform::call4(
        0x8019_8C30,
        read_u32(0x8042_9D60),
        615,
        frame.elem_ptr(0) as u32,
        0,
    );
    let emitter = read_u32(0x8042_9EE8);
    platform::call5(
        0x8009_29F0,
        emitter,
        frame.elem_ptr(8) as u32,
        tag | 2,
        u32::MAX,
        frame.elem_ptr(5) as u32,
    );
    frame[2] = 1.0;
    frame[3] = 1.0;
    frame[4] = 1.0;
    platform::call5(
        0x8009_29F0,
        emitter,
        frame.elem_ptr(8) as u32,
        tag | 3,
        u32::MAX,
        frame.elem_ptr(2) as u32,
    );
    let set = platform::guest_fn!(0x8007_8410, fn(u32, u32, f32, f32));
    set(
        read_u32(0x8042_9DD0),
        8,
        obj80043820.unk_ac(),
        obj80043820.unk_b0(),
    );
    obj80043820.set_unk_408(1);
}

// ===========================================================================
// Lane P118 (deferred3 slice `g00`) - one large start at `0x80043A30`
// ===========================================================================
//
// The slice's `0x80041000` and `0x80042B40` are already staged by lanes P113
// and P114 above, so this module takes only the remaining start.

/// Tests whether the actor returned for `id` is beside `this`, hostile, and
/// visible, returning the frame's `hit` byte.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80043A30`.
/// - Address: `0x80043A30`, extent `616` bytes, ending at the `bclr 20,0` at
///   `0x80043C94`; the word at `0x80043A2C` is zero and the next routine starts
///   at `0x80043C98`.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred3/g00.tsv`.
/// - Observed: `stwu r1,-0x20`; `mflr`; `r29 = this`; `r31 = 0`;
///   `r30 = 0x8005FB90(extsb(id))`; `f2 = 160.0`; if
///   `*(r30+0xB0) > *(this+0xB0)+f2` or `< *(this+0xB0)-f2` set `r31 = 1`;
///   four `0x80056CF0(r30, 101/69/4/58)` results that are non-zero set `r31`;
///   `kind = *(this+0x434)`: `0` sets `r31` when `0x80070CB0(r30+0x1EC)` is
///   non-zero; `1` additionally requires `*(r30+0x274) & 0x15` and `& 0x2A`
///   both zero; `2` tests `*(r30+0xB0)` and `*(r30+0xAC)` against `16.0` and
///   `*(this+0x438)` bands before the same visibility/mask test; any other
///   `kind` tests only the `x` band; the tail repeats
///   `0x80056CF0(r30, 83)`; returns `r31`.
///
/// # Arguments
/// * `this` - declaring actor (`r3`).
/// * `id` - signed actor id passed to `0x8005FB90` (`r4`, `extsb`).
///
/// # Returns
/// `1` when the target is hostile/visible, otherwise `0`.
///
/// # Confidence
/// medium - every compare, mask, offset and call target is literal; the roles
/// of the four ids and of the mask bits come from the callee shape only.
pub unsafe fn test_actor_overlap_80043a30(this: u32, id: i8) -> u32 {
    let t = this as usize;
    let t_view = Obj80043A30::at(t);
    let mut hit = 0u32;
    let other = platform::call1(0x8005_FB90, id as i32 as u32);
    let o = other as usize;
    let o_view = Obj80043A30Other::at(o);

    let range = read_f32(0x8042_B7C0);
    let y_this = t_view.unk_b0();
    let y_other = o_view.unk_b0();
    if y_other > y_this + range || y_other < y_this - range {
        hit = 1;
    }
    if platform::call2(0x8005_6CF0, other, 101) != 0 {
        hit = 1;
    }
    if platform::call2(0x8005_6CF0, other, 69) != 0 {
        hit = 1;
    }
    if platform::call2(0x8005_6CF0, other, 4) != 0 {
        hit = 1;
    }
    if platform::call2(0x8005_6CF0, other, 58) != 0 {
        hit = 1;
    }

    let flags = |pointer: u32| unsafe { Obj80043A30OtherPointer::at(pointer as usize).unk_274() };
    let masked = |pointer: u32| flags(pointer) & 0x15 == 0 && flags(pointer) & 0x2A == 0;

    match t_view.unk_434() {
        0 => {
            if platform::call1(0x8007_0CB0, other.wrapping_add(0x1EC)) != 0 {
                hit = 1;
            }
        }
        1 => {
            if platform::call1(0x8007_0CB0, other.wrapping_add(0x1EC)) != 0
                && masked(other)
            {
                hit = 1;
            }
        }
        2 => {
            let margin = read_f32(0x8042_B7C4);
            let mut outside = 0u32;
            if y_other >= y_this + margin || y_other <= y_this - margin {
                outside = 1;
            }
            let x_this = t_view.unk_ac();
            let reach = t_view.unk_438();
            let x_other = o_view.unk_ac();
            if x_other >= x_this + reach || x_other <= x_this - reach {
                outside = 1;
            }
            if platform::call1(0x8007_0CB0, other.wrapping_add(0x1EC)) != 0
                && (outside != 0 || masked(other))
            {
                hit = 1;
            }
        }
        _ => {
            let x_this = t_view.unk_ac();
            let reach = t_view.unk_438();
            let x_other = o_view.unk_ac();
            let outside = x_other >= x_this + reach || x_other <= x_this - reach;
            if platform::call1(0x8007_0CB0, other.wrapping_add(0x1EC)) != 0
                && (outside || masked(other))
            {
                hit = 1;
            }
        }
    }

    if platform::call2(0x8005_6CF0, other, 83) != 0 {
        hit = 1;
    }
    hit
}

/// Inserts or merges a 0x42-byte record into the `(group, slot)` 16-entry table
/// at `this + 0x1078 + group * 0x2200 + slot * 0x440` according to `mode`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8007D930`.
/// - Address: `0x8007D930`, extent `0x72C` bytes (1836 bytes, end `0x8007E05C`),
///   ending at the `bclr 20,0` at `0x8007E058`.
/// - Table: unreferenced in data tables (preceded by a zero word at `0x8007D92C`).
/// - Observed: `stwu r1,-0x30(r1)`; `mflr r0`; saves `r27..r31` via `bl 0x802DCD74`;
///   dispatches on `r6` (`0`/`3`, `1`, `2`, `4`, `5`, default returns). Modes `0`/`3`
///   allocate a slot via `bl 0x8007D5B0(this, entry, slot, group)`, copy all 16 `f32`
///   words (`+0x00..+0x3C`) and store `entry[+0x40] | 3`. Modes `1`/`2` scan the 16
///   `0x44`-byte entries for one with flag bit `0x2` (mode `1`) or `0x1` (mode `2`)
///   clear and matching `+0x14`, falling back to `bl 0x8007D5B0`; modes `4`/`5` do
///   the same matching `+0x2C` and falling back to `bl 0x8007D770`. Modes `2`/`5`
///   quantize `entry[+0x04]` / `entry[+0x1C]` via `(s16)(s32)(val + 16.0f)` using
///   `0x8042BE08` (`16.0f`) and `0x8042BD30`, copy the remaining mode-specific floats,
///   and OR the `+0x40` flags with `0x2` (modes `1`/`4`) or `0x1` (modes `2`/`5`).
///
/// # Arguments
/// * `this` - table owner base (`r3`).
/// * `entry` - source 0x42-byte record pointer (`r4`).
/// * `group` - outer table index, stride `0x2200` (`r5`).
/// * `mode` - insertion/merge mode `0..=5` (`r6`).
/// * `slot` - inner table index, stride `0x440` (`r7`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every stride, mask, float conversion, copy offset and helper call is
/// literal; the semantic domain of the 0x44-byte records is not inferred.
pub unsafe fn insert_slot_entry_8007d930(this: u32, entry: u32, group: u32, mode: i32, slot: u32) {
    let table_base = this
        .wrapping_add(group.wrapping_mul(0x2200))
        .wrapping_add(0x1078)
        .wrapping_add(slot.wrapping_mul(0x440));

    match mode {
        0 | 3 => {
            let idx = platform::call4(0x8007_D5B0, this, entry, slot, group) & 0xFF;
            let dst = table_base.wrapping_add(idx.wrapping_mul(0x44));
            let mut off = 0u32;
            while off < 0x40 {
                write_f32(
                    dst.wrapping_add(off) as usize,
                    read_f32(entry.wrapping_add(off) as usize),
                );
                off += 4;
            }
            let flags = read_u16(entry.wrapping_add(0x40) as usize) | 0x3;
            write_u16(dst.wrapping_add(0x40) as usize, flags);
        }
        1 => {
            let target_key = read_f32(entry.wrapping_add(0x14) as usize);
            let mut idx = 0u32;
            while idx < 16 {
                let item = table_base.wrapping_add((idx & 0xFF).wrapping_mul(0x44));
                if (read_u16(item.wrapping_add(0x40) as usize) & 0x2) == 0
                    && read_f32(item.wrapping_add(0x14) as usize) == target_key
                {
                    break;
                }
                idx += 1;
            }
            if (idx & 0xFF) >= 0x10 {
                idx = platform::call4(0x8007_D5B0, this, entry, slot, group);
            }
            let dst = table_base.wrapping_add((idx & 0xFF).wrapping_mul(0x44));
            for &off in &[0x00u32, 0x08, 0x0C, 0x10, 0x14, 0x30, 0x34, 0x38, 0x3C] {
                write_f32(
                    dst.wrapping_add(off) as usize,
                    read_f32(entry.wrapping_add(off) as usize),
                );
            }
            let flags = read_u16(dst.wrapping_add(0x40) as usize)
                | read_u16(entry.wrapping_add(0x40) as usize)
                | 0x2;
            write_u16(dst.wrapping_add(0x40) as usize, flags);
        }
        2 => {
            let target_key = read_f32(entry.wrapping_add(0x14) as usize);
            let mut idx = 0u32;
            while idx < 16 {
                let item = table_base.wrapping_add((idx & 0xFF).wrapping_mul(0x44));
                if (read_u16(item.wrapping_add(0x40) as usize) & 0x1) == 0
                    && read_f32(item.wrapping_add(0x14) as usize) == target_key
                {
                    break;
                }
                idx += 1;
            }
            if (idx & 0xFF) >= 0x10 {
                idx = platform::call4(0x8007_D5B0, this, entry, slot, group);
            }
            let dst = table_base.wrapping_add((idx & 0xFF).wrapping_mul(0x44));
            let biased = read_f32(0x8042_BE08) + read_f32(entry.wrapping_add(0x04) as usize);
            let quantized = ((biased as i32) as i16) as f32;
            write_f32(dst.wrapping_add(0x04) as usize, quantized);
            for &off in &[0x08u32, 0x0C, 0x10, 0x14, 0x30, 0x34, 0x38, 0x3C] {
                write_f32(
                    dst.wrapping_add(off) as usize,
                    read_f32(entry.wrapping_add(off) as usize),
                );
            }
            let flags = read_u16(dst.wrapping_add(0x40) as usize)
                | read_u16(entry.wrapping_add(0x40) as usize)
                | 0x1;
            write_u16(dst.wrapping_add(0x40) as usize, flags);
        }
        4 => {
            let target_key = read_f32(entry.wrapping_add(0x2C) as usize);
            let mut idx = 0u32;
            while idx < 16 {
                let item = table_base.wrapping_add((idx & 0xFF).wrapping_mul(0x44));
                if (read_u16(item.wrapping_add(0x40) as usize) & 0x2) == 0
                    && read_f32(item.wrapping_add(0x2C) as usize) == target_key
                {
                    break;
                }
                idx += 1;
            }
            if (idx & 0xFF) >= 0x10 {
                idx = platform::call4(0x8007_D770, this, entry, slot, group);
            }
            let dst = table_base.wrapping_add((idx & 0xFF).wrapping_mul(0x44));
            for &off in &[0x18u32, 0x20, 0x24, 0x28, 0x2C, 0x30, 0x34, 0x38, 0x3C] {
                write_f32(
                    dst.wrapping_add(off) as usize,
                    read_f32(entry.wrapping_add(off) as usize),
                );
            }
            let flags = read_u16(dst.wrapping_add(0x40) as usize)
                | read_u16(entry.wrapping_add(0x40) as usize)
                | 0x2;
            write_u16(dst.wrapping_add(0x40) as usize, flags);
        }
        5 => {
            let target_key = read_f32(entry.wrapping_add(0x2C) as usize);
            let mut idx = 0u32;
            while idx < 16 {
                let item = table_base.wrapping_add((idx & 0xFF).wrapping_mul(0x44));
                if (read_u16(item.wrapping_add(0x40) as usize) & 0x1) == 0
                    && read_f32(item.wrapping_add(0x2C) as usize) == target_key
                {
                    break;
                }
                idx += 1;
            }
            if (idx & 0xFF) >= 0x10 {
                idx = platform::call4(0x8007_D770, this, entry, slot, group);
            }
            let dst = table_base.wrapping_add((idx & 0xFF).wrapping_mul(0x44));
            let biased = read_f32(0x8042_BE08) + read_f32(entry.wrapping_add(0x1C) as usize);
            let quantized = ((biased as i32) as i16) as f32;
            write_f32(dst.wrapping_add(0x1C) as usize, quantized);
            for &off in &[0x20u32, 0x24, 0x28, 0x2C, 0x30, 0x34, 0x38, 0x3C] {
                write_f32(
                    dst.wrapping_add(off) as usize,
                    read_f32(entry.wrapping_add(off) as usize),
                );
            }
            let flags = read_u16(dst.wrapping_add(0x40) as usize)
                | read_u16(entry.wrapping_add(0x40) as usize)
                | 0x1;
            write_u16(dst.wrapping_add(0x40) as usize, flags);
        }
        _ => {}
    }
}

/// Tail-branches to the layer reset with the layer object at `this + 0x3E0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for 0x80045F20.
/// - Evidence: `work/dol/main.elf` at `0x80045F20..0x80045F28` (8 bytes).
///   The listed word `0x80045F18` and the word at `0x80045F1C` are zero
///   padding, so the body starts at `0x80045F20`.
/// - observed: `addi r3,r3,0x3E0` immediately followed by `b 0x8007F900`; the
///   sibling thunk at `0x80045F30` adds the same offset and branches to
///   `0x8007FDA0`. No `bl` in `main.dol` targets either thunk.
///
/// # Arguments
/// - `this`: owner whose layer object at `+0x3E0` is reset.
///
/// # Returns
/// The value `0x8007F900` returns, passed through as a tail branch does.
///
/// # Safety
/// `this` must be live and `this + 0x3E0` must be the layer object the reset
/// expects.
///
/// # Confidence
/// high - both instructions are literal and the argument is the only register
/// the branch does not touch.
pub unsafe fn forward_to_d_bg_ctr_entry_80045f20(this: usize) -> u32 {
    platform::call1(0x8007_f900, this.wrapping_add(0x3e0) as u32)
}

/// Tail-dispatches vtable entry `+0x28` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80040bc0`, extent 16 bytes, ending at `0x80040bcc`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x28(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x28`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn forward_member18_vslot28_80040bc0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x14` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800471e0`, extent 16 bytes, ending at `0x800471ec`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x14(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x14`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn forward_member18_vslot14_800471e0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80047430`, extent 16 bytes, ending at `0x8004743c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x18(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x18`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn forward_member18_vslot18_80047430(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x10` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80047470`, extent 16 bytes, ending at `0x8004747c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x10(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x10`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn forward_member18_vslot10_80047470(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x28` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8004a2b0`, extent 16 bytes, ending at `0x8004a2bc`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x28(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x28`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn forward_member18_vslot28_8004a2b0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800591f0`, extent 16 bytes, ending at `0x800591fc`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0xc(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0xc`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn forward_member18_vslot0c_800591f0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800675f0`, extent 16 bytes, ending at `0x800675fc`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0xc(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0xc`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn forward_member18_vslot0c_800675f0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x20` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800676f0`, extent 16 bytes, ending at `0x800676fc`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x20(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x20`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn forward_member18_vslot20_with_arg_800676f0(this: usize, arg: u32) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call2(f, member as u32, arg)
}

/// Returns `1`.
///
/// # Original (untabled)
/// - `0x80040AD0`, extent 8 bytes, ending at `bclr 20,0` at `0x80040AD4`.
/// - observed: `li r3,1`.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - literal.
pub unsafe fn return_1_80040ad0() -> u32 {
    1
}

/// Returns `1`.
///
/// # Original (untabled)
/// - `0x80040AE0`, extent 8 bytes, ending at `bclr 20,0` at `0x80040AE4`.
/// - observed: `li r3,1`.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - literal.
pub unsafe fn return_1_80040ae0() -> u32 {
    1
}

/// Tail-calls `0x80199FB0(this)`.
///
/// # Original (untabled)
/// - `0x80057ED0`, extent 4 bytes, the single `b 0x80199FB0`.
/// - observed: unconditional tail branch.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_to_publish_cue_first_free_row_80057ed0(this: usize) -> u32 {
    crate::platform::call1(0x8019_9FB0, this as u32)
}

/// Sign-extends `r5` then tail-calls `0x8019A1F0(this, arg, extsh(arg2))`.
///
/// # Original (untabled)
/// - `0x80057F50`, extent 8 bytes, ending at `b 0x8019A1F0` at `0x80057F54`.
/// - observed: `extsh r5,r5; b 0x8019A1F0`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_to_publish_cue_first_free_row_kind1_80057f50(this: usize, arg1: u32, arg2: u32) -> u32 {
    crate::platform::call3(0x8019_A1F0, this as u32, arg1, (arg2 as i16) as u32)
}

/// Tail-calls `0x8019A0A0(this)`.
///
/// # Original (untabled)
/// - `0x80057FC0`, extent 4 bytes, the single `b 0x8019A0A0`.
/// - observed: unconditional tail branch.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_to_publish_cue_reuse_row_80057fc0(this: usize) -> u32 {
    crate::platform::call1(0x8019_A0A0, this as u32)
}

/// Sign-extends `r5` then tail-calls `0x8019A310(this, arg, extsh(arg2))`.
///
/// # Original (untabled)
/// - `0x80058040`, extent 8 bytes, ending at `b 0x8019A310` at `0x80058044`.
/// - observed: `extsh r5,r5; b 0x8019A310`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_to_sndobjctply_holdsound_unsigned_long_short_unsigne_80058040(this: usize, arg1: u32, arg2: u32) -> u32 {
    crate::platform::call3(0x8019_A310, this as u32, arg1, (arg2 as i16) as u32)
}

/// Forwards to `vtable[0x28]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x80059190`, extent 28 bytes, ending at `bcctr 20,0` at `0x800591A8`.
/// - observed: same thunk as [`forward_member08_vslot28_with_arg04_800181f0`].
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot28_with_arg04_80059190(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x28) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Forwards to `vtable[0x2C]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x800591B0`, extent 28 bytes, ending at `bcctr 20,0` at `0x800591C8`.
/// - observed: same thunk with slot `0x2C`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot2c_with_arg04_800591b0(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x2C) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Forwards to `vtable[0x30]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x800591D0`, extent 28 bytes, ending at `bcctr 20,0` at `0x800591E8`.
/// - observed: same thunk with slot `0x30`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot30_with_arg04_800591d0(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x30) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Tail-calls `0x800619C0(this)`.
///
/// # Original (untabled)
/// - `0x80061AF0`, extent 4 bytes, the single `b 0x800619C0`.
/// - observed: unconditional tail branch.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_to_800619c0_80061af0(this: usize) -> u32 {
    crate::platform::call1(0x8006_19C0, this as u32)
}

/// Tail-calls `0x80064F50(this, 0)`.
///
/// # Original (untabled)
/// - `0x80062800`, extent 8 bytes, ending at `b 0x80064F50` at `0x80062804`.
/// - observed: `li r4,0; b 0x80064F50`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_to_d_actor_actor_scr_out_check_80062800(this: usize) -> u32 {
    crate::platform::call2(0x8006_4F50, this as u32, 0)
}

/// Clamps `+0x648` to `min(16.0, *(f32*)(this + 0x64C))`.
///
/// # Original (untabled)
/// - `0x80063090`, extent 28 bytes, ending at `bclr 20,0` at `0x800630A8`.
/// - observed: `lfs f1,0xffff8a48(r2)` (`16.0`), `lfs f0,0x64c(r3)`,
///   `stfs f1,0x648(r3)`, `fcmpo cr0,f1,f0`, `bclr 4,1` (return unless
///   `f1 > f0`), `stfs f0,0x648(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the r2 constant `0x8042BAC8` reads `0x41800000` (16.0).
pub unsafe fn clamp_limit_648_80063090(this: usize) {
    let obj80063090 = Obj80063090::at(this);
    let limit = obj80063090.unk_64c();
    obj80063090.set_unk_648(16.0);
    if 16.0 > limit {
        obj80063090.set_unk_648(limit);
    }
}

/// Returns `1`.
///
/// # Original (untabled)
/// - `0x80063BB0`, extent 8 bytes, ending at `bclr 20,0` at `0x80063BB4`.
/// - observed: `li r3,1`.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - literal.
pub unsafe fn return_1_80063bb0() -> u32 {
    1
}

/// Tail-calls `0x80063960(this, byte@+0x3DC)`.
///
/// # Original (untabled)
/// - `0x80063C00`, extent 8 bytes, ending at `b 0x80063960` at `0x80063C04`.
/// - observed: `lbz r4,0x3dc(r3); b 0x80063960`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn da_spin_child_base_execute_state_search_id(this: usize) -> u32 {
    let obj80063_b60 = Obj80063B60::at(this);
    let value = obj80063_b60.unk_3dc() as u32;
    crate::platform::call2(0x8006_3960, this as u32, value)
}

/// Forwards to `vtable[0xE4]` of the holder at `+0x60`.
///
/// # Original (untabled)
/// - `0x80063C10`, extent 16 bytes, ending at `bcctr 20,0` at `0x80063C1C`.
/// - observed: `lwz r12,0x60(r3); lwz r12,0xe4(r12); mtspr ctr,r12; bcctr`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn da_spin_child_base_initialize_state_move(this: usize) -> u32 {
    let obj80063_c10 = Obj80063C10::at(this);
    let holder = obj80063_c10.unk_60() as usize;
    let holder_view = RecDaSpinChildBaseInitializeStateMove::at(holder);
    let method = holder_view.unk_e4() as usize;
    crate::platform::call1(method, this as u32)
}

/// Empty virtual method: returns immediately.
///
/// # Original (untabled)
/// - `0x80063C20`, extent 4 bytes, the single `bclr 20,0`.
/// - observed: `bclr 20,0`.
///
/// # Returns
/// `r3` passes through unchanged.
///
/// # Confidence
/// high - literal.
pub unsafe fn da_spin_child_base_finalize_state_move() {}

/// Forwards to `vtable[0x18]` of the holder at `+0x394`, passing `this + 0x394`.
///
/// # Original (untabled)
/// - `0x800675C0`, extent 16 bytes, ending at `bcctr 20,0` at `0x800675CC`.
/// - observed: `lwzu r12,0x394(r3); lwz r12,0x18(r12); mtspr ctr,r12; bcctr`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_subobject394_vslot18_800675c0(this: usize) -> u32 {
    let object = this + 0x394;
    let holder = crate::platform::read_u32(object) as usize;
    let holder_view = Obj800675c0::at(holder);
    let method = holder_view.unk_18() as usize;
    crate::platform::call1(method, object as u32)
}

/// Forwards to `vtable[0x28]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x80067690`, extent 28 bytes, ending at `bcctr 20,0` at `0x800676A8`.
/// - observed: same thunk as [`forward_member08_vslot28_with_arg04_800181f0`].
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot28_with_arg04_80067690(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x28) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Forwards to `vtable[0x2C]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x800676B0`, extent 28 bytes, ending at `bcctr 20,0` at `0x800676C8`.
/// - observed: same thunk with slot `0x2C`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot2c_with_arg04_800676b0(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x2C) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Forwards to `vtable[0x30]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x800676D0`, extent 28 bytes, ending at `bcctr 20,0` at `0x800676E8`.
/// - observed: same thunk with slot `0x30`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot30_with_arg04_800676d0(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x30) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Returns `1` when `*(f32*)(this + 0x1530) > *(f32*)(other + 0x1530)`.
///
/// # Original (untabled)
/// - `0x8007CA30`, extent 24 bytes, ending at `bclr 20,0` at `0x8007CA44`.
/// - observed: `lfs f1,0x1530(r3); lfs f0,0x1530(r4); fcmpo cr0,f1,f0;
///   mfcr r3; rlwinm r3,r3,2,31,31` (rotate 2, mask LSB extracts CR0[GT]).
///
/// # Returns
/// `1` for greater-than, else `0`.
///
/// # Confidence
/// high - operand order and bit extraction are literal.
pub unsafe fn test_field_1530_greater_8007ca30(this: usize, other: usize) -> u32 {
    let obj8007_ca30 = Obj8007CA30::at(this);
    let other_view = Obj8007CA30Other::at(other);
    let a = obj8007_ca30.unk_1530();
    let b = other_view.unk_1530();
    if a > b { 1 } else { 0 }
}

/// Returns `1` when `*(f32*)(this + 0x1530) < *(f32*)(other + 0x1530)`.
///
/// # Original (untabled)
/// - `0x8007CA50`, extent 24 bytes, ending at `bclr 20,0` at `0x8007CA64`.
/// - observed: same loads, `mfcr r3; rlwinm r3,r3,1,31,31` (rotate 1 extracts
///   CR0[LT]).
///
/// # Returns
/// `1` for less-than, else `0`.
///
/// # Confidence
/// high - literal.
pub unsafe fn test_field_1530_less_8007ca50(this: usize, other: usize) -> u32 {
    let obj8007_ca30 = Obj8007CA30::at(this);
    let other_view = Obj8007CA30Other::at(other);
    let a = obj8007_ca30.unk_1530();
    let b = other_view.unk_1530();
    if a < b { 1 } else { 0 }
}

/// Reports `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80040DD0`.
/// - Address: `0x80040DD0`, extent `0x8` bytes, ending at the `bclr 20,0` at
///   `0x80040DD4`; the data-word site is `0x80040DD8..0x80040DDC` (two zero
///   words) and the next entry starts at `0x80040DE0`.
/// - Observed: `li r3,1` / `bclr`. No register is read, so this is the
///   constant-true predicate of its vtable.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - the immediate and the return are literal.
pub unsafe fn return_1_80040dd0() -> u32 {
    1
}

/// This-adjustor thunk: tail-dispatches `vtable[0x2C]` of the sub-object at
/// `this + 0x18`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80058900`.
/// - Address: `0x80058900`, extent `0x10` bytes, ending at the `bcctr 20,0` at
///   `0x8005890C`; the next word (`0x80058910`, `stwu`) starts a real body, so
///   there is no data-word site.
/// - Observed: `lwzu r12,0x18(r3)` loads the sub-object's vtable word and sets
///   the receiver to `this+0x18`; slot `+0x2C`; `bcctr`. `r4` is not read.
///
/// # Arguments
/// * `this` - outer object; only `+0x18` is read.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_subobject18_vslot2c_80058900(this: u32) -> u32 {
    let interface = this + 0x18;
    let vtable = crate::platform::read_u32(interface as usize);
    crate::platform::call1(
        crate::platform::read_u32(vtable as usize + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize,
        interface,
    )
}

/// Writes zero through `out` and returns nothing.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80059180`.
/// - Address: `0x80059180`, extent `0xC` bytes, ending at the `bclr 20,0` at
///   `0x80059188`; the data-word site is `0x8005918C` (one zero word) and the
///   next entry starts at `0x80059190`.
/// - Observed: `li r0,0` / `stw r0,0x0(r4)` / `bclr`; `r3` is never touched.
///
/// # Arguments
/// * `_this` - incoming `r3`, never read.
/// * `out` - first word of the `r4` block; receives `0`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - three literal instructions.
pub unsafe fn clear_word_80059180(_this: u32, out: u32) {
    crate::platform::write_u32(out as usize, 0);
}

/// This-adjustor thunk: tail-dispatches `vtable[0x1C]` of the sub-object at
/// `this + 0x18`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80059200`.
/// - Address: `0x80059200`, extent `0x10` bytes, ending at the `bcctr 20,0` at
///   `0x8005920C`; the next word (`0x80059210`) is the sibling thunk, so there
///   is no data-word site.
/// - Observed: `lwzu r12,0x18(r3)`, `lwz r12,0x1c(r12)`, `mtspr ctr`, `bcctr`;
///   the receiver is `this+0x18`.
///
/// # Arguments
/// * `this` - outer object; only `+0x18` is read.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_subobject18_vslot1c_80059200(this: u32) -> u32 {
    let interface = this + 0x18;
    let vtable = crate::platform::read_u32(interface as usize);
    crate::platform::call1(
        crate::platform::read_u32(vtable as usize + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize,
        interface,
    )
}

/// This-adjustor thunk: tail-dispatches `vtable[0x20]` of the sub-object at
/// `this + 0x18`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80059210`.
/// - Address: `0x80059210`, extent `0x10` bytes, ending at the `bcctr 20,0` at
///   `0x8005921C`; the next word (`0x80059220`) is the third sibling, so there
///   is no data-word site.
/// - Observed: same shape as [`forward_subobject18_vslot1c_80059200`] with slot `+0x20`.
///
/// # Arguments
/// * `this` - outer object; only `+0x18` is read.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_subobject18_vslot20_80059210(this: u32) -> u32 {
    let interface = this + 0x18;
    let vtable = crate::platform::read_u32(interface as usize);
    crate::platform::call1(
        crate::platform::read_u32(vtable as usize + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize,
        interface,
    )
}

/// This-adjustor thunk: tail-dispatches `vtable[0x24]` of the sub-object at
/// `this + 0x18`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80059220`.
/// - Address: `0x80059220`, extent `0x10` bytes, ending at the `bcctr 20,0` at
///   `0x8005922C`; the next word (`0x80059230`, `stwu`) starts a real body, so
///   there is no data-word site.
/// - Observed: byte-identical to [`forward_subobject18_vslot24_80067700`]. The following entry
///   (`0x80059230`) is the descriptor form of the same family (`addi
///   r12,r5,0x24` then `bl 0x802DCBFC`), which fixes the reading of this body
///   as a pure vtable tail call, not a dispatcher client.
///
/// # Arguments
/// * `this` - outer object; only `+0x18` is read.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions plus the neighbouring descriptor thunk.
pub unsafe fn forward_subobject18_vslot24_80059220(this: u32) -> u32 {
    let interface = this + 0x18;
    let vtable = crate::platform::read_u32(interface as usize);
    crate::platform::call1(
        crate::platform::read_u32(vtable as usize + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize,
        interface,
    )
}

/// Reports `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800621B0`.
/// - Address: `0x800621B0`, extent `0x8` bytes, ending at the `bclr 20,0` at
///   `0x800621B4`; the data-word site is `0x800621B8..0x800621BC` (two zero
///   words) and the next entry starts at `0x800621C0`.
/// - Observed: `li r3,0` / `bclr`; the constant-false predicate twin of
///   [`return_1_80040dd0`]. No register is read.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - the immediate and the return are literal.
pub unsafe fn return_0_800621b0() -> u32 {
    0
}

/// Tail-dispatches `vtable[0x18]` of the sub-object held at `this + 0x7C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800675D0`.
/// - Address: `0x800675D0`, extent `0x14` bytes, ending at the `bcctr 20,0` at
///   `0x800675E0`; the data-word site is `0x800675E4..0x800675EC` (three zero
///   words) and the next entry starts at `0x800675F0`.
/// - Observed: `lwz r3,0x7c(r3)` / `lwz r12,0x0(r3)` / `lwz r12,0x18(r12)` /
///   `mtspr ctr` / `bcctr`; the receiver is the sub-object, `r4` is not read.
///
/// # Arguments
/// * `this` - outer object; only `+0x7C` is read.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - three literal loads and the `bcctr`.
pub unsafe fn forward_member7c_vslot18_800675d0(this: u32) -> u32 {
    let obj80034700 = Obj80034700::at(this as usize);
    let object = obj80034700.unk_7c();
    let vtable = crate::platform::read_u32(object as usize);
    crate::platform::call1(
        crate::platform::read_u32(vtable as usize + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize,
        object,
    )
}

/// This-adjustor thunk: tail-dispatches `vtable[0x14]` of the sub-object at
/// `this + 0x18`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80067600`.
/// - Address: `0x80067600`, extent `0x10` bytes, ending at the `bcctr 20,0` at
///   `0x8006760C`; the next word (`0x80067610`) is the sibling thunk, so there
///   is no data-word site.
/// - Observed: `lwzu r12,0x18(r3)`, slot `+0x14`, `bcctr`; receiver
///   `this+0x18`.
///
/// # Arguments
/// * `this` - outer object; only `+0x18` is read.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_subobject18_vslot14_80067600(this: u32) -> u32 {
    let interface = this + 0x18;
    let vtable = crate::platform::read_u32(interface as usize);
    crate::platform::call1(
        crate::platform::read_u32(vtable as usize + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize,
        interface,
    )
}

/// This-adjustor thunk: tail-dispatches `vtable[0x2C]` of the sub-object at
/// `this + 0x18`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80067610`.
/// - Address: `0x80067610`, extent `0x10` bytes, ending at the `bcctr 20,0` at
///   `0x8006761C`; the next word (`0x80067620`, `stwu`) starts a real body, so
///   there is no data-word site.
/// - Observed: `lwzu r12,0x18(r3)`, slot `+0x2C`, `bcctr`; byte-identical to
///   [`forward_subobject18_vslot2c_80058900`], receiver `this+0x18`.
///
/// # Arguments
/// * `this` - outer object; only `+0x18` is read.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_subobject18_vslot2c_80067610(this: u32) -> u32 {
    let interface = this + 0x18;
    let vtable = crate::platform::read_u32(interface as usize);
    crate::platform::call1(
        crate::platform::read_u32(vtable as usize + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize,
        interface,
    )
}

/// Writes zero through `out` and returns nothing.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80067680`.
/// - Address: `0x80067680`, extent `0xC` bytes, ending at the `bclr 20,0` at
///   `0x80067688`; the data-word site is `0x8006768C` (one zero word) and the
///   next entry starts at `0x80067690`.
/// - Observed: `li r0,0` / `stw r0,0x0(r4)` / `bclr`, byte-identical to
///   [`clear_word_80059180`]; `r3` is never touched.
///
/// # Arguments
/// * `_this` - incoming `r3`, never read.
/// * `out` - first word of the `r4` block; receives `0`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - three literal instructions.
pub unsafe fn clear_word_80067680(_this: u32, out: u32) {
    crate::platform::write_u32(out as usize, 0);
}

/// This-adjustor thunk: tail-dispatches `vtable[0x24]` of the sub-object at
/// `this + 0x18`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80067700`.
/// - Address: `0x80067700`, extent `0x10` bytes, ending at the `bcctr 20,0` at
///   `0x8006770C`; the next word (`0x80067710`, `stwu`) starts a real body, so
///   there is no data-word site.
/// - Observed: `lwzu r12,0x18(r3)`, slot `+0x24`, `bcctr`; byte-identical to
///   [`forward_subobject18_vslot24_80059220`], receiver `this+0x18`.
///
/// # Arguments
/// * `this` - outer object; only `+0x18` is read.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_subobject18_vslot24_80067700(this: u32) -> u32 {
    let interface = this + 0x18;
    let vtable = crate::platform::read_u32(interface as usize);
    crate::platform::call1(
        crate::platform::read_u32(vtable as usize + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize,
        interface,
    )
}
