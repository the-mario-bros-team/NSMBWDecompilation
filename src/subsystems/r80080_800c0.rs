//! Staging lane `0x80080000..0x800C0000`.
//!
//! The course-resource translations that used to live here were promoted to
//! semantic modules long ago; the table below records where they went. Since
//! Phase 1.5 the same file is also the address-partitioned staging area for
//! untabled `main.dol` bodies in this range: functions that are reached only
//! from data words, have no `functions.tsv` row and therefore never get a
//! ledger row. Each carries a full `# Original (untabled)` block.
//!
//! # Where the promoted functions went
//!
//! Stage runtime - the BG manager, BG scene, tile buffers and the course-file
//! parser - is in [`crate::game::stage`]:
//!
//! | address | name |
//! |---|---|
//! | `0x800813F0` | [`crate::game::stage::unit_name`] |
//! | `0x80081410` | [`crate::game::stage::copy_unit_names`] |
//! | `0x800814D0` | [`crate::game::stage::load_bg_units`] |
//! | `0x800816A0` | [`crate::game::stage::create_bg_unit_models`] |
//! | `0x80081780` | [`crate::game::stage::refresh_bg_unit_models`] |
//! | `0x80081800` | [`crate::game::stage::init_stage_resources`] |
//! | `0x80081850` | [`crate::game::stage::bg_unit_model`] |
//! | `0x80081870` | [`crate::game::stage::bg_unit_u16`] |
//! | `0x80081890` | [`crate::game::stage::bg_unit_mesh_offset`] |
//! | `0x80081BE0` | [`crate::game::stage::is_current_stage_unit`] |
//! | `0x80081D20` | [`crate::game::stage::create_bg_scene`] |
//! | `0x80081F40` | [`crate::game::stage::alloc_tile_buffers`] |
//! | `0x80082050` | [`crate::game::stage::free_tile_buffers`] |
//! | `0x800820D0` | [`crate::game::stage::free_tile_buffer`] |
//! | `0x8008DFF0` | [`crate::game::stage::parse_course_file`] |
//!
//! Course-data decoding - the bgdat layer readers and the object-id tables -
//! is in [`crate::resource::course`]:
//!
//! | address | name |
//! |---|---|
//! | `0x800818B0` | [`crate::resource::course::bg_layer_data`] |
//! | `0x800818E0` | [`crate::resource::course::object_id_table_entry`] |
//! | `0x80081900` | [`crate::resource::course::object_id_in_list`] |
//! | `0x80081BA0` | [`crate::resource::course::is_special_object_id`] |
//! | `0x80082120` | [`crate::resource::course::bg_layer_u16`] |
//!
//! # Staged untabled bodies
//!
//! The Phase 1.5 slice `work/phase15/slices/s05.tsv` covers 28 data-referenced
//! starts in this range. Lane P5 wrote fifteen verified starts below; the rest
//! were skipped as large jump-table dispatchers, float-heavy collision
//! helpers or (for `0x8008C1A0` and `0x80092EA0`) exact copies of a sibling
//! destructor already staged here. Lane P6 appended fifteen more from
//! `work/phase15/slices/s06.tsv` (`0x80098140..0x800B03E0`); its skipped starts
//! are recorded in `work/phase15/lane-P6.md`. Lane P7 appended fourteen more
//! from `work/phase15/slices/s07.tsv` (`0x800B0840..0x800C7200`), including
//! starts just past `0x800C0000`, which no other range module covers; its
//! skipped starts are recorded in `work/phase15/lane-P7.md`. Other Phase 1.5
//! lanes append their own starts in the same range. The bodies use `r3` as the object,
//! `r4` as the caller's second word (usually a delete flag) and call their
//! callees at the original addresses, so no signature can drift.
//!
//! Lane P97 appended `0x8009DA80` from the refreshed `work/phase15/w2/w01.tsv`;
//! its skipped starts are recorded in `work/phase15/lane-P97.md`.
//!
//! # Still unknown
//!
//! The promoted table's open questions are field/table semantics, recorded in
//! the destination docs (`# Confidence` blocks) and in
//! `docs/COVERAGE_r80080_800c0.md`:
//!
//! * the unit of `SECTION_DIVISORS` (`0x802F00F8`);
//! * the meaning of the object-id table at `0x802EF934` and the list at
//!   `0x802EF900`;
//! * the not-yet-reconstructed constructors `0x80081070` / `0x80082160` that
//!   make `create_bg_scene` `partial`.
//!
//! Ledger rows for the promoted addresses point at their semantic files; see
//! `ledger/agents/r80080_800c0.csv`. The untabled bodies below have no ledger
//! row by design.

use crate::game::layouts::{Dat802f0420, Dat802f0458, Dat8042c560, Obj80097b30Table, Obj800a79a0This, Obj800aaf80Table, Obj800b59b0This};
use crate::game::layouts::{Obj8008a770, Obj8008cc50, Obj80095950Slot, Obj80097b30Band, Obj800a79a0, Obj800b1100, Obj800b1100Slot, Obj800b32e0, Obj800b32e0This, Obj800b4ca0, Obj800b6520, Obj800b66f0Block, Obj800b6790Block, Obj800bbf70, Obj800bca60Position, Obj800bff90};
use crate::game::layouts::{DAcPy, DActor, DCapture, DCc, DDarkMask, DEffIceFrag, DEffWaterSplash, DEn, DEnBoss, DEnBossKoopaJrBase, DEnJrClownBase, DEnemyCarry, DIggyWanKusariPiece, DKADr, DMaskMng, DNandThread, DaPlBase, EGGCpuTexture, Obj8008fd20Effect, HeapAllocatorRec, M3dBmdl, Nw4rG3dResNode, Obj80081e90, Obj800834d0, Obj800882e0, Obj800882e0Actor, Obj800882e0Object, Obj80088dd0, Obj8008a690, Obj8008a6b0, Obj8008b110, Obj8008b2f0, Obj8008b520, Obj8008b520Display, Obj8008e890, Obj8008e890Record, Obj8008ef30, Obj8008f750, Obj8008fd20Object, Obj800903c0, Obj80091230, Obj80092cb0, Obj80092da0, Obj80092db0, Obj80093440, Obj80095950, Obj80095950Object, Obj80095950Second, Obj80097800, Obj80097b30, Obj80098120, Obj80098140, Obj800981c0, Obj80098230, Obj80098250, Obj80098270, Obj8009a9c0, Obj8009da80, Obj8009da80Holder, Obj8009e750, Obj8009ebf0, Obj8009edb0, Obj8009efd0, Obj8009f310, Obj800a2590, Obj800a2bf0, Obj800a2bf0Other, Obj800a2bf0ThisFields, Obj800a2d20, Obj800a6810, Obj800a6810Owner, Obj800a7170, Obj800a76e0, Obj800a7740, Obj800aaf80, Obj800aaf80Owner, Obj800b04d0, Obj800b0800Context, Obj800b0800Inner, Obj800b0800Owner, Obj800b0840, Obj800b0840Actor, Obj800b0840Chain, Obj800b0840Holder, Obj800b0840Record, Obj800b2030, Obj800b2030Inner, Obj800b21e0, Obj800b21f0, Obj800b2720, Obj800b2790, Obj800b27b0, Obj800b27d0, Obj800b2d20, Obj800b32e0Object, Obj800b48f0Object, Obj800b4ca0Context, Obj800b4ca0Owner, Obj800b4ca0Record, Obj800b66f0, Obj800b66f0Child, Obj800b6790, Obj800b6790Child, Obj800b76e0, Obj800b76e0Base, Obj800b7970, Obj800b7970Base, Obj800b9e40, Obj800b9e40Obj, Obj800bc070, Obj800bca60, Obj800c7220, Obj800c72b0, Obj800cc8e0, Obj800cca40, Obj800cca80, Obj800ccd00, Obj800ccd60, Obj800cd060, Obj800d4e90};
use crate::platform::{self, read_f32, read_u8, read_u16, read_u32, write_f32, write_u8, write_u16, write_u32, GuestLocal, call0, call1, call2, call3, call4, call5, call6};

/// Dispatches a typed element wrapper to the shared six-word sub-object
/// builder when the resolved type is in `0x160..=0x165`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800866C0`; reached from the
///   data word at `0x80310660`.
/// - Address: `0x800866C0`, extent 132 bytes, ending at the `blr` at
///   `0x80086740`.
/// - Table: word at `0x80310660` (single pointer site in slice s05).
/// - Observed: `stwu r1,-0x20(r1)`; `mflr r0`; save `r31`/`r30`/`r29`;
///   `r29 = r3`, `r30 = r4`, `r31 = r5`; `bl 0x80085E80` with the entry
///   registers; `bl 0x80085E40` with `(r3,r4,r5) = (r29,r30,r31)`; mask the
///   result to `u16`; `blt`/`bgt` skip unless the value is `0x160..=0x165`;
///   then `bl 0x80086EC0` with `r5 = 0x80310460`, `r6 = 6`, `r7 = r31`.
///
/// # Arguments
/// * `this` - wrapper object passed straight to both helpers.
/// * `arg4` - second helper word (entry `r4`).
/// * `arg5` - third helper word (entry `r5`); also the `r7` payload.
///
/// # Returns
/// The helper result when the type is dispatched, otherwise the `0x80085E40`
/// type word still in `r3`.
///
/// # Confidence
/// medium - every call, register and range test is literal; the semantic
/// meaning of the type word is inferred only from its role as a selector.
pub unsafe fn randomise_tile_in_range_160_165_800866c0(this: u32, arg4: u32, arg5: u32) -> u32 {
    platform::call3(0x8008_5E80, this, arg4, arg5);
    let kind = platform::call3(0x8008_5E40, this, arg4, arg5);
    let selector = kind & 0xFFFF;
    if (0x160..=0x165).contains(&selector) {
        platform::call5(0x8008_6EC0, this, arg4, 0x8031_0460, 6, arg5)
    } else {
        kind
    }
}

/// Deleting destructor for one `0x8016A030` element-wrapper subclass.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008BF50`; reached from the
///   data word at `0x80310CB8`.
/// - Address: `0x8008BF50`, extent 96 bytes, ending at the `blr` at
///   `0x8008BFAC`.
/// - Table: word at `0x80310CB8` (single pointer site in slice s05).
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `cmpwi r3,0`; `beq` the
///   epilogue; `li r4,0`; `bl 0x8016A030`; `cmpwi r4,0`; `ble` skips the
///   delete; `mr r3,this`; `bl 0x802B9280`; epilogue returns `r3 = this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only when this is positive.
///
/// # Returns
/// `this`, as the original leaves it in `r3`.
///
/// # Confidence
/// medium - every branch and call is literal; that `0x8016A030` is the base
/// destructor is known from its own translated body.
pub unsafe fn destroy_object_8008bf50(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
    }
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Deleting destructor for a second `0x8016A030` element-wrapper subclass.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008BFC0`; reached from the
///   data word at `0x80310CD8`.
/// - Address: `0x8008BFC0`, extent 100 bytes, ending at the `blr` at
///   `0x8008C020`.
/// - Table: word at `0x80310CD8` (single pointer site in slice s05).
/// - Observed: the same shape as `0x8008BF50`: `cmpwi r3,0` skips everything;
///   `li r4,0`; `bl 0x8016A030`; `cmpwi r4,0`; `ble` skips
///   `bl 0x802B9280`; the epilogue returns `this`. The listing carries three
///   consecutive `beq` tests on the same `this`; the extra two are redundant.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only when this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - the branch/call shape is literal and identical to `0x8008BF50`.
pub unsafe fn destroy_object_8008bfc0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
    }
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Deleting destructor for a third `0x8016A030` element-wrapper subclass.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008C030`; reached from the
///   data word at `0x80310CFC`.
/// - Address: `0x8008C030`, extent 100 bytes, ending at the `blr` at
///   `0x8008C090`.
/// - Table: word at `0x80310CFC` (single pointer site in slice s05).
/// - Observed: `cmpwi r3,0`; `beq` the epilogue; `li r4,0`;
///   `bl 0x8016A030`; `cmpwi r4,0`; `ble` skips `bl 0x802B9280`; epilogue
///   returns `this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only when this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - literal branches, offsets and calls.
pub unsafe fn destroy_object_8008c030(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
    }
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Deleting destructor that first releases the embedded child at `this + 8`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008C0B0`; reached from the
///   data word at `0x80310D48`.
/// - Address: `0x8008C0B0`, extent 116 bytes, ending at the `blr` at
///   `0x8008C120`.
/// - Table: word at `0x80310D48` (single pointer site in slice s05).
/// - Observed: `cmpwi r3,0`; `beq` the epilogue; `li r4,-1`;
///   `addi r3,r3,8`; `bl 0x8016A340`; `cmpwi this,0`; `li r4,0`;
///   `bl 0x8016A030`; `cmpwi r4,0`; `ble` skips `bl 0x802B9280`; the
///   epilogue returns `this`.
///
/// # Arguments
/// * `this` - object whose `+8` child and own storage are released.
/// * `deleting` - the storage is released only when this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - literal; `0x8016A340(this + 8, -1)` is the child destructor with
/// "do not delete", read from that function's own body.
pub unsafe fn destroy_object_8008c0b0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A340, this.wrapping_add(8), 0xFFFF_FFFF);
        platform::call2(0x8016_A030, this, 0);
    }
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Deleting destructor for a fourth `0x8016A030` element-wrapper subclass.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008C130`; reached from the
///   data word at `0x80310D68`.
/// - Address: `0x8008C130`, extent 96 bytes, ending at the `blr` at
///   `0x8008C18C`.
/// - Table: word at `0x80310D68` (single pointer site in slice s05).
/// - Observed: `cmpwi r3,0` skips to the epilogue; `li r4,0`;
///   `bl 0x8016A030`; `cmpwi r4,0`; `ble` skips `bl 0x802B9280`; returns
///   `this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only when this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - literal branches, offsets and calls.
pub unsafe fn destroy_object_8008c130(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
    }
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Deleting destructor that restores a vtable before running the base
/// destructor.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008FDB0`; reached from the
///   data word at `0x80310EE0`.
/// - Address: `0x8008FDB0`, extent 120 bytes, ending at the `blr` at
///   `0x8008FE24`.
/// - Table: word at `0x80310EE0`, the first of a run of 45 code pointers
///   ending at `0x80310F90`; `0x8008FD20` is slot 44 of the same run.
/// - Observed: `cmpwi r3,0`; `beq` the epilogue; `lis r4,0x8033` /
///   `addi r4,-26280` (`0x80329958`) stored at `+0`; `bl 0x8016D4B0`;
///   `cmpwi this,0` then `li r4,0` / `bl 0x802D7B20`;
///   `cmpwi r4,0`; `ble` skips `bl 0x802B9280`; returns `this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only when this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - every store/call is literal; the two extra `this` tests are
/// redundant in the listing and are not repeated.
pub unsafe fn destroy_object_8008fdb0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::write_u32(this as usize, 0x8032_9958);
        platform::call1(0x8016_D4B0, this);
        platform::call2(0x802D_7B20, this, 0);
    }
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Calls virtual slot `+0x14` on each of `this`'s `+0x2D0`-count 0x40-byte
/// sub-objects starting at `+0x80`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800903C0`; reached from the
///   data word at `0x80311334`.
/// - Address: `0x800903C0`, extent 108 bytes, ending at the `blr` at
///   `0x80090428`.
/// - Table: word at `0x80311334`, the fourth of the `0x80311328` run.
/// - Observed: `addi r31,r3,0x80`; `li r30,0`; load `r12 = [r31]`,
///   `r12 = [r12 + 0x14]`, `mtctr`, `bcctr` with `r3 = r31`; then
///   `r31 += 0x40`, `r30 += 1`, compare against `[this + 0x2D0]`, loop while
///   less.
///
/// # Arguments
/// * `this` - owner of the sub-object array.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the stride, count offset and virtual slot are all literal.
pub unsafe fn call_vslot14_on_counted_subobjects_800903c0(this: u32) {
    let obj800903c0 = Obj800903c0::at(this as usize);
    let mut index = 0i32;
    let mut object = this.wrapping_add(0x80);
    // `lwz r0,0x2D0(r29)` is reloaded every pass and compared with `cmpw`.
    while index < obj800903c0.sub_object_count() as i32 {
        let vtable = platform::read_u32(object as usize);
        let method = platform::read_u32(vtable as usize + 0x14);
        platform::call1(method as usize, object);
        object = object.wrapping_add(0x40);
        index += 1;
    }
}

/// Runs the `+0x48` countdown and either marks the `+0x50` state or calls the
/// countdown body.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80091170`; reached from the
///   data word at `0x803114B8`.
/// - Address: `0x80091170`, extent 84 bytes, ending at the `blr` at
///   `0x800911C4`.
/// - Table: word at `0x803114B8`, slot 2 of the `0x803114B0` run.
/// - Observed: `bl 0x80091660`; `lhz r3,0x48(this)`; subtract one; store the
///   halfword; `rlwinm.` on the low 16 bits; if zero store `1` at `+0x50`,
///   otherwise call `0x800913A0(this)`.
///
/// # Arguments
/// * `this` - object owning the countdown and state words.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both paths and the halfword update are literal.
pub unsafe fn tick_countdown_80091170(this: u32) {
    let d_eff_ice_frag = DEffIceFrag::at(this as usize);
    platform::call1(0x8009_1660, this);
    let countdown = d_eff_ice_frag.unk_48().wrapping_sub(1);
    d_eff_ice_frag.set_unk_48(countdown);
    if countdown == 0 {
        d_eff_ice_frag.set_expired(1);
    } else {
        platform::call1(0x8009_13A0, this);
    }
}

/// Calls virtual slot `+0x14` on four 0x0C-byte sub-objects at `this + 0x80`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800911D0`; reached from the
///   data word at `0x803114BC`.
/// - Address: `0x800911D0`, extent 88 bytes, ending at the `blr` at
///   `0x80091224`.
/// - Table: word at `0x803114BC`, slot 3 of the `0x803114B0` run.
/// - Observed: `addi r31,r3,0x80`; `li r30,0`; `lwz r12,0(r31)`;
///   `lwz r12,0x14(r12)`; `mtctr`; `bcctr` with `r3 = r31`; `r31 += 0x0C`;
///   `r30 += 1`; compare with 4 and loop while less.
///
/// # Arguments
/// * `this` - owner of the four sub-objects.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - count, stride and virtual slot are literal.
pub unsafe fn call_vslot14_on_four_subobjects_800911d0(this: u32) {
    let mut index = 0u32;
    let mut object = this.wrapping_add(0x80);
    while index < 4 {
        let vtable = platform::read_u32(object as usize);
        let method = platform::read_u32(vtable as usize + 0x14);
        platform::call1(method as usize, object);
        object = object.wrapping_add(0x0C);
        index += 1;
    }
}

/// If the shared stream singleton changed, calls virtual slot `+0x10` on the
/// four 0x0C-byte sub-objects at `this + 0x80`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80091230`; reached from the
///   data word at `0x803114C0`.
/// - Address: `0x80091230`, extent 108 bytes, ending at the `blr` at
///   `0x80091298`.
/// - Table: word at `0x803114C0`, slot 4 of the `0x803114B0` run.
/// - Observed: `mr r30,r3`; `bl 0x8016A5D0`; `lwz r0,0x74(this)`;
///   `cmpl r0,r3`; `beq` the epilogue; loop `r31 = this + 0x80`,
///   `r12 = [r31]`, `r12 = [r12 + 0x10]`, `bcctr` with `r3 = r31`,
///   `r31 += 0x0C`, four iterations.
///
/// # Arguments
/// * `this` - object whose `+0x74` is compared with the singleton.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the comparison, loop and virtual slot are literal.
pub unsafe fn call_vslot10_on_four_if_heap_changed_80091230(this: u32) {
    let obj80091230 = Obj80091230::at(this as usize);
    let singleton = platform::call1(0x8016_A5D0, this);
    if obj80091230.unk_74() != singleton {
        let mut index = 0u32;
        let mut object = this.wrapping_add(0x80);
        while index < 4 {
            let vtable = platform::read_u32(object as usize);
            let method = platform::read_u32(vtable as usize + 0x10);
            platform::call1(method as usize, object);
            object = object.wrapping_add(0x0C);
            index += 1;
        }
    }
}

/// Derives the two state words at `+0x60`/`+0x64` from the flag word at
/// `+0x44`, then advances the state machine.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80091F60`; reached from the
///   data word at `0x803115F4`.
/// - Address: `0x80091F60`, extent 80 bytes, ending at the `blr` at
///   `0x80091FAC`.
/// - Table: word at `0x803115F4`, slot 1 of the `0x803115F0` run.
/// - Observed: `lwz r0,0x44(this)`; `rlwinm r4,r0,0,28,31` stores the low
///   four bits at `+0x60`; `rlwinm r0,r0,16,31,31` extracts source bit 16
///   and stores it at `+0x64`; `bl 0x80092030`; a non-zero result stores `1`
///   at `+0x50`.
///
/// # Arguments
/// * `this` - object owning the flag and state words.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both masks and the conditional store are literal.
pub unsafe fn unpack_splash_flags_80091f60(this: u32) {
    let d_eff_water_splash = DEffWaterSplash::at(this as usize);
    let flags = d_eff_water_splash.unk_44();
    d_eff_water_splash.set_unk_60(((flags & 0x0F) as i32));
    // `rlwinm r0,r0,16,31,31` keeps bit 16.
    d_eff_water_splash.set_unk_64((flags >> 16) & 1);
    if platform::call1(0x8009_2030, this) != 0 {
        d_eff_water_splash.set_unk_50(1);
    }
}

/// Constructs a 0x2E8-byte stack object, primes four player slots and tears the
/// object down again.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80092CB0`; reached from the
///   data word at `0x80311648`.
/// - Address: `0x80092CB0`, extent 156 bytes, ending at the `blr` at
///   `0x80092D48`.
/// - Table: word at `0x80311648`, slot 5 of the `0x80311634` run.
/// - Observed: `stwu r1,-0x2F0(r1)`; `addi r3,r1,8`;
///   `bl 0x80014330`; `addi r3,r1,8` / `li r4,0x1FF` / `bl 0x80014380`;
///   `bl 0x80164F50`; `li r3,0x7FF` / `bl 0x8024D5E0`;
///   `lwz r3,r13,-0x5704` (`0x80429F7C`); if `[r3 + 0x0AFC]` is zero call
///   `0x80093F10(0, 1)`, `(0, 0)`, `(0, 4)`, `(0, 5)`; then
///   `0x80014480(r1 + 8)` and `0x80014340(r1 + 8, 0)`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the frame slot, constants and calls are literal; the object layout
/// is opaque beyond the `+0x0AFC` gate on the scene context at
/// `0x80429F7C`.
pub unsafe fn draw_effects_with_saved_gx_state_80092cb0() {
    let buffer = platform::GuestLocal::at_frame(8, [0u8; 0x2E8]);
    let base = buffer.as_mut_ptr() as usize as u32;
    platform::call1(0x8001_4330, base);
    platform::call2(0x8001_4380, base, 0x1FF);
    platform::call0(0x8016_4F50);
    platform::call1(0x8024_D5E0, 0x7FF);
    let context = platform::read_u32(0x8042_9F7C);
    let context_view = Obj80092cb0::at(context as usize);
    if context_view.unk_afc() == 0 {
        platform::call2(0x8009_3F10, 0, 1);
        platform::call2(0x8009_3F10, 0, 0);
        platform::call2(0x8009_3F10, 0, 4);
        platform::call2(0x8009_3F10, 0, 5);
    }
    platform::call1(0x8001_4480, base);
    platform::call2(0x8001_4340, base, 0);
}

/// Deleting destructor for a fifth `0x8016A030` element-wrapper subclass.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80092E30`; reached from the
///   data word at `0x80311610`.
/// - Address: `0x80092E30`, extent 100 bytes, ending at the `blr` at
///   `0x80092E90`.
/// - Table: word at `0x80311610`, slot 0 of the `0x80311610` run.
/// - Observed: `cmpwi r3,0` skips to the epilogue; `li r4,0`;
///   `bl 0x8016A030`; `cmpwi r4,0`; `ble` skips `bl 0x802B9280`; the
///   epilogue returns `this`. The listing has two redundant `beq` tests on
///   the same `this` before the base call.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only when this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - literal branch/call shape, identical to `0x8008BF50`.
pub unsafe fn destroy_object_80092e30(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
    }
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Releases the `0x802D8950` base then conditionally deletes the storage.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800948F0`; reached from the
///   data word at `0x80311B84`.
/// - Address: `0x800948F0`, extent 88 bytes, ending at the `blr` at
///   `0x80094944`.
/// - Table: word at `0x80311B84`, slot 0 of the `0x80311B84` run.
/// - Observed: `cmpwi r3,0` skips to the epilogue; `li r4,0`;
///   `bl 0x802D8950`; `cmpwi r4,0`; `ble` skips `bl 0x802B9280`; the
///   epilogue returns `this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only when this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - every call, test and return register is literal.
pub unsafe fn destroy_object_800948f0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x802D_8950, this, 0);
    }
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Deleting destructor: installs its vtable, tears down the BG manager and the
/// `+0x94` model, clears the scene pointer and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80081E90`; reached from the
///   data word at `0x8030FE1C`.
/// - Address: `0x80081E90`, extent 164 bytes (end `0x80081F34`), ending at the
///   `blr` at `0x80081F30`.
/// - Table: word at `0x8030FE1C`, slot 0 of the `0x8030FE1C` run.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; `stw 0x8030FE14` at `+0`;
///   `bl 0x80082050(this)`; load `G_BG_MANAGER` (`r13-0x5890`) and, when
///   non-zero, call its `+0x08` virtual slot with `r4 = 1` (two identical
///   null tests); load `*(this+0x94)`, call its `+0x1C` virtual slot, then
///   store zero at `+0x94`; store zero in `G_BG_SCENE` (`r13-0x5880`);
///   `deleting > 0` guards `bl 0x802B9280`; epilogue returns `r30`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted (`r3`).
/// * `deleting` - the storage is released only when this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Resets the vtable, tears down the BG manager, releases the `+0x94` model,
/// clears the global BG scene and may free the allocation.
///
/// # Safety
/// A non-null `this` must be a live object whose `+0x94` model and the global
/// BG manager (when present) expose readable vtables.
///
/// # Confidence
/// high - the vtable constants, both virtual slots, the two global stores and
/// the delete guard are literal; the two repeated null tests are dead on the
/// non-null path.
pub unsafe fn destroy_object_80081e90(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        let base = this as usize;
        let base_view = Obj80081e90::at(base);
        base_view.set_unk_0(0x8030_FE14);
        platform::call2(0x8008_2050, this, deleting as u32);

        let manager = platform::read_u32(crate::game::stage::G_BG_MANAGER) as usize;
        if manager != 0 {
            if manager != 0 {
                let vtable = platform::read_u32(manager) as usize;
                platform::call2(platform::read_u32(vtable + crate::game::vslot::D_BG_GLOBAL_DTOR) as usize, manager as u32, 1);
            }
        }

        let model = base_view.model() as usize;
        let vtable = platform::read_u32(model) as usize;
        platform::call1(platform::read_u32(vtable + 0x1C) as usize, model as u32);
        base_view.set_model(0);
        platform::write_u32(crate::game::stage::G_BG_SCENE, 0);

        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80098140 - vtable-dispatched object reset
// ---------------------------------------------------------------------------

/// Calls virtual slot `+0x38` on `this`; when it returns non-zero, calls slot
/// `+0x14` on the object at `this+0x7C` and rewinds that cursor to `this+4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x80098140`, extent 92 bytes, ending at the `blr` at
///   `0x80098198`.
/// - Table: slot 11 of `0x80311E80` (word at `0x80311EAC`), a 14-word method
///   table.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; save `r0`/`r31`; `mr r31,r3`;
///   `lwz r12,0(r3)` / `lwz r12,0x38(r12)` / `mtctr` / `bcctr` (slot `+0x38`);
///   `cmpwi r3,0`; `beq` the epilogue when zero; load `r3 = [this+0x7C]`,
///   call its slot `+0x14`; `addi r0,this,4`; `stw r0,0x7C(this)`; epilogue.
///
/// # Arguments
/// * `this` - object whose `+0x38` slot and `+0x7C` cursor are used.
///
/// # Returns
/// The `+0x14` slot result when the `+0x38` gate is non-zero, otherwise `0`
/// (the gate's own `r3`).
///
/// # Confidence
/// medium - every vtable slot and store is literal; the meaning of the two
/// slots is inferred from the `+0x7C` cursor rewrite.
pub unsafe fn run_member7c_and_reset_if_vslot38_80098140(this: u32) -> u32 {
    let obj80098140 = Obj80098140::at(this as usize);
    let vtable = obj80098140.unk_0() as usize;
    let gate = platform::read_u32(vtable + crate::game::vslot::S_STATE_STATE_MGR_IS_SUB_STATE) as usize;
    if platform::call1(gate, this) == 0 {
        return 0;
    }
    let inner = obj80098140.unk_7c();
    let vtable = platform::read_u32(inner as usize) as usize;
    let method = platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_FINALIZE_STATE) as usize;
    let result = platform::call1(method, inner);
    obj80098140.set_unk_7c(this.wrapping_add(4));
    result
}

// ---------------------------------------------------------------------------
// 0x8009A2E0 - deleting destructor
// ---------------------------------------------------------------------------

/// Deleting destructor: frees the object when the signed delete flag is
/// positive and returns `this` unchanged.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8009A2E0`, extent 64 bytes, ending at the `blr` at
///   `0x8009A31C`.
/// - Table: slot 0 of `0x803123A0` (word at `0x803123A0`), a 14-word method
///   table.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `cmpwi r3,0`; `beq` the
///   epilogue when null; save `r0`/`r31`; `mr r31,r3`; `cmpwi r4,0`; `ble`
///   skips the free when `deleting <= 0`; `bl 0x802B9280`; `mr r3,r31`;
///   epilogue `bclr 20,0`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only while this is positive.
///
/// # Returns
/// `this`, as the original leaves it in `r3`.
///
/// # Confidence
/// high - both guards, the shared deallocator call and the return are literal.
pub unsafe fn free_object_8009a2e0(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8009A900 - deleting destructor with a pre-release call
// ---------------------------------------------------------------------------

/// Calls `0x8015F800(this, 0)` first, then frees the storage when the delete
/// flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8009A900`, extent 88 bytes, ending at the `blr` at
///   `0x8009A954`.
/// - Table: slot 0 of `0x80312614` (word at `0x80312614`), an 11-word method
///   table.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `cmpwi r3,0`; `beq` the
///   epilogue when null; save `r0`/`r31`/`r30`; `r31 = r4`, `r30 = r3`;
///   `li r4,0`; `bl 0x8015F800`; `cmpwi r31,0`; `ble` skips the free when the
///   flag is not positive; `mr r3,r30`; `bl 0x802B9280`; epilogue.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only while this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// high - the `0x8015F800(this, 0)` call, the guard and the free are literal.
pub unsafe fn destroy_object_8009a900(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8009AC10 - 0x802DCBFC member-function thunk (interface + 0x0C)
// ---------------------------------------------------------------------------

/// Forwards `(object, object, interface)` to the `0x802DCBFC` member-function
/// dispatcher with the interface descriptor at `interface + 0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8009AC10`, extent 48 bytes, ending at the `blr` at
///   `0x8009AC3C`.
/// - Table: slot 8 of `0x803125E0` (word at `0x80312600`), an 11-word method
///   table.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `mr r5,r3`; `mr r3,r4`;
///   `stw r0,0x14(r1)`; `addi r12,r5,0x0C`; `bl 0x802DCBFC`; `ori r0,r0,0`
///   (the assembler's nop); epilogue.
///
/// # Arguments
/// * `interface` - object whose embedded descriptor is read (`r3` -> `r5`).
/// * `object` - receiver passed to the dispatched method (`r4`).
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Confidence
/// high - the register permutation and descriptor offset are literal; the
/// dispatcher's own jump table is not recovered.
pub unsafe fn call_interface_slot_c_8009ac10(interface: u32, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface as usize, object, 0x0C)
}

// ---------------------------------------------------------------------------
// 0x8009AF00 - deleting destructor
// ---------------------------------------------------------------------------

/// Deleting destructor, instruction-identical to [`free_object_8009a2e0`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8009AF00`, extent 64 bytes, ending at the `blr` at
///   `0x8009AF3C`.
/// - Table: slot 0 of `0x80312B80` (word at `0x80312B80`), a 4-word method
///   table.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `cmpwi r3,0`; `beq` the
///   epilogue when null; `cmpwi r4,0`; `ble` skips `bl 0x802B9280`;
///   `mr r3,r31`; epilogue. Same sequence as [`free_object_8009a2e0`].
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only while this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// high - the body is the same as [`free_object_8009a2e0`], checked word for word.
pub unsafe fn free_object_8009af00(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8009DD20 - deleting destructor
// ---------------------------------------------------------------------------

/// Deleting destructor, instruction-identical to [`free_object_8009a2e0`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8009DD20`, extent 64 bytes, ending at the `blr` at
///   `0x8009DD5C`.
/// - Table: slot 0 of `0x80312B98` (word at `0x80312B98`), a 14-word method
///   table.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `cmpwi r3,0`; `beq` the
///   epilogue when null; `cmpwi r4,0`; `ble` skips `bl 0x802B9280`;
///   `mr r3,r31`; epilogue. Same sequence as [`free_object_8009a2e0`].
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only while this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// high - the body is the same as [`free_object_8009a2e0`], checked word for word.
pub unsafe fn free_object_8009dd20(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8009E670 - deleting destructor with a pre-release call
// ---------------------------------------------------------------------------

/// Calls `0x8015F800(this, 0)`, then frees the storage when the delete flag is
/// positive; instruction-identical to [`destroy_object_8009a900`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8009E670`, extent 88 bytes, ending at the `blr` at
///   `0x8009E6C4`.
/// - Table: slot 0 of `0x803130C4` (word at `0x803130C4`), an 11-word method
///   table.
/// - Observed: `cmpwi r3,0`; `beq` the epilogue; save `r31`/`r30`;
///   `r31 = r4`, `r30 = r3`; `li r4,0`; `bl 0x8015F800`; `cmpwi r31,0`;
///   `ble` skips `bl 0x802B9280`; `mr r3,r30`; epilogue.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only while this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// high - same call sequence as [`destroy_object_8009a900`], checked word for word.
pub unsafe fn destroy_object_8009e670(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8009E9A0 - 0x802DCBFC member-function thunk (interface + 0x0C)
// ---------------------------------------------------------------------------

/// Second copy of the `interface + 0x0C` member-function thunk
/// [`call_interface_slot_c_8009ac10`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8009E9A0`, extent 48 bytes, ending at the `blr` at
///   `0x8009E9CC`.
/// - Table: slot 8 of `0x80313090` (word at `0x803130B0`), an 11-word method
///   table.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `mr r5,r3`; `mr r3,r4`;
///   `addi r12,r5,0x0C`; `bl 0x802DCBFC`; nop; epilogue.
///
/// # Arguments
/// * `interface` - object whose embedded descriptor is read.
/// * `object` - receiver passed to the dispatched method.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Confidence
/// high - byte-for-byte the same register setup as [`call_interface_slot_c_8009ac10`].
pub unsafe fn call_interface_slot_c_8009e9a0(interface: u32, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface as usize, object, 0x0C)
}

// ---------------------------------------------------------------------------
// 0x8009F010 - deleting destructor that runs the stage teardown first
// ---------------------------------------------------------------------------

/// Runs `0x80095130(this, 0)` and frees the storage when the delete flag is
/// positive; returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8009F010`, extent 88 bytes, ending at the `blr` at
///   `0x8009F064`.
/// - Table: slot 16 of `0x803130F8` (word at `0x80313138`), a 167-word method
///   table.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `cmpwi r3,0`; `beq` the
///   epilogue when null; save `r31`/`r30`; `r31 = r4`, `r30 = r3`;
///   `li r4,0`; `bl 0x80095130`; `cmpwi r31,0`; `ble` skips the free;
///   `mr r3,r30`; `bl 0x80162920`; epilogue.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only while this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// high - the teardown call, the delete guard and the free are literal.
pub unsafe fn destroy_object_8009f010(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8009_5130, this, 0);
        if deleting > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800A24D0 - deleting destructor with a pre-release call
// ---------------------------------------------------------------------------

/// Calls `0x8015F800(this, 0)`, then frees the storage when the delete flag is
/// positive; instruction-identical to [`destroy_object_8009a900`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800A24D0`, extent 88 bytes, ending at the `blr` at
///   `0x800A2524`.
/// - Table: slot 0 of `0x803136D4` (word at `0x803136D4`), an 11-word method
///   table.
/// - Observed: `cmpwi r3,0`; `beq` the epilogue; save `r31`/`r30`;
///   `r31 = r4`, `r30 = r3`; `li r4,0`; `bl 0x8015F800`; `cmpwi r31,0`;
///   `ble` skips `bl 0x802B9280`; `mr r3,r30`; epilogue.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only while this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// high - same call sequence as [`destroy_object_8009a900`], checked word for word.
pub unsafe fn destroy_object_800a24d0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800A27E0 - 0x802DCBFC member-function thunk (interface + 0x0C)
// ---------------------------------------------------------------------------

/// Third copy of the `interface + 0x0C` member-function thunk
/// [`call_interface_slot_c_8009ac10`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800A27E0`, extent 48 bytes, ending at the `blr` at
///   `0x800A280C`.
/// - Table: slot 8 of `0x803136A0` (word at `0x803136C0`), an 11-word method
///   table.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `mr r5,r3`; `mr r3,r4`;
///   `addi r12,r5,0x0C`; `bl 0x802DCBFC`; nop; epilogue.
///
/// # Arguments
/// * `interface` - object whose embedded descriptor is read.
/// * `object` - receiver passed to the dispatched method.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Confidence
/// high - byte-for-byte the same register setup as [`call_interface_slot_c_8009ac10`].
pub unsafe fn call_interface_slot_c_800a27e0(interface: u32, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface as usize, object, 0x0C)
}

// ---------------------------------------------------------------------------
// 0x800A2F00 - deleting destructor
// ---------------------------------------------------------------------------

/// Deleting destructor, instruction-identical to [`free_object_8009a2e0`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800A2F00`, extent 64 bytes, ending at the `blr` at
///   `0x800A2F3C`.
/// - Table: slot 0 of `0x80313B20` (word at `0x80313B20`), a 4-word method
///   table.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `cmpwi r3,0`; `beq` the
///   epilogue when null; `cmpwi r4,0`; `ble` skips `bl 0x802B9280`;
///   `mr r3,r31`; epilogue. Same sequence as [`free_object_8009a2e0`].
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only while this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// high - the body is the same as [`free_object_8009a2e0`], checked word for word.
pub unsafe fn free_object_800a2f00(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800A6810 - effect-call wrapper for one event id
// ---------------------------------------------------------------------------

/// Forwards one event id to the pair of effect calls at `0x80241710` and
/// `0x80241AA0`, replacing the vector's first float first.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800A6810`, extent 96 bytes, ending at the `blr` at
///   `0x800A686C`.
/// - Table: slot 1 of `0x80313B20` (word at `0x80313B24`), a 4-word method
///   table.
/// - Observed: `stwu r1,-0x20(r1)`; `mflr r0`; `cmplwi r4,8`; save
///   `r0`/`r31`/`r30`; `r31 = r5`, `r30 = r3`; `bne` the epilogue unless the
///   id is 8; `bl 0x80241710(r5, r1+8)`; `lwz r5,4(r3)`; `lfs f0,0x73C(r5)`;
///   `stfs f0,8(r1)`; `bl 0x80241AA0(r31, r1+8)`; epilogue.
///
/// # Arguments
/// * `this` - object whose `+4` word holds the model/animation owner.
/// * `event` - event id; only `8` runs the body.
/// * `output` - buffer passed to both effect calls (`r5`).
///
/// # Returns
/// Nothing; the original leaves the last call's `r3` in the register.
///
/// # Confidence
/// medium - the 12-byte frame vector, the float offset and both calls are
/// literal; the two callees are opaque SDK effect routines.
pub unsafe fn override_joint8_rotation_x_800a6810(this: u32, event: u32, output: u32) {
    let obj800a6810 = Obj800a6810::at(this as usize);
    if event == 8 {
        let mut vector = platform::GuestLocal::at_frame(8, [0f32; 3]);
        platform::call2(0x8024_1710, output, vector.as_ptr() as u32);
        let owner = obj800a6810.unk_4() as usize;
        let owner_view = Obj800a6810Owner::at(owner);
        vector[0] = owner_view.unk_73c();
        platform::call2(0x8024_1AA0, output, vector.as_ptr() as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x800A70B0 - deleting destructor with a pre-release call
// ---------------------------------------------------------------------------

/// Calls `0x8015F800(this, 0)`, then frees the storage when the delete flag is
/// positive; instruction-identical to [`destroy_object_8009a900`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800A70B0`, extent 88 bytes, ending at the `blr` at
///   `0x800A7104`.
/// - Table: slot 0 of `0x80313EA4` (word at `0x80313EA4`), an 11-word method
///   table.
/// - Observed: `cmpwi r3,0`; `beq` the epilogue; save `r31`/`r30`;
///   `r31 = r4`, `r30 = r3`; `li r4,0`; `bl 0x8015F800`; `cmpwi r31,0`;
///   `ble` skips `bl 0x802B9280`; `mr r3,r30`; epilogue.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only while this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// high - same call sequence as [`destroy_object_8009a900`], checked word for word.
pub unsafe fn destroy_object_800a70b0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800B03E0 - deleting destructor with a pre-release call
// ---------------------------------------------------------------------------

/// Calls `0x8015F800(this, 0)`, then frees the storage when the delete flag is
/// positive; instruction-identical to [`destroy_object_8009a900`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800B03E0`, extent 88 bytes, ending at the `blr` at
///   `0x800B0434`.
/// - Table: slot 0 of `0x80314F6C` (word at `0x80314F6C`), an 11-word method
///   table.
/// - Observed: `cmpwi r3,0`; `beq` the epilogue; save `r31`/`r30`;
///   `r31 = r4`, `r30 = r3`; `li r4,0`; `bl 0x8015F800`; `cmpwi r31,0`;
///   `ble` skips `bl 0x802B9280`; `mr r3,r30`; epilogue.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the storage is released only while this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// high - same call sequence as [`destroy_object_8009a900`], checked word for word.
pub unsafe fn destroy_object_800b03e0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P7 - slice s07 (0x800B0840..0x800C7200)
//
// Every entry below starts with `stwu r1`/`mflr r0` and is preceded by a
// `blr`, a branch or zero words; extents were measured by walking its listing
// to its own `bclr 20,0`. Skips are recorded in `work/phase15/lane-P7.md`.
// ---------------------------------------------------------------------------

use crate::runtime::cpp::{ptmf_scall, Descriptor};

/// Calls virtual slot `slot` of `object`'s vtable with `r3 = object`.
///
/// # Safety
/// `object` must be a live C++ object whose first word is a vtable pointer.
unsafe fn vcall0(object: u32, slot: u32) -> u32 {
    let vtable = platform::read_u32(object as usize);
    let method = platform::read_u32((vtable as u32).wrapping_add(slot as u32) as usize);
    platform::call1(method as usize, object)
}

/// Calls virtual slot `slot` of `object`'s vtable with `r3 = object` and
/// `r4 = arg`.
///
/// # Safety
/// Same as [`vcall0`].
unsafe fn vcall1(object: u32, slot: u32, arg: u32) -> u32 {
    let vtable = platform::read_u32(object as usize);
    let method = platform::read_u32((vtable as u32).wrapping_add(slot as u32) as usize);
    platform::call2(method as usize, object, arg)
}

// ---------------------------------------------------------------------------
// 0x800B1590 - deleting destructor with no body call
// ---------------------------------------------------------------------------

/// Frees the object when the signed delete flag is positive and returns it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B1590`.
/// - Address: `0x800B1590`, extent `60` bytes, ending at the `bclr 20,0` at
///   `0x800B15CC`.
/// - Table: word at `0x803153E8` (a `main.dol` pointer run beginning at
///   `0x803153E0`), probably the deleting-destructor slot, role inferred.
/// - Observed: `stwu r1,-0x10`; `mflr r0`; `cmpi r3,0` and `beq` the epilogue;
///   `cmpi r4,0` and `ble` skips everything else; `bl 0x802B9280(this)`; the
///   epilogue returns `r3 = this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted (`r3`).
/// * `deleting` - the storage is released only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - both guards, the deallocator call and the return are literal; the
/// table run and the "no destructor body" reading come from the listing only.
pub unsafe fn free_object_800b1590(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800B2720 - probe a virtual factory slot and publish the result
// ---------------------------------------------------------------------------

/// Calls virtual slot `+0x0C` on `object`; when it returns zero, stores
/// `object` at `this + 0x0C` and returns `this + 4`, otherwise returns `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B2720`.
/// - Address: `0x800B2720`, extent `92` bytes, ending at the `bclr 20,0` at
///   `0x800B277C`.
/// - Table: slot 1 of `0x803153C8` (word at `0x803153D4`), a three-word
///   function table.
/// - Observed: `stwu r1,-0x10`; save `r31`/`r30`; `r31 = r4`, `r30 = r3`;
///   `r3 = r31`; load `r12 = [r4]`, `r12 = [r12 + 0x0C]`, `mtctr`, `bcctr`;
///   `cmpi r3,0`; on a zero result `stw r31,0x0C(r30)` and `r3 = r30 + 4`;
///   a non-zero result falls to `li r3,0`; epilogue.
///
/// # Arguments
/// * `this` - owner that receives the object pointer (`r3`).
/// * `object` - candidate with a vtable at `+0x00` (`r4`).
///
/// # Returns
/// `this + 4` when the slot returned zero, otherwise `0`.
///
/// # Confidence
/// medium - the slot offset, store and both return paths are literal (the
/// `bc 4,2` branches to `li r3,0` on a non-zero result); the slot's meaning is
/// inferred from the success-gated store.
pub unsafe fn attach_child_800b2720(this: u32, object: u32) -> u32 {
    let obj800b2720 = Obj800b2720::at(this as usize);
    if vcall0(object, 0x0C) == 0 {
        obj800b2720.set_unk_c(object);
        this.wrapping_add(4)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x800B2C90 - compare the tails of two ':'-separated names
// ---------------------------------------------------------------------------

/// Compares the tails of two `:`-separated names after the object's virtual
/// slot `+0x20` supplies its own name.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B2C90`.
/// - Address: `0x800B2C90`, extent `132` bytes, ending at the `bclr 20,0` at
///   `0x800B2D14`.
/// - Table: slot 5 of the vtable at `0x80315594` (word at `0x803155B0`);
///   `0x800B2C30` is slot 0 of the same run.
/// - Observed: `li r4,0x3A` + `bl 0x802E1C40` finds the last `:` in the
///   argument; `bc 12,2` skips `addi r31,r3,1` when there is none; virtual slot
///   `+0x20` (three-word vtable load, `bcctr`) returns the object's name; a
///   second `0x802E1C40` finds its `:`; `addi r3,r3,1`; `bl 0x802E1AB4`
///   compares the two tails; the body returns `1` when equal and `0`
///   otherwise.
///
/// # Arguments
/// * `this` - object whose virtual slot `+0x20` returns its name (`r3`).
/// * `name` - candidate `:`-separated name (`r4`).
///
/// # Returns
/// `true` when both tails are equal.
///
/// # Confidence
/// high - the same instruction sequence is already translated as
/// [`crate::bosses::boss::s_f_state_id_d_en_boss_is_same_name`]; every branch and call is literal.
pub unsafe fn match_name_suffix_800b2c90(this: u32, name: u32) -> bool {
    let mut tail = name;
    let colon = platform::call2(0x802E_1C40, name, 0x3A);
    if colon != 0 {
        tail = colon.wrapping_add(1);
    }
    let full = vcall0(this, 0x20);
    let found = platform::call2(0x802E_1C40, full, 0x3A);
    platform::call2(0x802E_1AB4, found.wrapping_add(1), tail) == 0
}

// ---------------------------------------------------------------------------
// 0x800B59B0 - deleting destructor for a four-child container
// ---------------------------------------------------------------------------

/// Installs the container vtable, deletes up to four child pointers at
/// `this+4..this+0x10`, clears the shared container singleton and optionally
/// frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B59B0`.
/// - Address: `0x800B59B0`, extent `168` bytes, ending at the `bclr 20,0` at
///   `0x800B5A58`.
/// - Table: word at `0x80315608` (a `main.dol` pointer table), role inferred.
/// - Observed: `stwu r1,-0x20`; null gate on `r3`; `lis r4,0x8031` /
///   `addi r4,0x5600` stores `0x80315600` at `+0`; a four-iteration loop over
///   `r31 = this+4` loads each child, tests it, and calls its virtual `+0x08`
///   slot with `r4 = 1`; then `stw 0,-0x5730(r13)` (`0x80429F50`); `deleting
///   > 0` guards `bl 0x802B9280(this)`; epilogue returns `this`.
///
/// # Arguments
/// * `this` - container to destroy; null is accepted (`r3`).
/// * `deleting` - the storage is released only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - the vtable constant, loop count, global slot and delete guard are
/// literal; the four slots are treated as child-object pointers by shape.
pub unsafe fn destroy_object_800b59b0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::write_u32(this as usize, 0x8031_5600);
        for index in 0..4usize {
            let child = Obj800b59b0This::at(this as usize).unk_4_by_4(index);
            if child != 0 {
                vcall1(child, 0x08, 1);
            }
        }
        platform::write_u32(0x8042_9F50, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800B76E0 - apply one stored angle to a caller transform
// ---------------------------------------------------------------------------

/// When the actor's `+0x3E0` id matches, copies the caller's transform to the
/// stack, applies the `+0x230` halfword angle and copies it back.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B76E0`.
/// - Address: `0x800B76E0`, extent `116` bytes, ending at the `bclr 20,0` at
///   `0x800B7754`.
/// - Table: word at `0x80315838` (a `main.dol` pointer table), role inferred.
/// - Observed: `stwu r1,-0x50`; save `r31`/`r30`; `r31 = r5`, `r30 = r3`;
///   `r6 = [this+4]`; `cmpl [r6+0x3E0], r4` and `bne` the epilogue; the
///   `addic. r4,r1,0x10` null test (always non-zero) guards
///   `bl 0x801C0500([r5], r1+0x10)`; reload `base = [this+4]`,
///   `lha r0,0x230(base)`, `sth r0,8(r1)`, `bl 0x8016EEF0(r1+0x10, r1+8)`;
///   `bl 0x801C0500(r1+0x10, [r31])`.
///
/// # Arguments
/// * `this` - owner whose `+4` word points at the actor (`r3`).
/// * `id` - actor id compared with `[actor+0x3E0]` (`r4`).
/// * `transform` - word holding the transform object to rotate (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every offset, the 16-halfword angle read and both copies are
/// literal; `0x8016EEF0` is known to apply one matrix angle component from its
/// use in `boss_koopa_demo_cage`.
pub unsafe fn apply_z_rotation_800b76e0(this: u32, id: u32, transform: *mut u32) {
    let obj800b76e0 = Obj800b76e0::at(this as usize);
    let base = obj800b76e0.base() as usize;
    if Obj800b76e0Base::at(base).id() != id {
        return;
    }

    let source = platform::read_u32(transform as usize);
    let mut matrix = platform::GuestLocal::new([0u32; 20]);
    platform::call2(0x801C_0500, source, matrix.as_mut_ptr() as u32);

    let base = obj800b76e0.base() as usize;
    let mut angle = platform::GuestLocal::new([0u16; 2]);
    angle[0] = Obj800b76e0Base::at(base).angle();
    platform::call2(0x8016_EEF0, matrix.as_mut_ptr() as u32, angle.as_ptr() as u32);

    let destination = platform::read_u32(transform as usize);
    platform::call2(0x801C_0500, matrix.as_mut_ptr() as u32, destination);
}

// ---------------------------------------------------------------------------
// 0x800B7970 - apply two stored angles to a caller transform
// ---------------------------------------------------------------------------

/// When the actor id matches either `+0x280` or `+0x284`, copies the caller's
/// transform to the stack, applies the `+0x230` angle and half the `+0x276`
/// angle, then copies it back.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B7970`.
/// - Address: `0x800B7970`, extent `168` bytes, ending at the `bclr 20,0` at
///   `0x800B7A18`.
/// - Table: word at `0x803157D0` (a `main.dol` pointer table), role inferred.
/// - Observed: `stwu r1,-0x50`; save `r31`/`r30`/`r29`; `r30 = r5`,
///   `r29 = r3`; `r6 = [this+4]`; `[r6+0x280] == r4` takes the body,
///   otherwise `[r6+0x284] == r4` is required; `lha r31,0x276(r6)`; the
///   `addic.` null test guards `bl 0x801C0500([r5], r1+0x10)`; reload
///   `base = [this+4]`, `lha r0,0x230(base)`, `sth r0,0x0C(r1)`,
///   `bl 0x8016EEF0(r1+0x10, r1+0x0C)`; `(r31 + (r31<0)) >> 1` (the
///   truncating signed divide by two) is stored at `r1+8` and applied with
///   `bl 0x8016EDD0(r1+0x10, r1+8)`; `bl 0x801C0500(r1+0x10, [r30])`.
///
/// # Arguments
/// * `this` - owner whose `+4` word points at the actor (`r3`).
/// * `id` - actor id compared with `[actor+0x280]`/`[actor+0x284]` (`r4`).
/// * `transform` - word holding the transform object to rotate (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - both id tests, the `/2` adjust, all three calls and both copies are
/// literal; the two matrix-angle helpers' axis roles are inferred.
pub unsafe fn apply_angle_rotation_800b7970(this: u32, id: u32, transform: *mut u32) {
    let obj800b7970 = Obj800b7970::at(this as usize);
    let base = obj800b7970.base() as usize;
    let first_id = Obj800b7970Base::at(base).first_id();
    let second_id = Obj800b7970Base::at(base).second_id();
    if first_id != id && second_id != id {
        return;
    }
    let angle = Obj800b7970Base::at(base).unk_276() as i16 as i32;

    let source = platform::read_u32(transform as usize);
    let mut matrix = platform::GuestLocal::new([0u32; 20]);
    platform::call2(0x801C_0500, source, matrix.as_mut_ptr() as u32);

    let base = obj800b7970.base() as usize;
    let mut component = platform::GuestLocal::new([0u16; 2]);
    component[0] = Obj800b7970Base::at(base).unk_230();
    platform::call2(
        0x8016_EEF0,
        matrix.as_mut_ptr() as u32,
        component.as_ptr() as u32,
    );

    let mut half = platform::GuestLocal::new([0u16; 2]);
    let adjusted = angle.wrapping_add((angle >> 31) & 1);
    half[0] = (adjusted >> 1) as u16;
    platform::call2(0x8016_EDD0, matrix.as_mut_ptr() as u32, half.as_ptr() as u32);

    let destination = platform::read_u32(transform as usize);
    platform::call2(0x801C_0500, matrix.as_mut_ptr() as u32, destination);
}

// ---------------------------------------------------------------------------
// 0x800B7D10 - deleting destructor that tears down three members
// ---------------------------------------------------------------------------

/// Installs the vtable, tears down the `+0xC4`/`+0x168` members, calls the
/// `+0x48` and `+8` destructors, and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B7D10`.
/// - Address: `0x800B7D10`, extent `156` bytes, ending at the `bclr 20,0` at
///   `0x800B7DAC`.
/// - Table: slot 0 of the vtable at `0x803158D8` (word at `0x803158E0`), which
///   the body itself stores at `this+0`.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; `lis r4,0x8031` /
///   `addi r4,0x58D8` stores `0x803158D8`; `bl 0x8008C380(this+0xC4)`;
///   `bl 0x8008C380(this+0x168)`; `bl 0x8008C260(this+0x168,-1)`;
///   `bl 0x8008C260(this+0xC4,-1)`; `addic. r3,this+0x48` guards
///   `bl 0x80168D80(this+0x48,0)`; `bl 0x80169D20(this+8,-1)`; `deleting > 0`
///   guards `bl 0x802B9280(this)`; epilogue returns `this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted (`r3`).
/// * `deleting` - the storage is released only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - the vtable store, all six member offsets and every call are
/// literal; the helper roles come from sibling destructors only.
pub unsafe fn destroy_object_800b7d10(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::write_u32(this as usize, 0x8031_58D8);
        platform::call1(0x8008_C380, this.wrapping_add(0xC4));
        platform::call1(0x8008_C380, this.wrapping_add(0x168));
        platform::call2(0x8008_C260, this.wrapping_add(0x168), 0xFFFF_FFFF);
        platform::call2(0x8008_C260, this.wrapping_add(0xC4), 0xFFFF_FFFF);
        if this.wrapping_add(0x48) != 0 {
            platform::call2(0x8016_8D80, this.wrapping_add(0x48), 0);
        }
        platform::call2(0x8016_9D20, this.wrapping_add(8), 0xFFFF_FFFF);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800BA550 - 0x802DCBFC member-function thunk (interface + 0x24)
// ---------------------------------------------------------------------------

/// Forwards `(object, object, interface)` to the `0x802DCBFC` member-function
/// dispatcher with the interface descriptor at `interface + 0x24`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BA550`.
/// - Address: `0x800BA550`, extent `44` bytes, ending at the `bclr 20,0` at
///   `0x800BA57C`.
/// - Table: slot 10 of the vtable at `0x80315AD0` (word at `0x80315B00`);
///   `0x800BA5B0`/`0x800BA580` are slots 8 and 9 of the same run.
/// - Observed: `stwu r1,-0x10`; `mflr r0`; `mr r5,r3`; `mr r3,r4`;
///   `addi r12,r5,0x24`; `bl 0x802DCBFC`; `ori r0,r0,0` (nop); epilogue.
///
/// # Arguments
/// * `interface` - object whose embedded descriptor is read (`r3` -> `r5`).
/// * `object` - receiver passed to the dispatched method (`r4`).
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Confidence
/// high - the register permutation and descriptor offset are literal; the
/// dispatcher's own jump table is not recovered.
pub unsafe fn call_ptmf_scall_800ba550(interface: u32, object: u32) -> u32 {
    ptmf_scall(object as usize, Descriptor::new(interface as usize + 0x24))
}

// ---------------------------------------------------------------------------
// 0x800C0E80 - deleting destructor that releases two members
// ---------------------------------------------------------------------------

/// Runs the `+0x58` and `+0x1C` member destructors, then optionally frees the
/// object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C0E80`.
/// - Address: `0x800C0E80`, extent `136` bytes, ending at the `bclr 20,0` at
///   `0x800C0F08`.
/// - Table: slot 0 of the vtable at `0x80316B98` (word at `0x80316BA0`), a
///   run whose next slots are `0x800C7200`/`0x800C1290`/`0x800C7220`.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; the `addic. r0,r3,0x40`
///   and `addic. r3,r0,0x18` null tests guard `bl 0x8015F9F0(this+0x58,0)`;
///   the `addic. r0,r30,4` and `addic. r3,r0,0x18` tests guard
///   `bl 0x8015F9F0(this+0x1C,0)`; `deleting > 0` guards
///   `bl 0x802B9280(this)`; epilogue returns `this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted (`r3`).
/// * `deleting` - the storage is released only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - both computed member addresses, the two repeated null tests and the
/// delete guard are literal; the "member destructor" role of `0x8015F9F0` is
/// inferred from its repeated use at these embedded offsets.
pub unsafe fn destroy_object_800c0e80(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        if this.wrapping_add(0x40) != 0 && this.wrapping_add(0x58) != 0 {
            platform::call2(0x8015_F9F0, this.wrapping_add(0x58), 0);
        }
        if this.wrapping_add(4) != 0 && this.wrapping_add(0x1C) != 0 {
            platform::call2(0x8015_F9F0, this.wrapping_add(0x1C), 0);
        }
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800C0FA0 - deleting destructor that releases the +0x18 member
// ---------------------------------------------------------------------------

/// Runs the `+0x18` member destructor, then optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C0FA0`.
/// - Address: `0x800C0FA0`, extent `96` bytes, ending at the `bclr 20,0` at
///   `0x800C1000`.
/// - Table: slot 0 of the vtable at `0x80316C18` (word at `0x80316C20`).
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; a second `beq` on the same
///   null test skips the member; `addic. r3,r3,0x18` guards
///   `bl 0x8015F9F0(this+0x18,0)`; `deleting > 0` guards
///   `bl 0x802B9280(this)`; epilogue returns `this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted (`r3`).
/// * `deleting` - the storage is released only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - the offset and guards are literal; `0x8015F9F0` is the same member
/// destructor used by [`destroy_object_800c0e80`].
pub unsafe fn destroy_object_800c0fa0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        if this.wrapping_add(0x18) != 0 {
            platform::call2(0x8015_F9F0, this.wrapping_add(0x18), 0);
        }
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800C7220 - vtable-gated reset of the +0x7C cursor
// ---------------------------------------------------------------------------

/// Calls virtual slot `+0x38` on `this`; when it returns non-zero, calls slot
/// `+0x34` on `this`, otherwise calls slot `+0x14` on the object at `this+0x7C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C7220`.
/// - Address: `0x800C7220`, extent `104` bytes, ending at the `bclr 20,0` at
///   `0x800C7288`.
/// - Table: slot 3 of the vtable at `0x80316B98` (word at `0x80316BAC`), whose
///   slot 0 is [`destroy_object_800c0e80`].
/// - Observed: `stwu r1,-0x10`; save `r31`; `r31 = r3`; virtual slot `+0x38`
///   via three-word vtable load and `bcctr`; `cmpi r3,0`; `beq` selects the
///   second path; the non-zero path calls slot `+0x34` with `r3 = this`; the
///   zero path loads `r3 = [this+0x7C]` and calls its slot `+0x14`; both paths
///   fall into the epilogue.
///
/// # Arguments
/// * `this` - object whose `+0x38` gate and `+0x7C` cursor are used (`r3`).
///
/// # Returns
/// The `r3` left by the selected virtual call.
///
/// # Confidence
/// medium - both branches, all three slots and the `+0x7C` load are literal;
/// the slot roles are inferred from the sibling bodies in this file.
pub unsafe fn dispatch_vslot34_or_member7c_vslot14_800c7220(this: u32) -> u32 {
    let obj800c7220 = Obj800c7220::at(this as usize);
    if vcall0(this, 0x38) != 0 {
        vcall0(this, 0x34)
    } else {
        let cursor = obj800c7220.unk_7c();
        vcall0(cursor, 0x14)
    }
}

// ---------------------------------------------------------------------------
// 0x800C72B0 - vtable-gated reset of the +0x7C cursor to this+4
// ---------------------------------------------------------------------------

/// Calls virtual slot `+0x38` on `this`; when it returns non-zero, calls slot
/// `+0x14` on `[this+0x7C]` and rewinds that cursor to `this+4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C72B0`.
/// - Address: `0x800C72B0`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x800C7308`.
/// - Table: slot 6 of the vtable at `0x80316B98` (word at `0x80316BCC`), whose
///   slot 0 is [`destroy_object_800c0e80`].
/// - Observed: `stwu r1,-0x10`; save `r31`; `r31 = r3`; virtual slot `+0x38`
///   via three-word vtable load and `bcctr`; `cmpi r3,0`; `beq` the epilogue
///   when zero; otherwise `r3 = [this+0x7C]`, calls its slot `+0x14`,
///   `addi r0,this,4` and `stw r0,0x7C(this)`; epilogue.
///
/// # Arguments
/// * `this` - object whose `+0x38` gate and `+0x7C` cursor are used (`r3`).
///
/// # Returns
/// The `+0x38` gate result when it is zero, otherwise the `+0x14` result.
///
/// # Confidence
/// medium - the gate, the cursor rewrite and both slots are literal; the two
/// slot roles are inferred from [`dispatch_vslot34_or_member7c_vslot14_800c7220`].
pub unsafe fn run_member7c_and_rewind_if_vslot38_800c72b0(this: u32) -> u32 {
    let obj800c72b0 = Obj800c72b0::at(this as usize);
    let gate = vcall0(this, 0x38);
    if gate != 0 {
        let cursor = obj800c72b0.unk_7c();
        let result = vcall0(cursor, 0x14);
        obj800c72b0.set_unk_7c(this.wrapping_add(4));
        result
    } else {
        gate
    }
}

// ---------------------------------------------------------------------------
// 0x800C8A10 - construct-or-reset a scene through two helpers
// ---------------------------------------------------------------------------

/// Asks `0x80007230` for a scene: when it returns non-zero, resets the caller
/// through `0x80007220`/`0x800C8AA0` and re-binds the `+0x10` sub-object via
/// virtual slot `+0x3C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C8A10`.
/// - Address: `0x800C8A10`, extent `112` bytes, ending at the `bclr 20,0` at
///   `0x800C8A80`.
/// - Table: word at `0x8031744C` in a `main.dol` pointer table (its
///   neighbours `0x80007010`/`0x80006EB0` suggest a callback list); run base
///   and slot not established.
/// - Observed: `stwu r1,-0x10`; save `r31`/`r30`; `r30 = r3`;
///   `bl 0x80007230(this)`, result in `r31`; `beq` the epilogue when zero;
///   `bl 0x80007220(this)`; `r4 = result`, `r3 = this`,
///   `bl 0x800C8AA0(this, value)`; load `r12 = [this+0x10]`,
///   `r3 = this+0x10`, `r12 = [r12+0x3C]`, `mtctr`, `bcctr` with
///   `r4 = 0x80369470`; epilogue returns `r31`.
///
/// # Arguments
/// * `this` - object whose `+0x10` sub-object is re-bound (`r3`).
///
/// # Returns
/// The `0x80007230` result, or `0` when it failed.
///
/// # Confidence
/// medium - every call, offset and virtual slot is literal; the meaning of the
/// two `0x8000_7xxx` helpers is taken from their return/argument shape only.
pub unsafe fn build_layout_and_alloc_strings_800c8a10(this: u32) -> u32 {
    let result = platform::call1(0x8000_7230, this);
    if result != 0 {
        let value = platform::call1(0x8000_7220, this);
        platform::call2(0x800C_8AA0, this, value);
        vcall1(this.wrapping_add(0x10), 0x3C, 0x8035_9470);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x800CC050 - run the 0x800CC090 sequence and forward the +0x10 float
// ---------------------------------------------------------------------------

/// Runs the `0x800CC090` setup sequence, then forwards the object's `+0x10`
/// float to `0x8000EDF0(0, 0, value)`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC050`.
/// - Address: `0x800CC050`, extent `56` bytes, ending at the `bclr 20,0` at
///   `0x800CC088`.
/// - Table: word at `0x80317764` in a `main.dol` table of 0x10-byte records
///   whose first word is the callback; run base and slot not established.
/// - Observed: `stwu r1,-0x10`; save `r31`; `r31 = r3`;
///   `bl 0x800CC090(this)`; `lfs f1,0x10(this)`; `li r3,0`; `li r4,0`;
///   `bl 0x8000EDF0`; epilogue.
///
/// # Arguments
/// * `this` - object whose `+0x10` single-precision value is forwarded (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the setup call, the float load and the three argument registers are
/// literal; `0x8000EDF0`'s `(usize, usize, f32)` shape is its translated
/// signature.
pub unsafe fn draw_dark_mask_screen_800cc050(this: u32) {
    let d_dark_mask = DDarkMask::at(this as usize);
    platform::call1(0x800C_C090, this);
    let value = d_dark_mask.unk_10();
    let forward = platform::guest_fn!(0x8000_EDF0, fn(u32, u32, f32));
    forward(0, 0, value);
}

// ---------------------------------------------------------------------------
// Lane P8 (slice s08, `0x800CC790..0x800D7BF0`)
//
// Fifteen of the slice's 28 verified starts are staged here. The thirteen left
// for later passes are the float vertex-buffer pair `0x800CC9A0`/`0x800CCB40`
// (a 12-float stack prism feeding `0x800CB080`), the float constructor
// `0x800CCC40` (`0x800CB0F0` takes `f1`/`f2`), the large paired-single/vertex
// initialiser `0x800CCEB0`, the scene/global dispatchers `0x800D0FE0` and
// `0x800D1100`, the 756-byte float body `0x800D16F0`, the float state test
// `0x800D1F80`, the 420-byte `0x800D2060`, the stack-object/callback bodies
// `0x800D4EF0` and `0x800D5070`, and the signed/unsigned integer-to-double
// vertex helpers `0x800D75A0`/`0x800D7650`. Every candidate's preceding word is
// zero, so none was an interior label.
// ---------------------------------------------------------------------------

/// Conditionally runs the base destructor, then frees the object when the
/// delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC790`; reached from the
///   data word at `0x803177C4`.
/// - Address: `0x800CC790`, extent `100` bytes, ending at the `bclr 20,0` at
///   `0x800CC7F0`.
/// - Table: slot `0` of `0x803177C4` (word at `0x803177C4`), a 7-word pointer
///   run; role unknown.
/// - Observed: `cmpi cr0,3,r3,0` guards the body with three redundant repeated
///   tests on the same `cr0`; `li r4,0` + `bl 0x8016A030(this, 0)` run the base
///   destructor; `cmpi cr0,31,r31,0` + `bc 4,1` (`ble`) skip the free;
///   `mr r3,r30` + `bl 0x802B9280(this)` free the object; `mr r3,r30` returns
///   `this`.
///
/// # Arguments
/// * `this` - object being destroyed (r3); may be null.
/// * `deleting` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - every branch, call and offset is literal; `0x8016A030` is the base
/// destructor used throughout this module and `0x802B9280` the heap release.
pub unsafe fn destroy_object_800cc790(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Frees the object when both the object pointer and the delete flag are
/// positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC810`; reached from the
///   data word at `0x803177F8`.
/// - Address: `0x800CC810`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x800CC84C`.
/// - Table: slot `4` of `0x803177E8` (word at `0x803177F8`), a 5-word pointer
///   run; role unknown.
/// - Observed: `cmpi cr0,3,r3,0` + `beq` skip everything for a null `this`;
///   `cmpi cr0,4,r4,0` + `bc 4,1` (`ble`) skip the free for a non-positive
///   delete flag; only then `bl 0x802B9280(this)`; `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object to release (r3); may be null.
/// * `deleting` - positive values run the release (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - the two tests, single guarded call and return are literal; the
/// flag's delete meaning is inferred from the scalar-destructor shape.
pub unsafe fn free_object_800cc810(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Runs a four-argument member teardown at `this + 4`, then frees the object
/// when the delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC870`; reached from the
///   data word at `0x80317814`.
/// - Address: `0x800CC870`, extent `104` bytes, ending at the `bclr 20,0` at
///   `0x800CC8D4`.
/// - Table: slot `4` of `0x80317804` (word at `0x80317814`), a 5-word pointer
///   run; role unknown.
/// - Observed: null guard; `lis r4,0x8001` / `addi r4,-1040` gives
///   `0x8001FBF0`, `li r5,12`, `li r6,4`, `addi r3,r3,4`; `bl 0x802DCA98`;
///   `cmpi cr0,31,r31,0` + `bc 4,1` guard `bl 0x802B9280(this)`; `mr r3,r30`
///   returns `this`.
///
/// # Arguments
/// * `this` - object whose `+4` sub-object is torn down (r3); may be null.
/// * `deleting` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - the member address, its four arguments, the free and the return are
/// literal; the two `0x802DCA98` constants are copied without interpretation.
pub unsafe fn destroy_object_800cc870(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call4(0x802D_CA98, this.wrapping_add(4), 0x8000_FBF0, 12, 4);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Builds the two child objects at `+0x18` and `+0x14`, wires them together
/// and closes the allocator context.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC8E0`; reached from the
///   data word at `0x80317880`.
/// - Address: `0x800CC8E0`, extent `184` bytes, ending at the `bclr 20,0` at
///   `0x800CC994`.
/// - Table: slot `0` of `0x80317880` (word at `0x80317880`), a 4-word pointer
///   run; role unknown.
/// - Observed: `r6 = 0x80317818`, `r7 = 0x20`, `r8 = 0`, `r4 = 0x800`,
///   `r3 = entry r4`, `r5 = [r13-0x4870]`; `bl 0x8016A960`; `li r3,0x34` +
///   `bl 0x802B9210`, and on a non-null result `bl 0x800CAFD0(result,
///   0x80369C50)` before the result is stored at `+0x18`; `li r3,0x0C` +
///   `bl 0x802B9210`, and on a non-null result `bl 0x800CB470(result)` before
///   the result is stored at `+0x14`; `bl 0x800CB490(child14, entry r4,
///   child18, 0, entry r5)`; `bl 0x8016A9B0(entry r4)`; returns `1`.
///
/// # Arguments
/// * `this` - object receiving the two child pointers (r3).
/// * `arg4` - context word forwarded to `0x8016A960`, `0x800CB490` and
///   `0x8016A9B0` (entry r4).
/// * `arg5` - last `0x800CB490` argument (entry r5).
///
/// # Returns
/// `1`.
///
/// # Confidence
/// medium - every allocation size, constructor address, store offset and
/// argument register is literal; the allocator context's meaning is inferred
/// from the `0x8016A960`/`0x8016A9B0` pairing.
pub unsafe fn init_mask_children_800cc8e0(this: u32, arg4: u32, arg5: u32) -> u32 {
    let obj800cc8e0 = Obj800cc8e0::at(this as usize);
    let heap = platform::read_u32(0x8042_AE10);
    platform::call6(0x8016_A960, arg4, 0x800, heap, 0x8031_7818, 0x20, 0);
    let mut child18 = platform::call1(0x802B_9210, 0x34);
    if child18 != 0 {
        child18 = platform::call2(0x800C_AFD0, child18, 0x8035_9C50);
    }
    obj800cc8e0.set_quad(child18);
    let mut child14 = platform::call1(0x802B_9210, 0x0C);
    if child14 != 0 {
        child14 = platform::call1(0x800C_B470, child14);
    }
    obj800cc8e0.set_mask(child14);
    platform::call5(0x800C_B490, child14, arg4, child18, 0, arg5);
    platform::call1(0x8016_A9B0, arg4);
    1
}

/// Finalises the `+0x14` child through `0x800CB5D0` and reports success.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CCA40`; reached from the
///   data word at `0x80317888`.
/// - Address: `0x800CCA40`, extent `40` bytes, ending at the `bclr 20,0` at
///   `0x800CCA64`.
/// - Table: slot `2` of `0x80317880` (word at `0x80317888`), a 4-word pointer
///   run; role unknown.
/// - Observed: `lwz r3,0x14(this)`; `bl 0x800CB5D0`; `li r3,1`; epilogue.
///
/// # Arguments
/// * `this` - object whose `+0x14` child is finalised (r3).
///
/// # Returns
/// `1`.
///
/// # Confidence
/// medium - the single child offset, call and return are literal; the callee's
/// teardown contract is not interpreted.
pub unsafe fn release_mask_800cca40(this: u32) -> u32 {
    let obj800cca40 = Obj800cca40::at(this as usize);
    platform::call1(0x800C_B5D0, obj800cca40.mask());
    1
}

/// Builds the two child objects at `+0x18` and `+0x14`, wires them together
/// with the `1` mode and closes the allocator context.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CCA80`; reached from the
///   data word at `0x80317868`.
/// - Address: `0x800CCA80`, extent `184` bytes, ending at the `bclr 20,0` at
///   `0x800CCB34`.
/// - Table: slot `0` of `0x80317868` (word at `0x80317868`), a 4-word pointer
///   run; role unknown.
/// - Observed: same sequence as [`init_mask_children_800cc8e0`] - `0x8016A960` context call,
///   `0x802B9210(0x34)` + `0x800CAFD0`, `0x802B9210(0x0C)` + `0x800CB470`, the
///   two stores at `+0x18`/`+0x14`, `0x800CB490`, `0x8016A9B0` - except that
///   the `0x800CB490` `r6` argument is `1` instead of `0`.
///
/// # Arguments
/// * `this` - object receiving the two child pointers (r3).
/// * `arg4` - context word forwarded to `0x8016A960`, `0x800CB490` and
///   `0x8016A9B0` (entry r4).
/// * `arg5` - last `0x800CB490` argument (entry r5).
///
/// # Returns
/// `1`.
///
/// # Confidence
/// medium - instruction-for-instruction identical to [`init_mask_children_800cc8e0`] apart from
/// the literal `r6 = 1`.
pub unsafe fn init_mask_children_800cca80(this: u32, arg4: u32, arg5: u32) -> u32 {
    let obj800cca80 = Obj800cca80::at(this as usize);
    let heap = platform::read_u32(0x8042_AE10);
    platform::call6(0x8016_A960, arg4, 0x800, heap, 0x8031_7818, 0x20, 0);
    let mut child18 = platform::call1(0x802B_9210, 0x34);
    if child18 != 0 {
        child18 = platform::call2(0x800C_AFD0, child18, 0x8035_9C50);
    }
    obj800cca80.set_quad(child18);
    let mut child14 = platform::call1(0x802B_9210, 0x0C);
    if child14 != 0 {
        child14 = platform::call1(0x800C_B470, child14);
    }
    obj800cca80.set_mask(child14);
    platform::call5(0x800C_B490, child14, arg4, child18, 1, arg5);
    platform::call1(0x8016_A9B0, arg4);
    1
}

/// Tests the object through `0x800CD250` and finalises its `+0x14` child when
/// the test succeeds.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CCBF0`; reached from the
///   data word at `0x80317870`.
/// - Address: `0x800CCBF0`, extent `72` bytes, ending at the `bclr 20,0` at
///   `0x800CCC34`.
/// - Table: slot `2` of `0x80317868` (word at `0x80317870`), a 4-word pointer
///   run; role unknown.
/// - Observed: `bl 0x800CD250(this)`; on a non-zero result `lwz r3,0x14(this)`
///   + `bl 0x800CB5D0`; both paths set `r3 = 1`; epilogue.
///
/// # Arguments
/// * `this` - object tested and, on success, whose `+0x14` child is finalised
///   (r3).
///
/// # Returns
/// `1` on both paths.
///
/// # Confidence
/// medium - the test, the guarded child call and both constant returns are
/// literal; the predicate's meaning is not interpreted.
pub unsafe fn draw_mask_if_dark_800ccbf0(this: u32) -> u32 {
    let d_mask_mng = DMaskMng::at(this as usize);
    if platform::call1(0x800C_D250, this) != 0 {
        platform::call1(0x800C_B5D0, d_mask_mng.unk_14());
    }
    1
}

/// Copies five single-precision fields into the `+0x1C` child and finalises the
/// `+0x18` child.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CCD00`; reached from the
///   data word at `0x80317854`.
/// - Address: `0x800CCD00`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x800CCD54`.
/// - Table: slot `1` of `0x80317850` (word at `0x80317854`), a 4-word pointer
///   run; role unknown.
/// - Observed: `lfs f1,0x14(this)` and `lfs f0,0x10(this)`; `lwz r4,0x1C(this)`;
///   `stfs f0,0x64(r4)` and `stfs f1,0x68(r4)`; reload `r4 = [this+0x1C]`;
///   copy `this+0x04`/`+0x08`/`+0x0C` to `r4+0x08`/`+0x0C`/`+0x10`; `lwz r3,
///   0x18(this)` + `bl 0x800CB5B0`; returns `1`.
///
/// # Arguments
/// * `this` - object holding the source floats and the two child pointers (r3).
///
/// # Returns
/// `1`.
///
/// # Confidence
/// medium - every load, store offset and call is literal; the child's field
/// layout is only identified by offset.
pub unsafe fn sync_mask_child_800ccd00(this: u32) -> u32 {
    let obj800ccd00 = Obj800ccd00::at(this as usize);
    let child = obj800ccd00.unk_1c();
    platform::write_f32(
        child as usize + 0x64,
        obj800ccd00.unk_10(),
    );
    platform::write_f32(
        child as usize + 0x68,
        obj800ccd00.unk_14(),
    );
    let child = obj800ccd00.unk_1c();
    platform::write_f32(
        child as usize + 0x08,
        obj800ccd00.unk_4(),
    );
    platform::write_f32(
        child as usize + 0x0C,
        obj800ccd00.unk_8(),
    );
    platform::write_f32(
        child as usize + 0x10,
        obj800ccd00.unk_c(),
    );
    platform::call1(0x800C_B5B0, obj800ccd00.mask());
    1
}

/// Finalises the `+0x18` child through `0x800CB5D0` and reports success.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CCD60`; reached from the
///   data word at `0x80317858`.
/// - Address: `0x800CCD60`, extent `40` bytes, ending at the `bclr 20,0` at
///   `0x800CCD84`.
/// - Table: slot `2` of `0x80317850` (word at `0x80317858`), a 4-word pointer
///   run; role unknown.
/// - Observed: `lwz r3,0x18(this)`; `bl 0x800CB5D0`; `li r3,1`; epilogue.
///
/// # Arguments
/// * `this` - object whose `+0x18` child is finalised (r3).
///
/// # Returns
/// `1`.
///
/// # Confidence
/// medium - the child offset, call and return are literal.
pub unsafe fn release_mask_800ccd60(this: u32) -> u32 {
    let obj800ccd60 = Obj800ccd60::at(this as usize);
    platform::call1(0x800C_B5D0, obj800ccd60.mask());
    1
}

/// Finalises the `+0x28` child through `0x800CB5D0` and reports success.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CD060`; reached from the
///   data word at `0x80317840`.
/// - Address: `0x800CD060`, extent `40` bytes, ending at the `bclr 20,0` at
///   `0x800CD084`.
/// - Table: slot `2` of `0x80317838` (word at `0x80317840`), a 4-word pointer
///   run; role unknown.
/// - Observed: `lwz r3,0x28(this)`; `bl 0x800CB5D0`; `li r3,1`; epilogue.
///
/// # Arguments
/// * `this` - object whose `+0x28` child is finalised (r3).
///
/// # Returns
/// `1`.
///
/// # Confidence
/// medium - the child offset, call and return are literal.
pub unsafe fn draw_mask_800cd060(this: u32) -> u32 {
    let obj800cd060 = Obj800cd060::at(this as usize);
    platform::call1(0x800C_B5D0, obj800cd060.mask());
    1
}

/// Frees the object when both the object pointer and the delete flag are
/// positive; sibling of [`free_object_800cc810`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CD090`; reached from the
///   data word at `0x80317844`.
/// - Address: `0x800CD090`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x800CD0CC`.
/// - Table: slot `3` of `0x80317838` (word at `0x80317844`), a 4-word pointer
///   run; role unknown.
/// - Observed: `cmpi cr0,3,r3,0` + `beq` skip everything for a null `this`;
///   `cmpi cr0,4,r4,0` + `bc 4,1` (`ble`) skip the free; `bl 0x802B9280(this)`;
///   `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object to release (r3); may be null.
/// * `deleting` - positive values run the release (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - instruction-identical to [`free_object_800cc810`].
pub unsafe fn free_object_800cd090(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Drives the object's state machine: one setup call, then a re-entered switch
/// on `+0x74` whose cases run the state handlers until state `6` tears down.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CF9D0`; reached from the
///   data word at `0x80317A3C`.
/// - Address: `0x800CF9D0`, extent `216` bytes, ending at the `bclr 20,0` at
///   `0x800CFAA8`.
/// - Table: slot `1` of `0x80317A38` (word at `0x80317A3C`), a 4-word pointer
///   run; role unknown.
/// - Observed: `addi r3,r3,84` + `bl 0x801B2E60` once; then a loop that stores
///   `0` at `+0x74`, calls `0x801B3150(+0x6C, +0x54)` and switches on
///   `[this+0x74]`: `1` -> `0x800CEE90`, `2` -> `0x800CEFE0`, `3` ->
///   `0x800CF960`, `4` -> `0x800CF110` until the result is no longer `2`, `5` ->
///   `0x800CF590` the same way, `6` -> `0x801B2F40(+0x54)` then return `0`;
///   every other value branches straight back to the loop head.
///
/// # Arguments
/// * `this` - state object whose `+0x54`/`+0x6C`/`+0x74` words drive the loop
///   (r3).
///
/// # Returns
/// `0` when state `6` is reached; otherwise the function does not return.
///
/// # Confidence
/// medium - every call, offset and compare is literal; the handler names are
/// addresses and the state values are read from `+0x74`.
pub unsafe fn dispatch_nand_commands_800cf9d0(this: u32) -> u32 {
    let d_nand_thread = DNandThread::at(this as usize);
    platform::call1(0x801B_2E60, this.wrapping_add(0x54));
    loop {
        d_nand_thread.set_command(0);
        platform::call2(
            0x801B_3150,
            this.wrapping_add(0x6C),
            this.wrapping_add(0x54),
        );
        match d_nand_thread.command() {
            1 => {
                platform::call1(0x800C_EE90, this);
            }
            2 => {
                platform::call1(0x800C_EFE0, this);
            }
            3 => {
                platform::call1(0x800C_F960, this);
            }
            4 => {
                while platform::call1(0x800C_F110, this) == 2 {}
            }
            5 => {
                while platform::call1(0x800C_F590, this) == 2 {}
            }
            6 => {
                platform::call1(0x801B_2F40, this.wrapping_add(0x54));
                return 0;
            }
            _ => {}
        }
    }
}

/// Frees the object when both the object pointer and the delete flag are
/// positive; sibling of [`free_object_800cc810`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D2FB0`; reached from the
///   data word at `0x80317E10`.
/// - Address: `0x800D2FB0`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x800D2FEC`.
/// - Table: slot `0` of `0x80317E10` (word at `0x80317E10`), a 4-word pointer
///   run; role unknown.
/// - Observed: `cmpi cr0,3,r3,0` + `beq` skip everything for a null `this`;
///   `cmpi cr0,4,r4,0` + `bc 4,1` (`ble`) skip the free; `bl 0x802B9280(this)`;
///   `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object to release (r3); may be null.
/// * `deleting` - positive values run the release (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - instruction-identical to [`free_object_800cc810`].
pub unsafe fn free_object_800d2fb0(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Converts a caller word through `0x8023B300` and forwards it to the object's
/// `+0x04` virtual slot `0xB4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D4E90`; reached from the
///   data word at `0x80317E14`.
/// - Address: `0x800D4E90`, extent `92` bytes, ending at the `bclr 20,0` at
///   `0x800D4EE8`.
/// - Table: slot `1` of `0x80317E10` (word at `0x80317E14`), a 4-word pointer
///   run; role unknown.
/// - Observed: `r31 = entry r5`, `r30 = this`; `r3 = entry r6` +
///   `bl 0x8023B300`, result stored at `r1+8`; `r4 = r31`, `r5 = r1+8`,
///   `r3 = [this+4]`, then `lwz r12,0(r3)` / `lwz r12,0xB4(r12)` / `bcctr`;
///   epilogue leaves the virtual call's `r3`. Entry `r4` is never read.
///
/// # Arguments
/// * `this` - object whose `+0x04` word holds the virtual receiver (r3).
/// * `_arg4` - ignored entry `r4`; the body overwrites it with `r5`.
/// * `arg5` - first argument of the virtual call (entry r5).
/// * `arg6` - converted through `0x8023B300` into the stack slot that becomes
///   the virtual call's second argument (entry r6).
///
/// # Returns
/// The virtual call's `r3`.
///
/// # Confidence
/// medium - the conversion call, stack slot, vtable slot and receiver offset are
/// literal; the slot's semantic name is unknown.
pub unsafe fn forward_res_node_to_member04_vslotb4_800d4e90(this: u32, _arg4: u32, arg5: u32, arg6: u32) -> u32 {
    let obj800d4e90 = Obj800d4e90::at(this as usize);
    let mut temp = platform::GuestLocal::at_frame(8, [0u32; 1]);
    temp[0] = platform::call2(0x8023_B300, arg6, _arg4);
    let object = obj800d4e90.unk_4();
    let vtable = platform::read_u32(object as usize);
    let target = platform::read_u32(vtable as usize + 0xB4);
    platform::call3(
        target as usize,
        object,
        arg5,
        temp.as_mut_ptr() as usize as u32,
    )
}

/// Forwards to the pointer-to-member at `object + 0x24`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D7BF0`; reached from the
///   data word at `0x80318C08`.
/// - Address: `0x800D7BF0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x800D7C1C`.
/// - Table: slot `10` of `0x80318BE0` (word at `0x80318C08`), an 11-word
///   pointer run; role unknown.
/// - Observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,36`, `bl 0x802DCBFC`, nop,
///   epilogue.
///
/// # Arguments
/// * `object` - object whose `+0x24` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset and argument swap are literal; the pattern is
/// the same `+0x24` sibling family as the already-translated `+0x0C` thunks.
pub unsafe fn call_member_pointer_at_24_800d7bf0(object: usize, receiver: usize) -> u32 {
    crate::runtime::cpp::ptmf_scall(
        receiver,
        crate::runtime::cpp::Descriptor::new(object + 0x24),
    )
}

// ---------------------------------------------------------------------------
// 0x80083470 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80083470`.
/// - Address: `0x80083470`, extent `4` bytes, the single word `blr` at
///   `0x80083470`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: slot `6` of `0x8030FE28` (word at `0x8030FE3C`), role unknown.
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
pub unsafe fn noop_80083470() {}

// ---------------------------------------------------------------------------
// 0x80086750 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80086750`.
/// - Address: `0x80086750`, extent `4` bytes, the single word `blr` at
///   `0x80086750`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80310570` (word at `0x80310570`), role unknown.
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
pub unsafe fn noop_80086750() {}

// ---------------------------------------------------------------------------
// 0x80087F30 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80087F30`.
/// - Address: `0x80087F30`, extent `4` bytes, the single word `blr` at
///   `0x80087F30`; the preceding word is zero and the following word is zero.
/// - Table: slot `6` of `0x80310A20` (word at `0x80310A34`), role unknown.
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
pub unsafe fn noop_80087f30() {}
// ---------------------------------------------------------------------------
// 0x8008B4F0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008B4F0`.
/// - Address: `0x8008B4F0`, extent `4` bytes, the single word `blr` at
///   `0x8008B4F0`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: slot `5` of `0x80310CFC` (word at `0x80310D10`), role unknown.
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
pub unsafe fn noop_8008b4f0() {}

// ---------------------------------------------------------------------------
// 0x8008BF40 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008BF40`.
/// - Address: `0x8008BF40`, extent `4` bytes, the single word `blr` at
///   `0x8008BF40`; the preceding word is zero and the following word is zero.
/// - Table: slot `5` of `0x80310CB8` (word at `0x80310CCC`), role unknown.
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
pub unsafe fn noop_8008bf40() {}

// ---------------------------------------------------------------------------
// 0x8008BFB0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008BFB0`.
/// - Address: `0x8008BFB0`, extent `4` bytes, the single word `blr` at
///   `0x8008BFB0`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: slot `5` of `0x80310CD8` (word at `0x80310CEC`), role unknown.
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
pub unsafe fn noop_8008bfb0() {}

// ---------------------------------------------------------------------------
// 0x8008C0A0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008C0A0`.
/// - Address: `0x8008C0A0`, extent `4` bytes, the single word `blr` at
///   `0x8008C0A0`; the preceding word is zero and the following word is zero.
/// - Table: slot `5` of `0x80310D48` (word at `0x80310D5C`), role unknown.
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
pub unsafe fn noop_8008c0a0() {}

// ---------------------------------------------------------------------------
// 0x8008C190 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008C190`.
/// - Address: `0x8008C190`, extent `4` bytes, the single word `blr` at
///   `0x8008C190`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: slot `5` of `0x80310D88` (word at `0x80310D9C`), role unknown.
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
pub unsafe fn noop_8008c190() {}

// ---------------------------------------------------------------------------
// 0x80090430 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80090430`.
/// - Address: `0x80090430`, extent `4` bytes, the single word `blr` at
///   `0x80090430`; the preceding word is zero and the following word is zero.
/// - Table: slot `4` of `0x80311328` (word at `0x80311338`), role unknown.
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
pub unsafe fn noop_80090430() {}

// ---------------------------------------------------------------------------
// 0x80090960 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80090960`.
/// - Address: `0x80090960`, extent `4` bytes, the single word `blr` at
///   `0x80090960`; the preceding word is zero and the following word is zero.
/// - Table: slot `4` of `0x80311344` (word at `0x80311354`), role unknown.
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
pub unsafe fn noop_80090960() {}

// ---------------------------------------------------------------------------
// 0x80090970 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80090970`.
/// - Address: `0x80090970`, extent `4` bytes, the single word `blr` at
///   `0x80090970`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of `0x80311344` (word at `0x80311350`), role unknown.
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
pub unsafe fn noop_80090970() {}

// ---------------------------------------------------------------------------
// 0x80090980 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80090980`.
/// - Address: `0x80090980`, extent `4` bytes, the single word `blr` at
///   `0x80090980`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of `0x80311344` (word at `0x8031134C`), role unknown.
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
pub unsafe fn noop_80090980() {}

// ---------------------------------------------------------------------------
// 0x80090990 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80090990`.
/// - Address: `0x80090990`, extent `4` bytes, the single word `blr` at
///   `0x80090990`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80311344` (word at `0x80311348`), role unknown.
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
pub unsafe fn noop_80090990() {}

// ---------------------------------------------------------------------------
// 0x80092010 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80092010`.
/// - Address: `0x80092010`, extent `4` bytes, the single word `blr` at
///   `0x80092010`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: slot `3` of `0x803115F0` (word at `0x803115FC`), role unknown.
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
pub unsafe fn noop_80092010() {}

// ---------------------------------------------------------------------------
// 0x80092020 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80092020`.
/// - Address: `0x80092020`, extent `4` bytes, the single word `blr` at
///   `0x80092020`; the preceding word is zero and the following word is zero.
/// - Table: slot `4` of `0x803115F0` (word at `0x80311600`), role unknown.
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
pub unsafe fn noop_80092020() {}

// ---------------------------------------------------------------------------
// 0x80092CA0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80092CA0`.
/// - Address: `0x80092CA0`, extent `4` bytes, the single word `blr` at
///   `0x80092CA0`; the preceding word is zero and the following word is zero.
/// - Table: slot `4` of `0x80311634` (word at `0x80311644`), role unknown.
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
pub unsafe fn noop_80092ca0() {}

// ---------------------------------------------------------------------------
// 0x80098F70 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80098F70`.
/// - Address: `0x80098F70`, extent `4` bytes, the single word `blr` at
///   `0x80098F70`; the preceding word is zero and the following word is zero.
/// - Table: the lone pointer word at `0x80312414` (no run), role unknown.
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
pub unsafe fn noop_80098f70() {}

// ---------------------------------------------------------------------------
// 0x8009F000 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8009F000`.
/// - Address: `0x8009F000`, extent `4` bytes, the single word `blr` at
///   `0x8009F000`; the preceding word is zero and the following word is zero.
/// - Table: slot `165` of `0x803130F8` (word at `0x8031338C`), role unknown.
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
pub unsafe fn noop_8009f000() {}

// ---------------------------------------------------------------------------
// 0x800B7EB0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B7EB0`.
/// - Address: `0x800B7EB0`, extent `4` bytes, the single word `blr` at
///   `0x800B7EB0`; the preceding word is zero and the following word is zero.
/// - Table: slot `8` of `0x803158E0` (word at `0x80315900`), role unknown.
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
pub unsafe fn noop_800b7eb0() {}

// ---------------------------------------------------------------------------
// 0x800B7EC0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B7EC0`.
/// - Address: `0x800B7EC0`, extent `4` bytes, the single word `blr` at
///   `0x800B7EC0`; the preceding word is zero and the following word is zero.
/// - Table: slot `4` of `0x803158E0` (word at `0x803158F0`), role unknown.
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
pub unsafe fn noop_800b7ec0() {}

// ---------------------------------------------------------------------------
// 0x800B7ED0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B7ED0`.
/// - Address: `0x800B7ED0`, extent `4` bytes, the single word `blr` at
///   `0x800B7ED0`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of `0x803158E0` (word at `0x803158EC`), role unknown.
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
pub unsafe fn noop_800b7ed0() {}

// ---------------------------------------------------------------------------
// 0x800B7EE0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B7EE0`.
/// - Address: `0x800B7EE0`, extent `4` bytes, the single word `blr` at
///   `0x800B7EE0`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of `0x803158E0` (word at `0x803158E8`), role unknown.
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
pub unsafe fn noop_800b7ee0() {}

// ---------------------------------------------------------------------------
// 0x800B7EF0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B7EF0`.
/// - Address: `0x800B7EF0`, extent `4` bytes, the single word `blr` at
///   `0x800B7EF0`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x803158E0` (word at `0x803158E4`), role unknown.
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
pub unsafe fn noop_800b7ef0() {}

// ---------------------------------------------------------------------------
// 0x800BA220 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BA220`.
/// - Address: `0x800BA220`, extent `4` bytes, the single word `blr` at
///   `0x800BA220`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: the lone pointer word at `0x80315948` (no run), role unknown.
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
pub unsafe fn iggy_wan_kusari_initialize_state_ready() {}

// ---------------------------------------------------------------------------
// 0x800BA230 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BA230`.
/// - Address: `0x800BA230`, extent `4` bytes, the single word `blr` at
///   `0x800BA230`; the preceding word is zero and the following word is zero.
/// - Table: the lone pointer word at `0x80315930` (no run), role unknown.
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
pub unsafe fn iggy_wan_kusari_finalize_state_ready() {}

// ---------------------------------------------------------------------------
// 0x800BA2C0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BA2C0`.
/// - Address: `0x800BA2C0`, extent `4` bytes, the single word `blr` at
///   `0x800BA2C0`; the preceding word is zero and the following word is zero.
/// - Table: the lone pointer word at `0x8031596C` (no run), role unknown.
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
pub unsafe fn iggy_wan_kusari_initialize_state_normal() {}

// ---------------------------------------------------------------------------
// 0x800BA2D0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BA2D0`.
/// - Address: `0x800BA2D0`, extent `4` bytes, the single word `blr` at
///   `0x800BA2D0`; the preceding word is zero and the following word is zero.
/// - Table: the lone pointer word at `0x80315954` (no run), role unknown.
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
pub unsafe fn iggy_wan_kusari_finalize_state_normal() {}

// ---------------------------------------------------------------------------
// 0x800BA350 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BA350`.
/// - Address: `0x800BA350`, extent `4` bytes, the single word `blr` at
///   `0x800BA350`; the preceding word is zero and the following word is zero.
/// - Table: the lone pointer word at `0x80315990` (no run), role unknown.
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
pub unsafe fn iggy_wan_kusari_initialize_state_tight() {}

// ---------------------------------------------------------------------------
// 0x800BA360 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BA360`.
/// - Address: `0x800BA360`, extent `4` bytes, the single word `blr` at
///   `0x800BA360`; the preceding word is zero and the following word is zero.
/// - Table: the lone pointer word at `0x80315978` (no run), role unknown.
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
pub unsafe fn iggy_wan_kusari_finalize_state_tight() {}

// ---------------------------------------------------------------------------
// 0x800BA380 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BA380`.
/// - Address: `0x800BA380`, extent `4` bytes, the single word `blr` at
///   `0x800BA380`; the preceding word is zero and the following word is zero.
/// - Table: the lone pointer word at `0x803159B4` (no run), role unknown.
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
pub unsafe fn iggy_wan_kusari_initialize_state_release() {}

// ---------------------------------------------------------------------------
// 0x800BA390 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BA390`.
/// - Address: `0x800BA390`, extent `4` bytes, the single word `blr` at
///   `0x800BA390`; the preceding word is zero and the following word is zero.
/// - Table: the lone pointer word at `0x8031599C` (no run), role unknown.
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
pub unsafe fn iggy_wan_kusari_finalize_state_release() {}


// ===========================================================================
// Lane P26 (leaf slice `l05`) - 28 four-byte leaves in `0x800BA470..0x800C7060`
// ===========================================================================
//
// 28 pointer-table targets whose whole body is one `blr` (`0x4E800020`).
// Every start was re-read from `work/dol/main.elf`: the preceding word is
// zero (or `blr` at two starts) and the following word is zero, so the
// measured extent is exactly four bytes. No argument was invented.

// ---------------------------------------------------------------------------
// 0x800BA470 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BA470`.
/// - Address: `0x800BA470`, extent `4` bytes, the single word `blr` at
///   `0x800BA470`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of the 12-byte record table at `0x803159A4` (word at
///   `0x803159C0`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dIgGyWanKusari_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn iggy_wan_kusari_finalize_state_collapse() {}

// ---------------------------------------------------------------------------
// 0x800BA520 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BA520`.
/// - Address: `0x800BA520`, extent `4` bytes, the single word `blr` at
///   `0x800BA520`; the preceding word is zero and the following word is zero.
/// - Table: slot `7` of the 12-byte record table at `0x803159A4` (word at
///   `0x803159FC`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dIgGyWanKusari_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn iggy_wan_kusari_initialize_state_dead() {}

// ---------------------------------------------------------------------------
// 0x800BA530 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BA530`.
/// - Address: `0x800BA530`, extent `4` bytes, the single word `blr` at
///   `0x800BA530`; the preceding word is zero and the following word is zero.
/// - Table: slot `5` of the 12-byte record table at `0x803159A4` (word at
///   `0x803159E4`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dIgGyWanKusari_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn iggy_wan_kusari_finalize_state_dead() {}

// ---------------------------------------------------------------------------
// 0x800BA540 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BA540`.
/// - Address: `0x800BA540`, extent `4` bytes, the single word `blr` at
///   `0x800BA540`; the preceding word is zero and the following word is zero.
/// - Table: slot `6` of the 12-byte record table at `0x803159A4` (word at
///   `0x803159F0`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dIgGyWanKusari_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn iggy_wan_kusari_execute_state_dead() {}

// ---------------------------------------------------------------------------
// 0x800C5550 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C5550`.
/// - Address: `0x800C5550`, extent `4` bytes, the single word `blr` at
///   `0x800C5550`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316D48`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_initialize_state_idle() {}

// ---------------------------------------------------------------------------
// 0x800C5560 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C5560`.
/// - Address: `0x800C5560`, extent `4` bytes, the single word `blr` at
///   `0x800C5560`; the preceding word is zero and the following word is zero.
/// - Table: slot `0` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316D30`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_idle() {}

// ---------------------------------------------------------------------------
// 0x800C5570 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C5570`.
/// - Address: `0x800C5570`, extent `4` bytes, the single word `blr` at
///   `0x800C5570`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316D3C`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_execute_state_idle() {}

// ---------------------------------------------------------------------------
// 0x800C5580 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C5580`.
/// - Address: `0x800C5580`, extent `4` bytes, the single word `blr` at
///   `0x800C5580`; the preceding word is zero and the following word is zero.
/// - Table: slot `5` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316D6C`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_initialize_state_fall_down() {}

// ---------------------------------------------------------------------------
// 0x800C5590 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C5590`.
/// - Address: `0x800C5590`, extent `4` bytes, the single word `blr` at
///   `0x800C5590`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316D54`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_fall_down() {}

// ---------------------------------------------------------------------------
// 0x800C5640 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C5640`.
/// - Address: `0x800C5640`, extent `4` bytes, the single word `blr` at
///   `0x800C5640`; the preceding word is zero and the following word is zero.
/// - Table: slot `6` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316D78`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_left45() {}

// ---------------------------------------------------------------------------
// 0x800C5790 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C5790`.
/// - Address: `0x800C5790`, extent `4` bytes, the single word `blr` at
///   `0x800C5790`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `9` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316D9C`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_right45() {}

// ---------------------------------------------------------------------------
// 0x800C58E0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C58E0`.
/// - Address: `0x800C58E0`, extent `4` bytes, the single word `blr` at
///   `0x800C58E0`; the preceding word is zero and the following word is zero.
/// - Table: slot `12` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316DC0`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_side() {}

// ---------------------------------------------------------------------------
// 0x800C5A10 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C5A10`.
/// - Address: `0x800C5A10`, extent `4` bytes, the single word `blr` at
///   `0x800C5A10`; the preceding word is zero and the following word is zero.
/// - Table: slot `15` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316DE4`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_height() {}

// ---------------------------------------------------------------------------
// 0x800C5B40 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C5B40`.
/// - Address: `0x800C5B40`, extent `4` bytes, the single word `blr` at
///   `0x800C5B40`; the preceding word is zero and the following word is zero.
/// - Table: slot `18` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316E08`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_corner_height_line() {}

// ---------------------------------------------------------------------------
// 0x800C5C80 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C5C80`.
/// - Address: `0x800C5C80`, extent `4` bytes, the single word `blr` at
///   `0x800C5C80`; the preceding word is zero and the following word is zero.
/// - Table: slot `21` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316E2C`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_corner_side_line() {}

// ---------------------------------------------------------------------------
// 0x800C5DE0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C5DE0`.
/// - Address: `0x800C5DE0`, extent `4` bytes, the single word `blr` at
///   `0x800C5DE0`; the preceding word is zero and the following word is zero.
/// - Table: slot `24` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316E50`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_left30_left() {}

// ---------------------------------------------------------------------------
// 0x800C5FF0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C5FF0`.
/// - Address: `0x800C5FF0`, extent `4` bytes, the single word `blr` at
///   `0x800C5FF0`; the preceding word is zero and the following word is zero.
/// - Table: slot `27` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316E74`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_left30_right() {}

// ---------------------------------------------------------------------------
// 0x800C61F0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C61F0`.
/// - Address: `0x800C61F0`, extent `4` bytes, the single word `blr` at
///   `0x800C61F0`; the preceding word is zero and the following word is zero.
/// - Table: slot `30` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316E98`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_right30_left() {}

// ---------------------------------------------------------------------------
// 0x800C6400 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C6400`.
/// - Address: `0x800C6400`, extent `4` bytes, the single word `blr` at
///   `0x800C6400`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `33` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316EBC`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_right30_right() {}

// ---------------------------------------------------------------------------
// 0x800C6620 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C6620`.
/// - Address: `0x800C6620`, extent `4` bytes, the single word `blr` at
///   `0x800C6620`; the preceding word is zero and the following word is zero.
/// - Table: slot `36` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316EE0`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_left60_up() {}

// ---------------------------------------------------------------------------
// 0x800C6840 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C6840`.
/// - Address: `0x800C6840`, extent `4` bytes, the single word `blr` at
///   `0x800C6840`; the preceding word is zero and the following word is zero.
/// - Table: slot `39` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316F04`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_left60_down() {}

// ---------------------------------------------------------------------------
// 0x800C6A60 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C6A60`.
/// - Address: `0x800C6A60`, extent `4` bytes, the single word `blr` at
///   `0x800C6A60`; the preceding word is zero and the following word is zero.
/// - Table: slot `42` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316F28`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_right60_down() {}

// ---------------------------------------------------------------------------
// 0x800C6C70 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C6C70`.
/// - Address: `0x800C6C70`, extent `4` bytes, the single word `blr` at
///   `0x800C6C70`; the preceding word is zero and the following word is zero.
/// - Table: slot `45` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316F4C`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_right60_up() {}

// ---------------------------------------------------------------------------
// 0x800C6E60 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C6E60`.
/// - Address: `0x800C6E60`, extent `4` bytes, the single word `blr` at
///   `0x800C6E60`; the preceding word is zero and the following word is zero.
/// - Table: slot `48` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316F70`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_circle() {}

// ---------------------------------------------------------------------------
// 0x800C6F40 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C6F40`.
/// - Address: `0x800C6F40`, extent `4` bytes, the single word `blr` at
///   `0x800C6F40`; the preceding word is zero and the following word is zero.
/// - Table: slot `51` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316F94`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_circle2x2_leftup() {}

// ---------------------------------------------------------------------------
// 0x800C6FA0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C6FA0`.
/// - Address: `0x800C6FA0`, extent `4` bytes, the single word `blr` at
///   `0x800C6FA0`; the preceding word is zero and the following word is zero.
/// - Table: slot `54` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316FB8`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_circle2x2_rightup() {}

// ---------------------------------------------------------------------------
// 0x800C7000 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C7000`.
/// - Address: `0x800C7000`, extent `4` bytes, the single word `blr` at
///   `0x800C7000`; the preceding word is zero and the following word is zero.
/// - Table: slot `57` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80316FDC`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_circle2x2_left_down() {}

// ---------------------------------------------------------------------------
// 0x800C7060 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C7060`.
/// - Address: `0x800C7060`, extent `4` bytes, the single word `blr` at
///   `0x800C7060`; the preceding word is zero and the following word is zero.
/// - Table: slot `60` of the 12-byte record table at `0x80316D2C` (word at
///   `0x80317000`; the record layout is `-1`, a handler word, `0`). The run ends at
///   the `dLineMng_c::StateID_*` name strings, so the table is inferred to be
///   that class's state-handler table.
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
pub unsafe fn line_mng_finalize_state_circle2x2_right_down() {}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P40 - unreferenced starts of slice r06
// (0x800A5460..0x800B95D8)
//
// `scan-text.mjs` found these starts in executable `.text` that no data word
// names; the preceding word is a `blr`, a branch or zero. Every extent below
// was walked to the function's own `bclr 20,0`. Interior return labels that
// the scan also proposed are recorded in `work/phase15/lane-P40.md`.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 0x800A76E0 - advance the +0x140 step counter, return a 64-unit value
// ---------------------------------------------------------------------------

/// Advances the `+0x140` counter and returns `1000.0 + 64.0 * old_counter`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800A76E0`; the start is
///   unreferenced by any data word (slice r06).
/// - Address: `0x800A76E0`, extent `84` bytes, ending at the `bclr 20,0` at
///   `0x800A7730`.
/// - Table: none - no pointer site in the shipped image.
/// - Observed: `stwu r1,-0x10`; `lis r0,0x4330` / `xoris r5,0x8000` /
///   `lfd f2,0x8042C3E8` (the unsigned-to-double `2^52` bias); `lwz r5,0x140`
///   then `addi r0,r5,1` stored back; `fsubs` converts the old counter,
///   `fmuls` by `0x8042C3E0` (`64.0f`) and `fadds` with `0x8042C3DC`
///   (`1000.0f`); `cmpi r0,4` / `blt` skips `stw 0,0x140`.
///
/// # Arguments
/// * `this` - object whose `+0x140` counter is advanced (`r3`).
///
/// # Returns
/// `1000.0 + 64.0 * old_counter` in `f1`; the counter wraps to `0` when the
/// new value reaches `4`.
///
/// # Confidence
/// medium - every instruction, constant and store is literal; the counter's
/// role is inferred from the wrap and the arithmetic.
pub unsafe fn next_cycle_value_800a76e0(this: u32) -> f32 {
    let obj800a76e0 = Obj800a76e0::at(this as usize);
    let count = obj800a76e0.unk_140();
    let next = count.wrapping_add(1);
    obj800a76e0.set_unk_140(next);

    let biased = 0x4330_0000_0000_0000u64 | ((count ^ 0x8000_0000) as u64);
    let index = platform::fsubs(
        f64::from_bits(biased),
        f64::from_bits(0x4330_0000_8000_0000),
    );
    let value = platform::fadds(
        platform::read_f32(0x8042_C3DC) as f64,
        platform::fmuls(platform::read_f32(0x8042_C3E0) as f64, index as f64) as f64,
    );

    // `cmpwi r0,4` / `blt`: a signed compare.
    if next as i32 >= 4 {
        obj800a76e0.set_unk_140(0);
    }
    value
}

// ---------------------------------------------------------------------------
// 0x800A7740 - advance the +0x144 step counter, return a 64-unit value
// ---------------------------------------------------------------------------

/// Advances the `+0x144` counter and returns `1200.0 + 64.0 * old_counter`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800A7740`; the start is
///   unreferenced by any data word (slice r06).
/// - Address: `0x800A7740`, extent `84` bytes, ending at the `bclr 20,0` at
///   `0x800A7790`.
/// - Table: none - no pointer site in the shipped image.
/// - Observed: the same shape as [`next_cycle_value_800a76e0`] with `+0x144` instead of
///   `+0x140`, `cmpi r0,8` instead of `4`, and `0x8042C3F0` (`1200.0f`) as
///   the added constant; `0x8042C3E0` (`64.0f`) is the multiplier and
///   `0x8042C3E8` the `2^52` bias.
///
/// # Arguments
/// * `this` - object whose `+0x144` counter is advanced (`r3`).
///
/// # Returns
/// `1200.0 + 64.0 * old_counter` in `f1`; the counter wraps to `0` when the
/// new value reaches `8`.
///
/// # Confidence
/// medium - the instruction sequence is identical to [`next_cycle_value_800a76e0`] apart
/// from the two literals, both read from the listing.
pub unsafe fn next_cycle_value_800a7740(this: u32) -> f32 {
    let obj800a7740 = Obj800a7740::at(this as usize);
    let count = obj800a7740.unk_144();
    let next = count.wrapping_add(1);
    obj800a7740.set_unk_144(next);

    let biased = 0x4330_0000_0000_0000u64 | ((count ^ 0x8000_0000) as u64);
    let index = platform::fsubs(
        f64::from_bits(biased),
        f64::from_bits(0x4330_0000_8000_0000),
    );
    let value = platform::fadds(
        platform::read_f32(0x8042_C3F0) as f64,
        platform::fmuls(platform::read_f32(0x8042_C3E0) as f64, index as f64) as f64,
    );

    // `cmpwi r0,8` / `blt`: a signed compare.
    if next as i32 >= 8 {
        obj800a7740.set_unk_144(0);
    }
    value
}

// ---------------------------------------------------------------------------
// 0x800AECB0 - empty leaf (no data reference)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800AECB0`; unreferenced by
///   data (slice r06).
/// - Address: `0x800AECB0`, extent `4` bytes, the single word `blr`; the
///   preceding word at `0x800AECAC` is `b 0x801662F0` and the following two
///   words are zero.
/// - Table: none - no pointer site in the shipped image.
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
/// high - the 4-byte body is exactly one `blr`.
pub unsafe fn noop_800aecb0() {}

// ---------------------------------------------------------------------------
// 0x800B1100 - insert-or-update a 32-entry 8-byte record table
// ---------------------------------------------------------------------------

/// Finds a record by two truncated float coordinates, or appends a new one,
/// and stores a caller value in its `+6` halfword.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B1100`; unreferenced by
///   data (slice r06).
/// - Address: `0x800B1100`, extent `196` bytes, ending at the `bclr 20,0` at
///   `0x800B11C0`.
/// - Table: none - no pointer site in the shipped image.
/// - Observed: `fctiwz` on `f1`/`f2` then `stfd`/`lwz` extract both integers;
///   `rlwinm ...,0,16,31` keeps their low halfwords; `ctr = 32` drives a
///   32-record loop over 8-byte records at `r3`: compare record `+0` with
///   `r4` (`cmpl`), `+2` and `+4` with the two halfwords; on a match store
///   `r5` at `+6` and return `1`; the first record whose `+0` is `0xFFFF`
///   stops the scan (`mr r12,r31` then `b`), and the body then writes `r4`,
///   the two halfwords and `r5` into that slot and returns `1`; a full table
///   returns `0`.
///
/// # Arguments
/// * `this` - table base, 32 records of 8 bytes (`r3`).
/// * `key` - full-word key compared against the record's `+0` halfword (`r4`).
/// * `value` - halfword stored at the record's `+6` (`r5`).
/// * `x` - coordinate truncated to an integer, low halfword compared (`f1`).
/// * `y` - second coordinate, truncated the same way (`f2`).
///
/// # Returns
/// `1` when a record was matched or appended, `0` when the table is full.
///
/// # Confidence
/// high - the `fctiwz` truncation, both masks, the 32-iteration count, the
/// two halfword compares and every store are literal.
pub unsafe fn upsert_keyed_record_800b1100(this: u32, key: u32, value: u16, x: f32, y: f32) -> u32 {
    let key_x = ((x as i32) as u32) & 0xFFFF;
    let key_y = ((y as i32) as u32) & 0xFFFF;

    let mut index = 0u32;
    let mut first_free = 32u32;
    let mut record = this;
    while index < 32 {
        let field0 = Obj800b1100::at(record as usize).unk_0();
        if key == field0 as u32
            && key_x == Obj800b1100::at(record as usize).unk_2() as u32
            && key_y == Obj800b1100::at(record as usize).unk_4() as u32
        {
            Obj800b1100::at(record as usize).set_unk_6(value);
            return 1;
        }
        if field0 == 0xFFFF {
            first_free = index;
            break;
        }
        record = record.wrapping_add(8);
        index += 1;
    }

    if first_free >= 32 {
        return 0;
    }
    let slot = this.wrapping_add(first_free * 8);
    let slot_view = Obj800b1100Slot::at(slot as usize);
    slot_view.set_unk_0(key as u16);
    slot_view.set_unk_2(key_x as u16);
    slot_view.set_unk_4(key_y as u16);
    slot_view.set_unk_6(value);
    1
}

// ---------------------------------------------------------------------------
// 0x800B19A4 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B19A4`; unreferenced by
///   data (slice r06).
/// - Address: `0x800B19A4`, extent `4` bytes, the single word `blr`; the
///   preceding word at `0x800B19A0` is `b 0x80006EA0` and the following words
///   are zero.
/// - Table: none - no pointer site in the shipped image.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`.
pub unsafe fn noop_800b19a4() {}

// ---------------------------------------------------------------------------
// 0x800B3504 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B3504`; unreferenced by
///   data (slice r06).
/// - Address: `0x800B3504`, extent `4` bytes, the single word `blr`; the
///   preceding word at `0x800B3500` is `b 0x8010CEB0` and the following words
///   are zero.
/// - Table: none - no pointer site in the shipped image.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`.
pub unsafe fn noop_800b3504() {}

// ---------------------------------------------------------------------------
// 0x800B35A4 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B35A4`; unreferenced by
///   data (slice r06).
/// - Address: `0x800B35A4`, extent `4` bytes, the single word `blr`; the
///   preceding word at `0x800B35A0` is `b 0x8010CEF0` and the following words
///   are zero.
/// - Table: none - no pointer site in the shipped image.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`.
pub unsafe fn noop_800b35a4() {}

// ---------------------------------------------------------------------------
// 0x800B3710 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B3710`; unreferenced by
///   data (slice r06).
/// - Address: `0x800B3710`, extent `4` bytes, the single word `blr`; the
///   preceding word at `0x800B370C` is `b 0x801571A0` and the following words
///   are zero.
/// - Table: none - no pointer site in the shipped image.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`.
pub unsafe fn noop_800b3710() {}

// ---------------------------------------------------------------------------
// 0x800B3748 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B3748`; unreferenced by
///   data (slice r06).
/// - Address: `0x800B3748`, extent `4` bytes, the single word `blr`; the
///   preceding word at `0x800B3744` is `b 0x801571B0` and the following words
///   are zero.
/// - Table: none - no pointer site in the shipped image.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`.
pub unsafe fn noop_800b3748() {}

// ---------------------------------------------------------------------------
// 0x800B3778 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B3778`; unreferenced by
///   data (slice r06).
/// - Address: `0x800B3778`, extent `4` bytes, the single word `blr`; the
///   preceding word at `0x800B3774` is `b 0x80157220` and the following words
///   are zero.
/// - Table: none - no pointer site in the shipped image.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`.
pub unsafe fn noop_800b3778() {}

// ---------------------------------------------------------------------------
// 0x800B37A0 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B37A0`; unreferenced by
///   data (slice r06).
/// - Address: `0x800B37A0`, extent `4` bytes, the single word `blr`; the
///   preceding word at `0x800B379C` is `b 0x80157310` and the following words
///   are zero.
/// - Table: none - no pointer site in the shipped image.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`.
pub unsafe fn noop_800b37a0() {}

// ---------------------------------------------------------------------------
// 0x800B37D0 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B37D0`; unreferenced by
///   data (slice r06).
/// - Address: `0x800B37D0`, extent `4` bytes, the single word `blr`; the
///   preceding word at `0x800B37CC` is `b 0x80157360` and the following words
///   are zero.
/// - Table: none - no pointer site in the shipped image.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`.
pub unsafe fn noop_800b37d0() {}

// ---------------------------------------------------------------------------
// 0x800B4CA0 - publish a record translation and rescale it
// ---------------------------------------------------------------------------

/// Copies three words of the active record into the caller's vector and calls
/// `0x800B37E0` to rescale it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B4CA0`; unreferenced by
///   data (slice r06).
/// - Address: `0x800B4CA0`, extent `200` bytes, ending at the `bclr 20,0` at
///   `0x800B4D64`.
/// - Table: none - no pointer site in the shipped image.
/// - Observed: `lwz r4,0x8042A1C8` (`r13-0x54B8`) and `lwz r4,0x11EC(r4)`,
///   both returning when zero; `lwz r30,0x2C8(r4)`; `lfs` of `r30+0x90` and
///   `r30+0xA0`; stores those words at `r3+0` and `r3+4` and the SDA2 single
///   `0x8042C57C` (`0.0`) at `r3+8`; `li r4,0`; `bl 0x800B37E0(r3, 0)`.
///
/// # Arguments
/// * `this` - caller's three-float vector (`r3`); also the callee's receiver.
///
/// # Returns
/// Nothing.
///
/// # Note
/// The listing also spills `r30+0x84..0xB0` into its own frame (`r1+8..0x34`);
/// those words are never read again and no argument points at them, so the
/// dead spill is not reproduced.
///
/// # Confidence
/// medium - the two null gates, the record offsets, the three stores, the
/// `r4 = 0` and the call are literal; the dead stack copy is the only part
/// left out, and `0x800B37E0` reads only `r3`/`r4`.
pub unsafe fn load_record_position_800b4ca0(this: u32) {
    let obj800b4ca0 = Obj800b4ca0::at(this as usize);
    let context = platform::read_u32(0x8042_A1C8);
    let context_view = Obj800b4ca0Context::at(context as usize);
    if context == 0 {
        return;
    }
    let owner = context_view.unk_11ec();
    let owner_view = Obj800b4ca0Owner::at(owner as usize);
    if owner == 0 {
        return;
    }
    let record = owner_view.unk_2c8();
    let record_view = Obj800b4ca0Record::at(record as usize);
    obj800b4ca0.set_unk_0(record_view.unk_90());
    obj800b4ca0.set_unk_4(record_view.unk_a0());
    // `stfs f0,8(r3)` stores `lfs f0,-0x6B04(r2)` (`0.0`), not `r30+0xB0`.
    obj800b4ca0.set_unk_8(platform::read_f32(0x8042_C57C));
    platform::call2(0x800B_37E0, this, 0);
}

// ---------------------------------------------------------------------------
// 0x800B66F0 - initialise the +0xC4 collision record from an argument block
// ---------------------------------------------------------------------------

/// Binds the `+0xC4` collision record to `arg4`, links it, and derives two
/// position floats from the argument's pair and the bound child's `+0xAC`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B66F0`; unreferenced by
///   data (slice r06).
/// - Address: `0x800B66F0`, extent `148` bytes, ending at the `bclr 20,0` at
///   `0x800B6780`.
/// - Table: none - no pointer site in the shipped image.
/// - Observed: `bl 0x8008C3E0(this+0xC4, [this+0x224], arg4)` copies the
///   parameter block; `bl 0x8008C330(this+0xC4)` links it; `lfs f3,0(arg4)` /
///   `lfs f2,4(arg4)`; `lfs f1,0x80(this)` / `lfs f0,0x84(this)`; `fadds`
///   forms `x + f3` and `y + f2`; `stb 0,0x162(this)`; `lwz r3,[this+0x224]`;
///   `stw 0,0xDC(this)`; `stfs f3,0x214` / `stfs f2,0x218`; `fsubs` with the
///   child's `+0xAC`/`+0xB0` stores `+0xE0`/`+0xE4`.
///
/// # Arguments
/// * `this` - owner object (`r3`).
/// * `block` - 0x24-byte collision parameter block copied by `0x8008C3E0`
///   (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every offset, store and call is literal; `0x8008C3E0`'s own
/// listing shows it copies the block, `0x8008C330` links the record, and the
/// child is the `+0x224` pointer.
pub unsafe fn bind_collision_c4_at_offset_800b66f0(this: u32, block: u32) {
    let block_view = Obj800b66f0Block::at(block as usize);
    let obj800b66f0 = Obj800b66f0::at(this as usize);
    let child = obj800b66f0.unk_224();
    let child_view = Obj800b66f0Child::at(child as usize);
    platform::call3(
        0x8008_C3E0,
        this.wrapping_add(0xC4),
        child,
        block,
    );
    platform::call1(0x8008_C330, this.wrapping_add(0xC4));

    let x = block_view.unk_0();
    let y = block_view.unk_4();
    let sum_x = platform::fadds(
        obj800b66f0.unk_80() as f64,
        x as f64,
    );
    let sum_y = platform::fadds(
        obj800b66f0.unk_84() as f64,
        y as f64,
    );

    obj800b66f0.set_unk_162(0);
    obj800b66f0.set_unk_dc(0);
    obj800b66f0.set_unk_214(x);
    obj800b66f0.set_unk_218(y);
    obj800b66f0.set_unk_e4(platform::fsubs(sum_y as f64, child_view.unk_b0() as f64));
    obj800b66f0.set_unk_e0(platform::fsubs(sum_x as f64, child_view.unk_ac() as f64));
}

// ---------------------------------------------------------------------------
// 0x800B6790 - initialise the +0x168 collision record from an argument block
// ---------------------------------------------------------------------------

/// Same collision bind as [`bind_collision_c4_at_offset_800b66f0`] for the `+0x168` record, with the
/// `+0x206`/`+0x180` flags set to `1` and different slot offsets.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B6790`; unreferenced by
///   data (slice r06).
/// - Address: `0x800B6790`, extent `148` bytes, ending at the `bclr 20,0` at
///   `0x800B6820`.
/// - Table: none - no pointer site in the shipped image.
/// - Observed: `bl 0x8008C3E0(this+0x168, [this+0x224], arg4)`;
///   `bl 0x8008C330(this+0x168)`; `lfs f3,0(arg4)` / `lfs f2,4(arg4)`;
///   `li r0,1`; `lfs f1,0x80(this)` / `lfs f0,0x84(this)`;
///   `stb 1,0x206(this)` / `stw 1,0x180(this)`; `stfs f3,0x21C` /
///   `stfs f2,0x220`; `fsubs` with the child's `+0xAC`/`+0xB0` stores
///   `+0x184`/`+0x188`.
///
/// # Arguments
/// * `this` - owner object (`r3`).
/// * `block` - parameter block copied by `0x8008C3E0` (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the sequence matches [`bind_collision_c4_at_offset_800b66f0`] instruction for instruction;
/// only the record offset, the flag stores and the four float slots differ.
pub unsafe fn bind_collision_168_at_offset_800b6790(this: u32, block: u32) {
    let block_view = Obj800b6790Block::at(block as usize);
    let obj800b6790 = Obj800b6790::at(this as usize);
    let child = obj800b6790.unk_224();
    let child_view = Obj800b6790Child::at(child as usize);
    platform::call3(
        0x8008_C3E0,
        this.wrapping_add(0x168),
        child,
        block,
    );
    platform::call1(0x8008_C330, this.wrapping_add(0x168));

    let x = block_view.unk_0();
    let y = block_view.unk_4();
    let sum_x = platform::fadds(
        obj800b6790.unk_80() as f64,
        x as f64,
    );
    let sum_y = platform::fadds(
        obj800b6790.unk_84() as f64,
        y as f64,
    );

    obj800b6790.set_unk_206(1);
    obj800b6790.set_unk_180(1);
    obj800b6790.set_unk_21c(x);
    obj800b6790.set_unk_220(y);
    obj800b6790.set_unk_188(platform::fsubs(sum_y as f64, child_view.unk_b0() as f64));
    obj800b6790.set_unk_184(platform::fsubs(sum_x as f64, child_view.unk_ac() as f64));
}

// ---------------------------------------------------------------------------
// Lane P38 (refslice r04): one untabled start with no data pointer in this
// range. The other r04 addresses above `0x80080000` were interior returns or
// too oblique to settle and are recorded in `work/phase15/lane-P38.md`.
// ---------------------------------------------------------------------------

/// Sizes two dimensions to 24-byte records, calls `0x801C6BA0`, and returns the
/// result plus `0x20`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x80087CB0`, extent `0x40` bytes (end `0x80087CF0`), ending at
///   the `bclr 20,0`.
/// - Table: none - unreferenced by data; the preceding word is the `b` at
///   `0x80087CA8` (target `0x80087CB0`) and the following word is zero.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r3 = r4*24` masked to `u16`;
///   `r4 = r5*24` masked to `u16`; `r5 = 5`, `r6 = 0`, `r7 = 0`;
///   `bl 0x801C6BA0`; epilogue returns `r3+0x20`. The incoming `r3` is
///   overwritten before use.
///
/// # Arguments
/// * `_this` - ignored; the original stores over `r3` at `0x80087CB8`.
/// * `a` - scaled by 24 and masked to 16 bits into the first argument (`r4`).
/// * `b` - scaled by 24 and masked to 16 bits into the second argument (`r5`).
///
/// # Returns
/// The `0x801C6BA0` result plus `0x20`.
///
/// # Safety
/// `0x801C6BA0` must accept the five integer arguments shown.
///
/// # Confidence
/// high - both multiplications, both masks, the literal `5/0/0` arguments and
/// the `+0x20` are literal; only the meaning of the two dimensions is
/// inferred.
pub unsafe fn get_grid_tex_buffer_size_80087cb0(_this: u32, a: u32, b: u32) -> u32 {
    let first = a.wrapping_mul(24) & 0xFFFF;
    let second = b.wrapping_mul(24) & 0xFFFF;
    platform::call5(0x801C_6BA0, first, second, 5, 0, 0) + 0x20
}

// ---------------------------------------------------------------------------
// Lane P62 (u-slice u03): fifteen data-referenced untabled starts from
// `work/phase15/u2/u03.tsv`. Every entry starts with `stwu r1`; the word
// before each address is a `blr`, a `b`, a `bcctr 20,0` tail or zero, and
// every extent was walked to the function's own `bclr 20,0`. Skips are in
// `work/phase15/lane-P62.md`; no ledger row is added.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 0x8008FD20 - type filter over the SDA flag byte and the object kind
// ---------------------------------------------------------------------------

/// Returns `1` when `+0x11D` is set, or when the SDA filter bit is set and
/// the resolved object's `+0x40` kind is one of `{0, 1, 5}`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008FD20`.
/// - Address: `0x8008FD20`, extent `132` bytes, ending at the `bclr 20,0` at
///   `0x8008FDA4`.
/// - Table: slot 44 of the vtable at `0x80310EE0` (word at `0x80310F90`); the
///   run begins with the destructor `0x8008FDB0`, so the slot role is a
///   method, not a destructor.
/// - Observed: `lbz r0,0x11D(r3)` and `beq` the rest; else `li r3,1`;
///   `bl 0x802D8740(this)`; a null result returns `0`; `lbz r0,-0x5986(r13)`
///   (`0x80429CFA`) masked with `rlwinm ...,0,31,31` (bit 31); when clear,
///   return `0`; `lwz r5,0x40(r3)`; `cmpli r5,5` guards
///   `(1 << r5) & 0x23`; the boolean becomes `r4` and is moved into `r3`.
///
/// # Arguments
/// * `this` - object whose `+0x11D` byte gates the body (`r3`).
///
/// # Returns
/// `1` for a set flag or a matching kind, otherwise `0`.
///
/// # Confidence
/// medium - the two guards, the kind mask and the return are literal; the
/// meaning of `0x802D8740` and of `+0x40` is inferred.
pub unsafe fn check_effect_group_filter_8008fd20(this: u32) -> u32 {
    let egg_effect = Obj8008fd20Effect::at(this as usize);
    if egg_effect.unk_11d() != 0 {
        return 1;
    }
    let object = platform::call1(0x802D_8740, this);
    let object_view = Obj8008fd20Object::at(object as usize);
    if object == 0 {
        return 0;
    }
    if platform::read_u8(0x8042_9CFA) & 1 == 0 {
        return 0;
    }
    let kind = object_view.unk_40();
    u32::from(kind <= 5 && ((1u32 << kind) & 0x23) != 0)
}

// ---------------------------------------------------------------------------
// 0x80091790 - destructor: three 12-byte arrays, model, vtable, list node
// ---------------------------------------------------------------------------

/// Destroys the three 12-byte arrays at `+0xE0`/`+0xB0`/`+0x80`, tears down
/// the `+0x60` model, retags `+0` with the base vtable, unlinks the `+0x54`
/// node, and frees the object when the delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80091790`.
/// - Address: `0x80091790`, extent `196` bytes, ending at the `bclr 20,0` at
///   `0x80091854`.
/// - Table: slot 0 of the vtable at `0x803114B0` (word at `0x803114B0`); the
///   next four slots (`0x80091100`, `0x80091170`, `0x800911D0`, `0x80091230`)
///   are the sibling methods and the run ends at a zero word.
/// - Observed: outer null gate on `r3`; `addi r3,this,0xE0` with
///   `lis/addi r4 = 0x8000FBF0`, `li r5,12`, `li r6,4`, `bl 0x802DCA98`; the
///   same for `+0xB0`; `+0x80` with `0x8016A340` instead; `li r4,-1`,
///   `bl 0x80069060(this+0x60)`; `stw 0x8031133C,0(this)`; then
///   `mr r4,this+0x54`, `r3 = r13-0x5790` (`0x80429EF0`), `bl 0x80160F60`;
///   `deleting > 0` guards `bl 0x802B9280(this)`; epilogue returns `this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted (`r3`).
/// * `deleting` - positive releases the block (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - all three array bases, strides, destructors, the vtable word, the
/// list anchor and the delete guard are literal; the class identity is not.
pub unsafe fn destroy_model_with_three_arrays_80091790(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call4(0x802D_CA98, this.wrapping_add(0xE0), 0x8000_FBF0, 12, 4);
        platform::call4(0x802D_CA98, this.wrapping_add(0xB0), 0x8000_FBF0, 12, 4);
        platform::call4(0x802D_CA98, this.wrapping_add(0x80), 0x8016_A340, 12, 4);
        platform::call2(0x8006_9060, this.wrapping_add(0x60), 0xFFFF_FFFF);
        platform::write_u32(this as usize, 0x8031_133C);
        platform::call2(0x8016_0F60, 0x8042_9EF0, this.wrapping_add(0x54));
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80092EA0 - deleting destructor with a redundant triple null test
// ---------------------------------------------------------------------------

/// Destroys the embedded object through `0x8016A030` and then frees the block
/// when the delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80092EA0`.
/// - Address: `0x80092EA0`, extent `100` bytes, ending at the `bclr 20,0` at
///   `0x80092F00`.
/// - Table: slot 0 of the vtable at `0x80311634` (word at `0x80311634`).
/// - Observed: outer null gate on `r3`; three consecutive `beq` instructions
///   (`0x80092EC4`/`C8`/`CC`) re-test the same `r3 == 0` condition and jump
///   past the call, so they never fire; `li r4,0`, `bl 0x8016A030`; then
///   `cmpi r31,0` + `bc 4,1` (`deleting <= 0` skips) and `bl 0x802B9280`;
///   epilogue returns `r30 = this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted (`r3`).
/// * `deleting` - positive releases the block (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the null gate, the destructor call, the dead branches and the
/// `> 0` delete test are literal.
pub unsafe fn destroy_scn_leaf_and_free_80092ea0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80092F10 - course-file selector from the status word and the path id
// ---------------------------------------------------------------------------

/// Chooses the effect group of an emitter from its flag word and the player number
/// at `r13-0x83B8`; player effects get `player + 7` or `player + 11`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80092F10`.
/// - Address: `0x80092F10`, extent `188` bytes, ending at the `bclr 20,0` at
///   `0x80092FC8`.
/// - Table: slot 1 of the vtable at `0x80311B84` (word at `0x80311B88`).
/// - Observed: `mr r31,r4`; `bl 0x802D89E0`; `lwz r4,-0x5704(r13)`
///   (`0x80429F7C`) and `lbz 0xAFC(r4)`; when set, `lwz r4,-0x7C48(r13)`
///   (player number); `cmpi r4,-1` returns `7`; otherwise
///   `r3 == 1` selects `id+11`, else `id+7`. When clear, `r31` bit 17
///   (`0x4000`) returns `6`, bit 20 (`0x0800`) returns `5`, bit 19
///   (`0x1000`) returns `4`; then the player number is re-read: `-1` returns the
///   status unchanged, `status == 0` returns `id+7`, `status == 1` returns
///   `id+11`, anything else returns the status.
///
/// # Arguments
/// * `this` - first argument of `0x802D89E0` (`r3`).
/// * `flags` - bit mask tested for `0x4000`/`0x0800`/`0x1000` (`r4`).
///
/// # Returns
/// The selected small id, `path_id + 7`, `path_id + 11`, or the status word.
///
/// # Confidence
/// medium - every compare, mask, arithmetic step and the two SDA addresses are
/// literal; the meaning of `0x802D89E0` and of the player number is inferred.
pub unsafe fn map_effect_group_for_path_80092f10(this: u32, flags: u32) -> u32 {
    let status = platform::call2(0x802D_89E0, this, flags);
    let context = platform::read_u32(0x8042_9F7C);
    let context_view = Obj80092cb0::at(context as usize);
    if context_view.unk_afc() != 0 {
        let path_id = platform::read_i32(0x8042_7A38);
        if path_id == -1 {
            return 7;
        }
        return if status == 1 {
            (path_id + 11) as u32
        } else {
            (path_id + 7) as u32
        };
    }
    if flags & 0x4000 != 0 {
        return 6;
    }
    if flags & 0x0800 != 0 {
        return 5;
    }
    if flags & 0x1000 != 0 {
        return 4;
    }
    let path_id = platform::read_i32(0x8042_7A38);
    if path_id == -1 {
        return status;
    }
    if status == 0 {
        return (path_id + 7) as u32;
    }
    if status == 1 {
        return (path_id + 11) as u32;
    }
    status
}

// ---------------------------------------------------------------------------
// 0x800981C0 - probe vtable slot +0x0C and publish the object
// ---------------------------------------------------------------------------

/// Calls virtual slot `+0x0C` on `object`; when it returns zero, stores
/// `object` at `this + 0x0C` and returns `this + 4`, otherwise returns `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800981C0`.
/// - Address: `0x800981C0`, extent `96` bytes, ending at the `bclr 20,0` at
///   `0x8009821C`.
/// - Table: slot 1 of the vtable at `0x80311F60` (word at `0x80311F64`).
/// - Observed: save `r31 = r4`, `r30 = r3`; `r3 = r31`; `lwz r12,0(r31)`,
///   `lwz r12,0x0C(r12)`, `mtctr`, `bcctr`; `cmpi r3,0`; on zero `stw
///   r31,0x0C(r30)` and `r3 = r30+4`; on non-zero `li r3,0`; epilogue.
///
/// # Arguments
/// * `this` - object receiving the published pointer (`r3`).
/// * `object` - candidate whose vtable slot `+0x0C` is probed (`r4`).
///
/// # Returns
/// `this + 4` after a zero result, otherwise `0`.
///
/// # Confidence
/// high - the slot, the store and both returns are literal.
pub unsafe fn attach_child_800981c0(this: u32, object: u32) -> u32 {
    let obj800981c0 = Obj800981c0::at(this as usize);
    if vcall0(object, 0x0C) == 0 {
        obj800981c0.set_unk_c(object);
        this.wrapping_add(4)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80098530 - deleting destructor that clears the +0x74 array
// ---------------------------------------------------------------------------

/// Destroys the `8`-stride array at `+0x74` through `0x802DCA98`, runs
/// `0x80197380(this, 0)`, then frees the block when the delete flag is
/// positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80098530`.
/// - Address: `0x80098530`, extent `124` bytes, ending at the `bclr 20,0` at
///   `0x800985A8`.
/// - Table: slot 0 of the vtable at `0x80312320` (word at `0x80312320`).
/// - Observed: outer null gate on `r3`; two more `beq`s re-test the same null
///   condition and jump past the destructor call; `addi r3,this,0x74`,
///   `lis/addi r4 = 0x80046490`, `li r5,8`, `li r6,6`, `bl 0x802DCA98`;
///   `r3 = this`, `li r4,0`, `bl 0x80197380`; `deleting > 0` guards
///   `bl 0x802B9280(this)`; epilogue returns `this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted (`r3`).
/// * `deleting` - positive releases the block (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the array base, stride, count, destructor and both guards are
/// literal; only the array element type is inferred.
pub unsafe fn destroy_object_80098530(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call4(0x802D_CA98, this.wrapping_add(0x74), 0x8004_6490, 8, 6);
        platform::call2(0x8019_7380, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8009F310 - walk five +0x30 children, then release the leaf
// ---------------------------------------------------------------------------

/// Checks virtual slot `+0x0C` on the object reached through five successive
/// `+0x30` links, then releases the last node with `0x8009F3F0` and returns
/// the `0x8015F930` result.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8009F310`.
/// - Address: `0x8009F310`, extent `220` bytes, ending at the `bclr 20,0` at
///   `0x8009F3E8`.
/// - Table: slot 7 of the vtable at `0x80313424` (word at `0x80313440`).
/// - Observed: `r31 = r3`; five copies of `r3 = [r31+0x30]`,
///   `lwz r12,0(r3)`, `lwz r12,0x0C(r12)`, `bcctr`, `cmpi r3,0` with a
///   non-zero result skipping to the tail, and a successful check followed
///   by `r31 = [r31+0x30]`; after the fifth success
///   `r3 = [r31+0x30]`, `bl 0x8009F3F0`, `r31 = r3`; tail
///   `r3 = r31`, `bl 0x8015F930`.
///
/// # Arguments
/// * `this` - head of the five-link `+0x30` chain (`r3`).
///
/// # Returns
/// The value `0x8015F930` leaves in `r3`.
///
/// # Confidence
/// medium - every slot, link, guard and call target is literal; the role of
/// `+0x30`, `0x8009F3F0` and `0x8015F930` is inferred.
pub unsafe fn walk_child_chain_8009f310(this: u32) -> u32 {
    let mut node = this;
    let mut checks = 0u32;
    while checks < 5 {
        let child = Obj8009f310::at(node as usize).unk_30();
        if vcall0(child, 0x0C) != 0 {
            break;
        }
        checks += 1;
        if checks == 5 {
            break;
        }
        // observed: `lwz r31,0x30(r31)` after each of the first four probes.
        node = Obj8009f310::at(node as usize).unk_30();
    }
    if checks == 5 {
        // observed 0x8009F3D0: `node` is not advanced after the fifth probe,
        // so the helper gets the fifth probed child.
        let child = Obj8009f310::at(node as usize).unk_30();
        node = platform::call1(0x8009_F3F0, child);
    }
    platform::call1(0x8015_F930, node)
}

// ---------------------------------------------------------------------------
// 0x8009F560 - `0x802DCBFC` thunk, descriptor `+0x0C`
// ---------------------------------------------------------------------------

/// Dispatches the pointer-to-member at `object + 0x0C` with `receiver` as
/// `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8009F560`.
/// - Address: `0x8009F560`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x8009F58C`.
/// - Table: slot 8 of the vtable at `0x80313424` (word at `0x80313444`) and
///   slot 8 of the vtable at `0x80313458` (word at `0x80313478`).
/// - Observed: `r5 = r3`; `r3 = r4`; `addi r12,r5,0x0C`; `bl 0x802DCBFC`;
///   `ori r0,r0,0` (a `nop` encoding); epilogue returns `r3`.
///
/// # Arguments
/// * `object` - base of the member descriptor (`r3`).
/// * `receiver` - object the resolved method runs on (`r4`).
///
/// # Returns
/// The dispatched method's result.
///
/// # Confidence
/// high - the descriptor offset, argument shuffle and call target are literal.
pub unsafe fn call_ptmf_scall_8009f560(object: u32, receiver: u32) -> u32 {
    ptmf_scall(receiver as usize, Descriptor::new(object as usize + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x800A2590 - walk five +0x30 children, then release the leaf
// ---------------------------------------------------------------------------

/// Same five-link `+0x30` walk as [`walk_child_chain_8009f310`], with `0x800A2670` as the
/// leaf release and the same `0x8015F930` tail.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800A2590`.
/// - Address: `0x800A2590`, extent `220` bytes, ending at the `bclr 20,0` at
///   `0x800A2668`.
/// - Table: slot 7 of the vtable at `0x803136A0` (word at `0x803136BC`).
/// - Observed: the five `[+0x30]` links and `bcctr` slot `+0x0C` probes are
///   instruction for instruction those of [`walk_child_chain_8009f310`]; after the fifth
///   success `bl 0x800A2670`, then `r3 = r31`, `bl 0x8015F930`.
///
/// # Arguments
/// * `this` - head of the five-link `+0x30` chain (`r3`).
///
/// # Returns
/// The value `0x8015F930` leaves in `r3`.
///
/// # Confidence
/// medium - the sequence is the same as [`walk_child_chain_8009f310`] with two different
/// call targets, both read from the listing.
pub unsafe fn walk_child_chain_800a2590(this: u32) -> u32 {
    let mut node = this;
    let mut checks = 0u32;
    while checks < 5 {
        let child = Obj800a2590::at(node as usize).unk_30();
        if vcall0(child, 0x0C) != 0 {
            break;
        }
        checks += 1;
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if checks < 5 {
            node = Obj800a2590::at(node as usize).unk_30();
        }
    }
    if checks == 5 {
        let child = Obj800a2590::at(node as usize).unk_30();
        node = platform::call1(0x800A_2670, child);
    }
    platform::call1(0x8015_F930, node)
}

// ---------------------------------------------------------------------------
// 0x800A7170 - walk five +0x30 children, then release the leaf
// ---------------------------------------------------------------------------

/// Same five-link `+0x30` walk as [`walk_child_chain_8009f310`], with `0x800A7250` as the
/// leaf release and the same `0x8015F930` tail.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800A7170`.
/// - Address: `0x800A7170`, extent `220` bytes, ending at the `bclr 20,0` at
///   `0x800A7248`.
/// - Table: slot 7 of the vtable at `0x80313E70` (word at `0x80313E8C`).
/// - Observed: the five `[+0x30]` links and `bcctr` slot `+0x0C` probes match
///   [`walk_child_chain_8009f310`]; after the fifth success `bl 0x800A7250`, then
///   `r3 = r31`, `bl 0x8015F930`.
///
/// # Arguments
/// * `this` - head of the five-link `+0x30` chain (`r3`).
///
/// # Returns
/// The value `0x8015F930` leaves in `r3`.
///
/// # Confidence
/// medium - same shape as [`walk_child_chain_8009f310`] with two different call targets.
pub unsafe fn walk_child_chain_800a7170(this: u32) -> u32 {
    let mut node = this;
    let mut checks = 0u32;
    while checks < 5 {
        let child = Obj800a7170::at(node as usize).unk_30();
        if vcall0(child, 0x0C) != 0 {
            break;
        }
        checks += 1;
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if checks < 5 {
            node = Obj800a7170::at(node as usize).unk_30();
        }
    }
    if checks == 5 {
        let child = Obj800a7170::at(node as usize).unk_30();
        node = platform::call1(0x800A_7250, child);
    }
    platform::call1(0x8015_F930, node)
}

// ---------------------------------------------------------------------------
// 0x800A73C0 - `0x802DCBFC` thunk, descriptor `+0x0C`
// ---------------------------------------------------------------------------

/// Dispatches the pointer-to-member at `object + 0x0C` with `receiver` as
/// `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800A73C0`.
/// - Address: `0x800A73C0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x800A73EC`.
/// - Table: slot 8 of the vtable at `0x80313E70` (word at `0x80313E90`) and
///   slot 8 of the vtable at `0x80313EA4` (word at `0x80313EC4`).
/// - Observed: `r5 = r3`; `r3 = r4`; `addi r12,r5,0x0C`; `bl 0x802DCBFC`;
///   `ori r0,r0,0` (`nop`); epilogue returns `r3`.
///
/// # Arguments
/// * `object` - base of the member descriptor (`r3`).
/// * `receiver` - object the resolved method runs on (`r4`).
///
/// # Returns
/// The dispatched method's result.
///
/// # Confidence
/// high - the descriptor offset, argument shuffle and call target are literal.
pub unsafe fn call_ptmf_scall_800a73c0(object: u32, receiver: u32) -> u32 {
    ptmf_scall(receiver as usize, Descriptor::new(object as usize + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x800B04D0 - walk five +0x30 children, then release the leaf
// ---------------------------------------------------------------------------

/// Same five-link `+0x30` walk as [`walk_child_chain_8009f310`], with `0x800B05B0` as the
/// leaf release and the same `0x8015F930` tail.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B04D0`.
/// - Address: `0x800B04D0`, extent `220` bytes, ending at the `bclr 20,0` at
///   `0x800B05A8`.
/// - Table: slot 7 of the vtable at `0x80314F38` (word at `0x80314F54`).
/// - Observed: the five `[+0x30]` links and `bcctr` slot `+0x0C` probes match
///   [`walk_child_chain_8009f310`]; after the fifth success `bl 0x800B05B0`, then
///   `r3 = r31`, `bl 0x8015F930`.
///
/// # Arguments
/// * `this` - head of the five-link `+0x30` chain (`r3`).
///
/// # Returns
/// The value `0x8015F930` leaves in `r3`.
///
/// # Confidence
/// medium - same shape as [`walk_child_chain_8009f310`] with two different call targets.
pub unsafe fn walk_child_chain_800b04d0(this: u32) -> u32 {
    let mut node = this;
    let mut checks = 0u32;
    while checks < 5 {
        let child = Obj800b04d0::at(node as usize).unk_30();
        if vcall0(child, 0x0C) != 0 {
            break;
        }
        checks += 1;
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if checks < 5 {
            node = Obj800b04d0::at(node as usize).unk_30();
        }
    }
    if checks == 5 {
        let child = Obj800b04d0::at(node as usize).unk_30();
        node = platform::call1(0x800B_05B0, child);
    }
    platform::call1(0x8015_F930, node)
}

// ---------------------------------------------------------------------------
// 0x800B0720 - `0x802DCBFC` thunk, descriptor `+0x0C`
// ---------------------------------------------------------------------------

/// Dispatches the pointer-to-member at `object + 0x0C` with `receiver` as
/// `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B0720`.
/// - Address: `0x800B0720`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x800B074C`.
/// - Table: slot 8 of the vtable at `0x80314F38` (word at `0x80314F58`) and
///   slot 8 of the vtable at `0x80314F6C` (word at `0x80314F8C`).
/// - Observed: `r5 = r3`; `r3 = r4`; `addi r12,r5,0x0C`; `bl 0x802DCBFC`;
///   `ori r0,r0,0` (`nop`); epilogue returns `r3`.
///
/// # Arguments
/// * `object` - base of the member descriptor (`r3`).
/// * `receiver` - object the resolved method runs on (`r4`).
///
/// # Returns
/// The dispatched method's result.
///
/// # Confidence
/// high - the descriptor offset, argument shuffle and call target are literal.
pub unsafe fn call_ptmf_scall_800b0720(object: u32, receiver: u32) -> u32 {
    ptmf_scall(receiver as usize, Descriptor::new(object as usize + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x800B2030 - zero the +0x2C float of the +0x208 object
// ---------------------------------------------------------------------------

/// Stores `0.0f` into `[this + 0x208] + 0x2C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B2030`.
/// - Address: `0x800B2030`, extent `52` bytes, ending at the `bclr 20,0` at
///   `0x800B2060`.
/// - Table: slot 0 of the one-entry table at `0x80315480` (word at
///   `0x80315480`, followed by a zero word).
/// - Observed: `lfs f0,-0x6B3C(r2)` (`0x8042C544`, `0.0f`); `lwz r3,0x208(r3)`;
///   `stfs f0,0x2C(r3)`; the `+0x30`/`+0x34` loads and stores write the same
///   values back, and the three `stfs` to `r1+8/0xC/0x10` are dead.
///
/// # Arguments
/// * `this` - object whose `+0x208` pointer is dereferenced (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the SDA constant is the documented `0.0f`, and the only live store
/// is the `+0x2C` write.
pub unsafe fn dfukidashi_info_finalize_state_start_wait(this: u32) {
    let obj800b2030 = Obj800b2030::at(this as usize);
    let inner = obj800b2030.inner();
    let inner_view = Obj800b2030Inner::at(inner as usize);
    inner_view.set_unk_2c(0.0);
    inner_view.set_unk_30(inner_view.unk_30());
    inner_view.set_unk_34(inner_view.unk_34());
}

// ---------------------------------------------------------------------------
// 0x800B2860 - `0x802DCBFC` thunk, descriptor `+0x24`
// ---------------------------------------------------------------------------

/// Dispatches the pointer-to-member at `object + 0x24` with `receiver` as
/// `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B2860`.
/// - Address: `0x800B2860`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x800B288C`.
/// - Table: slot 10 of the vtable at `0x8031559C` (word at `0x803155C4`).
/// - Observed: `r5 = r3`; `r3 = r4`; `addi r12,r5,0x24`; `bl 0x802DCBFC`;
///   `ori r0,r0,0` (`nop`); epilogue returns `r3`.
///
/// # Arguments
/// * `object` - base of the member descriptor (`r3`).
/// * `receiver` - object the resolved method runs on (`r4`).
///
/// # Returns
/// The dispatched method's result.
///
/// # Confidence
/// high - the descriptor offset, argument shuffle and call target are literal.
pub unsafe fn call_ptmf_scall_800b2860(object: u32, receiver: u32) -> u32 {
    ptmf_scall(receiver as usize, Descriptor::new(object as usize + 0x24))
}

// ---------------------------------------------------------------------------
// Lane P61 (slice u02): the three untabled standard-prologue starts of this
// range that are referenced by data pointer tables (the other twelve of the
// slice are in `r80040_80080.rs`). Every entry was re-read from
// `work/dol/main.elf`: the first word is `stwu r1` and the preceding word is
// zero. Extents were measured by recursive descent to the function's own
// `bclr 20,0`. No ledger row, `generated.rs` adapter or `#[no_mangle]` name.
// ---------------------------------------------------------------------------

/// Installs its vtable, runs `+0x10`, tears down the `+0x38` and `+0x08`
/// children, and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80082370`.
/// - Address: `0x80082370`, extent `0x98` bytes (end `0x80082408`), ending at
///   the `bclr 20,0` at `0x80082404`.
/// - Table: slot `0` of `0x8030FE48` (word at `0x8030FE48`), role unknown.
/// - Observed: null gate on `r3`; stores `0x8030FE40` at `+0`; calls that
///   vtable's `+0x10` slot with `r3 = this`; `0x80014910(this+0x38, -1)`;
///   `0x8016A630(this+0x08, -1)`; two identical `this != 0` tests guard
///   `0x8016A030(this, 0)`; `free_it > 0` calls `0x802B9280(this)`; returns
///   `this`.
///
/// # Arguments
/// * `this` - object base, or zero to return immediately (`r3`).
/// * `free_it` - positive to release the object (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be a constructed object whose `+0x08`/`+0x38`
/// children are live.
///
/// # Confidence
/// high - the vtable word, slot, two child calls, duplicate guard and release
/// test are literal; the child roles come from their offsets only.
pub unsafe fn destroy_object_80082370(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let base = this as usize;
        platform::write_u32(base, 0x8030_FE40);
        crate::game::bases::vmethod0(base, 0x10);
        platform::call2(0x8001_4910, (base + 0x38) as u32, 0xFFFF_FFFF);
        platform::call2(0x8016_A630, (base + 8) as u32, 0xFFFF_FFFF);
        if this != 0 {
            platform::call2(0x8016_A030, this, 0);
        }
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Installs its vtable, releases the `+0xC24` child through its `+0x1C` slot,
/// and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800834D0`.
/// - Address: `0x800834D0`, extent `0x84` bytes (end `0x80083554`), ending at
///   the `bclr 20,0` at `0x80083550`.
/// - Table: slot `0` of `0x80310918` (word at `0x80310918`), role unknown.
/// - Observed: null gate on `r3`; stores `0x80310910` at `+0`; loads
///   `+0xC24`; when non-zero it becomes `r3` for vtable slot `+0x1C`, then
///   `0` is stored back to `+0xC24`; `free_it > 0` calls `0x802B9280(this)`;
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
/// A non-null `this` must be a constructed object; a non-zero `+0xC24` child
/// must expose a callable `+0x1C` slot.
///
/// # Confidence
/// high - the vtable word, offset, slot and release test are literal.
pub unsafe fn destroy_object_800834d0(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let base = this as usize;
        let base_view = Obj800834d0::at(base);
        base_view.set_unk_0(0x8031_0910);
        let child = base_view.unk_c24() as usize;
        if child != 0 {
            crate::game::bases::vmethod0(child, 0x1C);
            base_view.set_unk_c24(0);
        }
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Destroys the object's `0x8016A030` base and optionally frees it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80089B00`.
/// - Address: `0x80089B00`, extent `0x60` bytes (end `0x80089B60`), ending at
///   the `bclr 20,0` at `0x80089B5C`.
/// - Table: slot `0` of `0x80310D20` (word at `0x80310D20`), role unknown.
/// - Observed: three identical null tests on `r3` (the compiler repeats the
///   inline base's guard); `0x8016A030(this, 0)`; `free_it > 0` calls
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
/// A non-null `this` must be a constructed object accepted by `0x8016A030`.
///
/// # Confidence
/// high - the gate, base call and release test are literal; the repeated
/// guards are compiler-generated and written once. `0x8008C1A0` has the same
/// body for a different class and is left for the next lane.
pub unsafe fn destroy_object_80089b00(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P74: unreferenced `.text` starts (no data word names them).
//
// Source slice: `work/phase15/v2/v04.tsv`. Of its 28 prologue-shaped starts,
// seven are the trailing `bclr 20,0` of the function before them (the scan
// sees a `blr` after a loop branch or after the preceding `blr`); the ten
// bodies below are the starts that could be settled from the listing.
// Every body carries `# Original (untabled)`, is placed by address and never
// gets a ledger row. See `work/phase15/lane-P74.md` for the skip reasons.
// ---------------------------------------------------------------------------

/// Calls the game's 256-step sine table (`0x80237BD0`).
unsafe fn p74_sin(angle: f32) -> f32 {
    let f = crate::platform::guest_fn!(0x8023_7BD0usize, fn(f32) -> f32);
    f(angle)
}

/// Calls the game's 256-step cosine table (`0x80237C40`).
unsafe fn p74_cos(angle: f32) -> f32 {
    let f = crate::platform::guest_fn!(0x8023_7C40usize, fn(f32) -> f32);
    f(angle)
}

/// Follows the object in `this+0` towards a target, using a per-index step
/// table and then either a direct write or a position-and-matrix update.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B2D20`.
/// - Address: `0x800B2D20`, extent `0x14C` bytes (end `0x800B2E6C`), ending at
///   the `bclr 20,0` at `0x800B2E68`.
/// - Table: none - no data word points at `0x800B2D20` (unreferenced `.text`
///   start; the preceding word is a `blr` after an epilogue).
/// - Observed: `0x80162D00(*(this))` resolves the followed object; its state
///   byte `+0x38C` selects the direct path (`1`, `2`) or the matrix path
///   (`3`). Direct path: when `+0x18 > 0`, subtract one and add the float at
///   `0x8042C560 + (*+0x14)*4` to `+0x4`; otherwise copy the object's `+0xAC`.
///   Then add `+0x0C` to `+0x08` and call `0x8004A2C0(object, +0x4, +0x8)`.
///   Matrix path copies `+0x4`/`+0x8` into the object's `+0xAC`/`+0xB0`,
///   calls `0x8006CED0` twice into two stack vectors, forms
///   `(vec2.x, vec1.y, 5500.0)` and dispatches vtable slot `+0xA0` on
///   `this+0x1C` with `r4 = 0x803155C8`, `r5 = r7 = r8 = 0` and `f1 = vec2.x`.
///
/// # Arguments
/// * `this` - controller object; `+0` holds the followed object, `+0x18` a
///   countdown and `+0x1C` the virtual sub-object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `*(this)` must be a live object accepted by `0x80162D00`, and
/// `this+0x1C` must expose a callable vtable slot `+0xA0`.
///
/// # Confidence
/// medium - every load, store, branch and call target is literal; the meaning
/// of the step table and of the dispatched `0x803155C8` record is inferred
/// from their use.
pub unsafe fn update_follower_and_quicksand_effect_800b2d20(this: u32) {
    let obj800b2d20 = Obj800b2d20::at(this as usize);
    let follow = platform::call1(0x8016_2D00, obj800b2d20.unk_0());
    let follow_view = Obj800b2d20::at(follow as usize);
    if follow == 0 {
        return;
    }
    let state = follow_view.unk_38c();
    if state.wrapping_sub(1) <= 1 {
        let object = platform::call1(0x8016_2D00, obj800b2d20.unk_0());
        let object_view = DaPlBase::at(object as usize);
        let remaining = obj800b2d20.unk_18();
        if (remaining as i32) > 0 {
            let index = obj800b2d20.unk_14() as usize;
            let step = Dat8042c560::at(0x8042_C560).unk_0_by_4(index);
            let speed = obj800b2d20.unk_4();
            obj800b2d20.set_unk_18(remaining.wrapping_sub(1));
            obj800b2d20.set_unk_c(0.0);
            obj800b2d20.set_unk_4(platform::fadds(speed as f64, step as f64));
        } else {
            obj800b2d20.set_unk_4(object_view.as_d_actor().as_d_base_actor().pos().x());
        }
        let x = obj800b2d20.unk_4();
        let y = obj800b2d20.unk_8();
        let dy = obj800b2d20.unk_c();
        let new_y = platform::fadds(y as f64, dy as f64);
        obj800b2d20.set_unk_8(new_y);
        let call = crate::platform::guest_fn!(0x8004_A2C0usize, fn(u32, f32, f32));
        call(object, x, new_y);
    } else if state == 3 {
        let y = obj800b2d20.unk_8();
        let dy = obj800b2d20.unk_c();
        let object_x = follow_view.unk_ac();
        let new_y = platform::fadds(y as f64, dy as f64);
        obj800b2d20.set_unk_4(object_x);
        obj800b2d20.set_unk_8(new_y);
        follow_view.set_unk_ac(object_x);
        follow_view.set_unk_b0(new_y);

        let first = crate::platform::GuestLocal::at_frame(0x10, [0u32; 3]);
        let second = crate::platform::GuestLocal::at_frame(0x1C, [0u32; 3]);
        let out = crate::platform::GuestLocal::at_frame(0x28, [0u32; 3]);
        platform::call2(0x8006_CED0, second.as_ptr() as u32, follow);
        platform::call2(0x8006_CED0, first.as_ptr() as u32, follow);
        let f2 = platform::read_f32(first.as_ptr() as usize + 4);
        let f1 = platform::read_f32(second.as_ptr() as usize);
        let out_at = out.as_ptr() as usize;
        platform::write_f32(out_at, f1);
        platform::write_f32(out_at + 4, f2);
        platform::write_f32(out_at + 8, platform::read_f32(0x8042_C56C));

        let sub = this.wrapping_add(0x1C);
        let vtable = platform::read_u32(sub as usize);
        let function = platform::read_u32((vtable + 0xA0) as usize) as usize;
        let dispatch =
            crate::platform::guest_fn!(function, fn(u32, u32, u32, u32, u32, u32, f32));
        dispatch(sub, 0x8031_55C8, 0, out_at as u32, 0, 0, f1);
    }
}

/// Copies a position into `this+0x68`, rebuilds the object's matrix and
/// republishes it through the `+0x28` transform.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BBF70`.
/// - Address: `0x800BBF70`, extent `0x94` bytes (end `0x800BC004`), ending at
///   the `bclr 20,0` at `0x800BC000`.
/// - Table: none - no data word points at `0x800BBF70` (unreferenced `.text`
///   start; the preceding word is a `blr` after an epilogue).
/// - Observed: stores `r4[0..2]` at `this+0x68`/`+0x6C`/`+0x70`; builds a
///   matrix at `r1+0x40` with `0x801C0BD0`, a unit matrix at `r1+0x10` with
///   `0x801C0C60(1,1,1)`, concatenates them with `0x801C0540`, applies the
///   signed halfword at `this+0x11C` through `0x8016EDD0`, copies the result
///   into `this+0x28` with `0x8016A170`, then calls `0x800BBF00(this)`.
///
/// # Arguments
/// * `this` - object owning the transform and the angle at `+0x11C`.
/// * `position` - three `f32` at `r4`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `position` must point at three readable floats and `this` must own the
/// `+0x28` matrix and a constructed `+0x68` position.
///
/// # Confidence
/// medium - the offsets, calls and concatenation order are literal; the
/// matrix types are inferred from `0x801C0BD0`/`0x801C0540` usage.
pub unsafe fn update_pose_matrix_800bbf70(this: u32, position: u32) {
    let position_view = Obj800bbf70::at(position as usize);
    let dka_dr = DKADr::at(this as usize);
    let x = position_view.unk_0();
    let y = position_view.unk_4();
    let z = position_view.unk_8();
    dka_dr.set_unk_68(x);
    dka_dr.set_unk_6c(y);
    dka_dr.set_unk_70(z);

    let matrix = crate::platform::GuestLocal::at_frame(0x40, [0u32; 12]);
    let unit = crate::platform::GuestLocal::at_frame(0x10, [0u32; 12]);
    let angle = crate::platform::GuestLocal::at_frame(0x08, [0u32; 1]);

    let build = crate::platform::guest_fn!(0x801C_0BD0usize, fn(u32, f32, f32, f32));
    build(matrix.as_ptr() as u32, x, y, z);
    let identity = crate::platform::guest_fn!(0x801C_0C60usize, fn(u32, f32, f32, f32));
    identity(unit.as_ptr() as u32, 1.0, 1.0, 1.0);
    platform::call3(
        0x801C_0540,
        matrix.as_ptr() as u32,
        unit.as_ptr() as u32,
        matrix.as_ptr() as u32,
    );
    platform::write_u16(
        angle.as_ptr() as usize,
        dka_dr.unk_11c(),
    );
    platform::call2(
        0x8016_EDD0,
        matrix.as_ptr() as u32,
        angle.as_ptr() as u32,
    );
    platform::call2(0x8016_A170, this + 0x28, matrix.as_ptr() as u32);
    platform::call1(0x800B_BF00, this);
}

/// Rotates a 3-float position around `this+0x11C` and writes the normalised
/// result.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BC070`.
/// - Address: `0x800BC070`, extent `0xD0` bytes (end `0x800BC140`), ending at
///   the `bclr 20,0` at `0x800BC13C`.
/// - Table: none - no data word points at `0x800BC070` (unreferenced `.text`
///   start; the preceding word is a `blr` after an epilogue).
/// - Observed: loads the unsigned halfword at `+0x11C`, scales it by
///   `0.00390625` (`0x8042C718`) and calls `0x80237C40` then `0x80237BD0`;
///   then `a = x*cos + z*sin`, `b = x*sin - z*cos`; writes
///   `[dst+8] = -b`, `[dst+0] = (256*a)/(256+b)` and
///   `[dst+4] = (256*y)/(256+b)` (the `256.0` is `0x8042C710`).
///
/// # Arguments
/// * `this` - object whose `+0x11C` halfword is the angle.
/// * `src` - input three `f32` at `r4`.
/// * `dst` - output three `f32` at `r5`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `src` and `dst` must each point at three writable/readable floats.
///
/// # Confidence
/// medium - the trig calls, arithmetic order and stores are literal; that the
/// halfword is a 256-units-per-turn angle is inferred from the `1/256` scale.
pub unsafe fn project_rotated_point_800bc070(this: u32, src: u32, dst: u32) {
    let obj800bc070 = Obj800bc070::at(this as usize);
    let angle = platform::fmuls(
        obj800bc070.angle() as f64,
        1.0 / 256.0,
    );
    let sin = p74_sin(angle);
    let cos = p74_cos(angle);
    let x = platform::read_f32(src as usize);
    let y = platform::read_f32(src as usize + 4);
    let z = platform::read_f32(src as usize + 8);
    let a = platform::fadds(
        platform::fmuls(x as f64, cos as f64) as f64,
        platform::fmuls(z as f64, sin as f64) as f64,
    );
    let b = platform::fsubs(
        platform::fmuls(x as f64, sin as f64) as f64,
        platform::fmuls(z as f64, cos as f64) as f64,
    );
    let den = platform::fadds(256.0f32 as f64, b as f64);
    platform::write_f32(dst as usize, platform::fmuls(256.0f32 as f64, a as f64) / den);
    platform::write_f32(
        dst as usize + 4,
        platform::fmuls(256.0f32 as f64, y as f64) / den,
    );
    platform::write_f32(dst as usize + 8, -b);
}

/// Sets up a `0x800DF180` resource, publishes a transform and applies two
/// scale/angle arguments.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BC950`.
/// - Address: `0x800BC950`, extent `0xE8` bytes (end `0x800BCA38`), ending at
///   the `bclr 20,0` at `0x800BCA34`.
/// - Table: none - no data word points at `0x800BC950` (unreferenced `.text`
///   start; the preceding word is a `blr` after an epilogue).
/// - Observed: `0x800DF180(*(0x8042A038)+4, 0x80315C74, 0x80315C58)` stores
///   its result at `this+0`; `0x80239F20(this, 0x80315C88)` fills one stack
///   word; `0x8000D7E0(this+4, &word, 0x80, -1, r4)`; then
///   `0x800BC5D0(this+0xD30, r4, this, 0x802F0D70, f1, 1.0)` and
///   `0x800BCA40(this, r5, f2)`.
///
/// # Arguments
/// * `this` - owning object.
/// * `arg4` - forwarded to `0x8000D7E0` and `0x800BC5D0` (`r4`).
/// * `arg5` - forwarded to `0x800BCA40` (`r4`).
/// * `f1` - first float argument.
/// * `f2` - second float argument.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a constructed object and `*(0x8042A038)` a live manager.
///
/// # Confidence
/// medium - every call, register and stack slot is literal; the roles of the
/// two floats and of `0x802F0D70` are inferred from their callees.
pub unsafe fn create_lava_mushroom_lift_model_800bc950(this: u32, arg4: u32, arg5: u32, f1: f32, f2: f32) {
    let manager = platform::read_u32(0x8042_A038);
    let created = platform::call3(
        0x800D_F180,
        manager.wrapping_add(4),
        0x8031_5C74,
        0x8031_5C58,
    );
    platform::write_u32(this as usize, created);
    let word = platform::call2(0x8023_9F20, this, 0x8031_5C88);
    let scratch = crate::platform::GuestLocal::at_frame(0x08, [0u32; 1]);
    platform::write_u32(scratch.as_ptr() as usize, word);
    platform::call5(
        0x8000_D7E0,
        this.wrapping_add(4),
        scratch.as_ptr() as u32,
        0x80,
        0xFFFF_FFFF,
        arg4,
    );
    let build = crate::platform::guest_fn!(0x800B_C5D0usize, fn(u32, u32, u32, u32, f32, f32));
    build(this.wrapping_add(0xD30), arg4, this, 0x802F_0D70, f1, 1.0);
    let apply = crate::platform::guest_fn!(0x800B_CA40usize, fn(u32, u32, f32));
    apply(this, arg5, f2);
}

/// Rebuilds an object's transform from a position, its `+0xE00` angle and its
/// `+0xDFC` value, then updates the `+0xD30` sub-object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BCA60`.
/// - Address: `0x800BCA60`, extent `0x110` bytes (end `0x800BCB70`), ending at
///   the `bclr 20,0` at `0x800BCB6C`.
/// - Table: none - no data word points at `0x800BCA60` (unreferenced `.text`
///   start; the preceding word is a `blr` after a tail branch).
/// - Observed: builds `r5` from `r4[0..2]` with `0x801C0BD0`, a unit matrix
///   at `r1+0x10` with `0x801C0C60(1,1,1)`, concatenates with
///   `0x801C0540(r5, r1+0x10, r5)`, copies into `this+4` and dispatches
///   vtable slot `+0x14` on `this+4`; rebuilds `r5`, applies the halfword at
///   `this+0xE00` with `0x8016EEF0`, builds a second matrix at `r1+0x10` from
///   `(0, this+0xDFC, 0)`, concatenates it into `r5`, applies the signed
///   halfword `r6` with `0x8016ECB0`, and calls
///   `0x800BC6B0(this+0xD30, r5, 0.0)`.
///
/// # Arguments
/// * `this` - object owning `+0xE00`, `+0xDFC` and `+0xD30`.
/// * `position` - three `f32` at `r4`.
/// * `transform` - matrix object (`r5`).
/// * `angle` - signed halfword applied at the end (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `position` must point at three floats, `transform` must be a writable
/// matrix object and `this+0xD30` a constructed sub-object.
///
/// # Confidence
/// medium - every offset, call and store is literal; the matrix shapes follow
/// from the paired `0x801C0BD0`/`0x801C0540` calls.
pub unsafe fn build_pose_transform_800bca60(this: u32, position: u32, transform: u32, angle: u32) {
    let position_view = Obj800bca60Position::at(position as usize);
    let obj800bca60 = Obj800bca60::at(this as usize);
    let x = position_view.unk_0();
    let y = position_view.unk_4();
    let z = position_view.unk_8();
    let matrix = crate::platform::GuestLocal::at_frame(0x40, [0u32; 12]);
    let second = crate::platform::GuestLocal::at_frame(0x10, [0u32; 12]);
    // `+0xE00` goes through `r1+0xC`, the `angle` argument through `r1+8`.
    let angle_slot = crate::platform::GuestLocal::at_frame(0x08, [0u32; 1]);
    let pose_slot = crate::platform::GuestLocal::at_frame(0x0C, [0u32; 1]);

    let build = crate::platform::guest_fn!(0x801C_0BD0usize, fn(u32, f32, f32, f32));
    let identity = crate::platform::guest_fn!(0x801C_0C60usize, fn(u32, f32, f32, f32));

    build(transform, x, y, z);
    identity(matrix.as_ptr() as u32, 1.0, 1.0, 1.0);
    platform::call3(
        0x801C_0540,
        transform,
        matrix.as_ptr() as u32,
        transform,
    );
    platform::call2(0x8016_A170, this.wrapping_add(4), transform);
    crate::game::bases::vmethod0(this.wrapping_add(4) as usize, 0x14);

    // The position is reloaded (`lfs f1,0(r29)`) after the calls above.
    build(
        transform,
        position_view.unk_0(),
        position_view.unk_4(),
        position_view.unk_8(),
    );
    platform::write_u16(
        pose_slot.as_ptr() as usize,
        obj800bca60.angle(),
    );
    platform::call2(0x8016_EEF0, transform, pose_slot.as_ptr() as u32);
    build(
        second.as_ptr() as u32,
        0.0,
        obj800bca60.unk_dfc(),
        0.0,
    );
    platform::call3(
        0x801C_0540,
        transform,
        second.as_ptr() as u32,
        transform,
    );
    platform::write_u16(angle_slot.as_ptr() as usize, angle as u16);
    platform::call2(0x8016_ECB0, transform, angle_slot.as_ptr() as u32);
    let finish = crate::platform::guest_fn!(0x800B_C6B0usize, fn(u32, u32, f32));
    finish(this.wrapping_add(0xD30), transform, 0.0);
}

/// Dispatches virtual slot `+0x14` over the 16x16 grid at `this+0x9228` /
/// `this+0x1C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BE550`.
/// - Address: `0x800BE550`, extent `0x94` bytes (end `0x800BE5E4`), ending at
///   the `bclr 20,0` at `0x800BE5E0`.
/// - Table: none - no data word points at `0x800BE550` (unreferenced `.text`
///   start; the preceding word is a `blr` after an epilogue).
/// - Observed: two nested 16-iteration loops; outer index `i` reads the flag
///   word at `this + i*4 + 0x9228`, inner index `j` takes the element at
///   `this + 0x1C + j*0x60` and, when the flag is non-zero, loads its vtable
///   word and calls slot `+0x14` with that element in `r3`.
///
/// # Arguments
/// * `this` - grid owner.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Every non-zero flag must guard a constructed element and a callable
/// `+0x14` vtable slot.
///
/// # Confidence
/// medium - the strides, bounds and virtual slot are literal; the meaning of
/// the flag word is inferred from the guard.
pub unsafe fn update_flagged_cells_800be550(this: u32) {
    let mut row = 0u32;
    while row < 16 {
        let mut column = 0u32;
        while column < 16 {
            let element = this
                .wrapping_add(0x1C)
                .wrapping_add(row.wrapping_mul(0x60))
                .wrapping_add(column.wrapping_mul(0x600));
            let flag = platform::read_u32(
                this.wrapping_add(row.wrapping_mul(4))
                    .wrapping_add(column.wrapping_mul(0x40))
                    .wrapping_add(0x9228) as usize,
            );
            if flag != 0 {
                crate::game::bases::vmethod0(element as usize, 0x14);
            }
            column += 1;
        }
        row += 1;
    }
}

/// Dispatches virtual slot `+0x10` over the same 16x16 grid as
/// [`update_flagged_cells_800be550`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BE5F0`.
/// - Address: `0x800BE5F0`, extent `0x94` bytes (end `0x800BE684`), ending at
///   the `bclr 20,0` at `0x800BE680`.
/// - Table: none - no data word points at `0x800BE5F0` (unreferenced `.text`
///   start; the preceding word is a `blr` after an epilogue).
/// - Observed: the same two 16-iteration loops and flag word
///   `this + i*4 + 0x9228`, but the element's vtable slot is `+0x10`.
///
/// # Arguments
/// * `this` - grid owner.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same as [`update_flagged_cells_800be550`], with a callable `+0x10` slot.
///
/// # Confidence
/// medium - identical to [`update_flagged_cells_800be550`] except the observed slot.
pub unsafe fn call_vslot10_on_flagged_grid_cells_800be5f0(this: u32) {
    let mut row = 0u32;
    while row < 16 {
        let mut column = 0u32;
        while column < 16 {
            let element = this
                .wrapping_add(0x1C)
                .wrapping_add(row.wrapping_mul(0x60))
                .wrapping_add(column.wrapping_mul(0x600));
            let flag = platform::read_u32(
                this.wrapping_add(row.wrapping_mul(4))
                    .wrapping_add(column.wrapping_mul(0x40))
                    .wrapping_add(0x9228) as usize,
            );
            if flag != 0 {
                crate::game::bases::vmethod0(element as usize, 0x10);
            }
            column += 1;
        }
        row += 1;
    }
}

/// Initialises a `0x800690C0` allocation and two `0x800BFA40` update blocks,
/// optionally doubling them at `+0x22AC`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BFC60`.
/// - Address: `0x800BFC60`, extent `0x120` bytes (end `0x800BFD80`), ending at
///   the `bclr 20,0` at `0x800BFD7C`.
/// - Table: none - no data word points at `0x800BFC60` (unreferenced `.text`
///   start; the preceding word is a `blr` after an epilogue).
/// - Observed: stores `r4`/`r5`/`r6` bytes at `+0x454A`/`+0x454B`/`+0x454C`,
///   zeroes the three floats `+0x453C..+0x4544` and the halfword `+0x4548`;
///   `0x800690C0(this, -1, *(0x80377C48), 0, 0x20)`; then
///   `0x800BFA40(this+0x1C, this, r4, r5, r6, r7, f1)` and, when the global
///   `0x8042A208` is `1`, the same with `this+0x22AC`;
///   `0x800690E0(this)`; finally `0x800BFAA0` over the same two sub-objects.
///
/// # Arguments
/// * `this` - owning object.
/// * `arg4` - byte stored at `+0x454A`.
/// * `arg5` - byte stored at `+0x454B`.
/// * `arg6` - byte stored at `+0x454C`.
/// * `arg7` - fourth update word (`r7`).
/// * `f1` - float passed to both `0x800BFA40` calls.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must own live `+0x1C` and (when the global is set) `+0x22AC`
/// sub-objects; `*(0x80377C48)` must be the live heap handle.
///
/// # Confidence
/// medium - every store, call and register is literal; the byte fields and the
/// `0x22AC` second block are named only by their offsets.
pub unsafe fn build_lift_draw_heap_800bfc60(
    this: u32,
    arg4: u8,
    arg5: u8,
    arg6: u8,
    arg7: u32,
    f1: f32,
) {
    let heap_allocator_rec = HeapAllocatorRec::at(this as usize);
    heap_allocator_rec.set_unk_454a(arg4);
    heap_allocator_rec.set_unk_454b(arg5);
    heap_allocator_rec.set_unk_454c(arg6);
    heap_allocator_rec.set_unk_453c(0.0);
    heap_allocator_rec.set_unk_4540(0.0);
    heap_allocator_rec.set_unk_4544(0.0);
    heap_allocator_rec.set_unk_4548(0);
    platform::call5(
        0x8006_90C0,
        this,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );
    let update = crate::platform::guest_fn!(
        0x800B_FA40usize,
        fn(u32, u32, u32, u32, u32, u32, f32)
    );
    update(
        this.wrapping_add(0x1C),
        this,
        arg4 as u32,
        arg5 as u32,
        arg6 as u32,
        arg7,
        f1,
    );
    if platform::read_u32(0x8042_A208) == 1 {
        update(
            this.wrapping_add(0x22AC),
            this,
            arg4 as u32,
            arg5 as u32,
            arg6 as u32,
            arg7,
            f1,
        );
    }
    platform::call1(0x8006_90E0, this);
    platform::call5(
        0x800B_FAA0,
        this.wrapping_add(0x1C),
        arg4 as u32,
        arg5 as u32,
        arg6 as u32,
        arg7,
    );
    if platform::read_u32(0x8042_A208) == 1 {
        platform::call5(
            0x800B_FAA0,
            this.wrapping_add(0x22AC),
            arg4 as u32,
            arg5 as u32,
            arg6 as u32,
            arg7,
        );
    }
}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P73 - slice v03 (0x80085E60..0x800A0B30, unreferenced starts)
//
// These starts are in executable `.text` but no data word points at them, so
// they are not in `functions.tsv` and get no ledger row. Each extent was walked
// from its first word to its own `bclr 20,0`; the listing for every entry is in
// `work/phase15/laneP73-disasm/<address>.txt`. Skips are in
// `work/phase15/lane-P73.md`.
// ---------------------------------------------------------------------------

/// Builds an actor/spawn record from `source` and dispatches it through the
/// `0x80064610` record constructor.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800882E0`; unreferenced
///   `.text` start (no data word names it).
/// - Address: `0x800882E0`, extent `244` bytes, ending at the `bclr 20,0` at
///   `0x800883D4`.
/// - Table: none - unreferenced start in `work/phase15/v2/v03.tsv`.
/// - Observed: `stwu r1,-0x30`; save `r28`-`r31`; `r28 = r4`; a 3-float
///   vector `(f32[r4], f32[r4+4], 0.0)` at `r1+8`; `r31 = u32[r4+8] & 0x1F`;
///   `r30 = u8[r4+0x11]`; `0x8005F900(extsb(r30))`; when non-null call its
///   `+0x60` vtable slot `+0xE0`, then `0x8013AAA0(player)` and the returned
///   object's slot `+0x6C`, taking `u8[result]` back into `r30`; OR together
///   `r31`, `u32[r4+0xC] << 5`, `(extsb(r30) & 0xFFFF) << 16`,
///   `(u8[r4+0x12] & 3) << 24` and `u8[r4+0x10] << 18`;
///   `0x80064610(59, flags, &vector, 0, 0)`.
///
/// # Arguments
/// * `this` - actor whose vtable slots are probed (`r3`).
/// * `source` - spawn-record candidate (`r4`): position at `+0`, flags at
///   `+0x10..+0x12`, a word at `+8`, and a slot byte at `+0x11`.
///
/// # Returns
/// `0` when the slot player or the first virtual probe is null, otherwise the
/// `0x80064610` result.
///
/// # Confidence
/// medium - every branch, mask and call is literal; the meanings of the
/// `+0xE0`/`+0x6C` slots and the packed flags are inferred from their roles.
pub unsafe fn spawn_actor_at_source_800882e0(this: u32, source: u32) -> u32 {
    let source_view = Obj800882e0::at(source as usize);
    let mut point = platform::GuestLocal::at_frame(8, [0f32; 3]);
    point[0] = source_view.unk_0();
    point[1] = source_view.unk_4();
    point[2] = 0.0;

    let mut flags = source_view.unk_8() & 0x1F;
    let mut slot = source_view.unk_11();

    let player = platform::call1(0x8005_F900, (slot as i8 as i32) as u32);
    let player_view = DAcPy::at(player as usize);
    if player == 0 {
        return 0;
    }
    let vtable = player_view.as_da_pl_base().unk_60() as usize;
    let probe = platform::call1(platform::read_u32(vtable + crate::game::vslot::DA_PL_BASE_IS_ITEM_KINOPIO) as usize, player);
    // A zero probe skips only the carried-object lookup (`beq 0x80088374`).
    if probe != 0 {
        let object = platform::call1(0x8013_AAA0, player);
        let object_view = Obj800882e0Object::at(object as usize);
        if object != 0 {
            let vtable = object_view.unk_60() as usize;
            let actor = platform::call1(platform::read_u32(vtable + 0x6C) as usize, object);
            let actor_view = Obj800882e0Actor::at(actor as usize);
            slot = actor_view.unk_0();
        }
    }

    flags |= source_view.unk_c() << 5;
    flags |= (((slot as i8 as i32) as u32) & 0xFFFF) << 16;
    flags |= (source_view.unk_12() as u32 & 0x03) << 24;
    flags |= (source_view.unk_10() as u32) << 18;

    platform::call5(
        0x8006_4610,
        59,
        flags,
        point.as_mut_ptr() as usize as u32,
        0,
        0,
    )
}

/// Compares two objects' planar position pairs, with a fast early-out path for
/// objects whose flag byte `+0x9E` is `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008C590`; unreferenced
///   `.text` start.
/// - Address: `0x8008C590`, extent `324` bytes, ending at the `bclr 20,0` at
///   `0x8008C6D4`.
/// - Table: none - unreferenced start in `work/phase15/v2/v03.tsv`.
/// - Observed: `stwu r1,-0x40`; save `r30`/`r31`; `r30 = r3`, `r31 = r4`.
///   When `u8[this+0x9E] == 1`: `f31 = 0x8008C510(other)`, `r1+0x18 =
///   0x8008C570(other)`, store `0x8008C510(this)` and `r1+0x1C`; take
///   `f31 = 0x8008C510(this)`-side pair and `f1 = 0x8008C570(this)`-side pair,
///   subtract, square, add, `0x802BE470(sqrt)`, return `1`. Otherwise compare
///   `|0x8008C570 delta|` with `this+0x24` minus `other+0x24` and return `0`
///   when the former is larger; then compare `|0x8008C510 delta|` with
///   `this+0x28` minus `other+0x28` and return `1` when it is not larger.
///
/// # Arguments
/// * `this` - left operand with `+0x1C`/`+0x20` and `+0x24`/`+0x28` pairs.
/// * `other` - right operand of the same shape.
///
/// # Returns
/// `1` for the squared-distance path or when the second coordinate test
/// succeeds, `0` otherwise.
///
/// # Confidence
/// medium - both callees are leaf adders read from their own listings, and all
/// branch conditions are literal; the flag byte's meaning is inferred.
pub unsafe fn test_cc_overlap_8008c590(this: u32, other: u32) -> u32 {
    let d_cc = DCc::at(this as usize);
    let other_view = DCc::at(other as usize);
    let f510 = crate::platform::guest_fn!(0x8008_C510, fn(u32) -> f32);
    let f570 = crate::platform::guest_fn!(0x8008_C570, fn(u32) -> f32);

    if d_cc.unk_9e() == 1 {
        let a1 = f510(this);
        let a2 = f570(this);
        let b1 = f510(other);
        let b2 = f570(other);
        let dx = a1 - b1;
        let dy = a2 - b2;
        let sqrt = crate::platform::guest_fn!(0x802B_E470, fn(f32) -> f32);
        sqrt(dy * dy + dx * dx);
        return 1;
    }

    let a2 = f570(other);
    let b2 = f570(this);
    let dy = b2 - a2;
    let d24 = d_cc.unk_24()
        - other_view.unk_24();
    if dy.abs() > d24.abs() {
        return 0;
    }

    let a1 = f510(other);
    let b1 = f510(this);
    let dx = b1 - a1;
    let d28 = d_cc.unk_28()
        - other_view.unk_28();
    (dx.abs() <= d28.abs()) as u32
}

/// Scans `count` 0x0C-byte records from `base` for `kind`, optionally writing
/// the four converted halfwords to `out`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008E890`; unreferenced
///   `.text` start.
/// - Address: `0x8008E890`, extent `176` bytes, ending at the `bclr 20,0` at
///   `0x8008E940`.
/// - Table: none - unreferenced start in `work/phase15/v2/v03.tsv`.
/// - Observed: `stwu r1,-0x20`; `count = u32[this+0xA0]`, `base =
///   u32[this+0x30]`; return `0` when `count == 0`; per record, `u8[+8]` must
///   equal `kind`; when `out == 0` return the record, otherwise convert
///   `u16[+0]`, `-u16[+2]`, `u16[+4]`, `u16[+6]` to singles with the
///   `0x43300000` bias halves at `r2-0x7058`/`r2-0x7050` and store them at
///   `out+0..+0xC`; advance by `0x0C`, `bdnz`; return `0` when exhausted.
///
/// # Arguments
/// * `this` - object whose `+0x30` is the record array and `+0xA0` its count.
/// * `kind` - value matched against each record's byte `+8`.
/// * `out` - optional 16-byte destination for the four singles.
///
/// # Returns
/// The matching record address, or `0`.
///
/// # Confidence
/// medium - the record stride, count and all four conversions are literal; the
/// halfwords look like coordinates/tile extents, not proven.
pub unsafe fn find_record_by_kind_8008e890(this: u32, kind: u32, out: u32) -> u32 {
    let obj8008e890 = Obj8008e890::at(this as usize);
    let count = obj8008e890.count();
    let mut record = obj8008e890.entries();
    if count == 0 {
        return 0;
    }

    let mut remaining = count;
    loop {
        if Obj8008e890Record::at(record as usize).kind() as u32 == kind {
            if out == 0 {
                return record;
            }
            platform::write_f32(out as usize, Obj8008e890Record::at(record as usize).unk_0() as f32);
            platform::write_f32(
                out as usize + 4,
                // `neg` then the signed `xoris` conversion: zero stays `+0.0`.
                (-(Obj8008e890Record::at(record as usize).unk_2() as i32)) as f32,
            );
            platform::write_f32(
                out as usize + 8,
                Obj8008e890Record::at(record as usize).unk_4() as f32,
            );
            platform::write_f32(
                out as usize + 0x0C,
                Obj8008e890Record::at(record as usize).unk_6() as f32,
            );
            return record;
        }
        record = record.wrapping_add(0x0C);
        remaining -= 1;
        if remaining == 0 {
            return 0;
        }
    }
}

/// Initialises one slot record: context bytes, a per-slot table word, a
/// three-float vector from `0x8005ED90`, and a three-word template.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008EF30`; unreferenced
///   `.text` start.
/// - Address: `0x8008EF30`, extent `200` bytes, ending at the `bclr 20,0` at
///   `0x8008EFF8`.
/// - Table: none - unreferenced start in `work/phase15/v2/v03.tsv`; the body
///   itself reads the word table at `0x80357E60` and the template at
///   `0x803741B0`.
/// - Observed: `stwu r1,-0x30`; context pointer `r13-0x54B8` (`0x8042A1C8`);
///   copy its bytes `+0x120C..+0x120E` to `this+0x18..+0x1A`; `this+0x1B =
///   u8[r5]`; `this+0x14 = r7 & 0xFF`; `this+4 = r4`; store
///   `u32[0x80357E60 + (extsb(r6) << 2)]` at `this + (r4 << 2) + 0x2C`;
///   `0x8005ED90(r1+8, u8[context+0x120E])` then copy the three words as
///   singles to `this+8/+0xC/+0x10`; copy `0x803741B0..+8` to
///   `this+0x20/+0x24/+0x28`.
///
/// # Arguments
/// * `this` - record being initialised (`r3`).
/// * `index` - slot index at `+4`, also the `+0x2C` word-array index (`r4`).
/// * `arg5` - byte stored at `+0x1B` (`r5`).
/// * `selector` - sign-extended index into `0x80357E60` (`r6`).
/// * `flags` - low byte stored at `+0x14` (`r7`).
///
/// # Returns
/// The `0x8005ED90` result word, as the original leaves it in `r3`.
///
/// # Confidence
/// medium - every store, index and call is literal; the record's purpose and
/// the template at `0x803741B0` are inferred from the layout.
pub unsafe fn init_slot_record_8008ef30(
    this: u32,
    index: u32,
    arg5: u32,
    selector: u32,
    flags: u32,
) -> u32 {
    let base = this as usize;
    let base_view = Obj8008ef30::at(base);
    let context = platform::read_u32(0x8042_A1C8) as usize;
    let context_view = Obj800b4ca0Context::at(context);

    base_view.set_unk_18(context_view.unk_120c());
    base_view.set_unk_19(context_view.unk_120d());
    base_view.set_unk_1a(context_view.unk_120e());
    base_view.set_unk_1b(arg5 as u8);

    let table_offset = ((selector as i8 as i32 as u32) << 2) & 0xFFFF_FFFC;
    let entry = platform::read_u32(0x8035_4E60usize.wrapping_add(table_offset as usize));
    platform::write_u32(
        base + ((index << 2) & 0xFFFF_FFFC) as usize + 0x2C,
        entry,
    );
    base_view.set_unk_14(flags & 0xFF);
    base_view.set_unk_4(index);

    let mut vector = platform::GuestLocal::at_frame(8, [0f32; 3]);
    platform::call3(
        0x8005_ED90,
        vector.as_mut_ptr() as usize as u32,
        context_view.unk_120e() as u32,
        arg5,
    );
    base_view.set_unk_8(vector[0]);
    base_view.set_unk_c(vector[1]);
    base_view.set_unk_10(vector[2]);

    base_view.set_unk_20(platform::read_u32(0x8037_41B0));
    base_view.set_unk_24(platform::read_u32(0x8037_41B4));
    base_view.set_unk_28(platform::read_u32(0x8037_41B8));
    // r3 is left holding the second vector word (0x8008EFA4).
    vector[1].to_bits()
}

/// Dispatches one `0x14`-byte table entry plus a 14-word behaviour record to
/// `0x8008F1B0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80092FD0`; unreferenced
///   `.text` start.
/// - Address: `0x80092FD0`, extent `196` bytes, ending at the `bclr 20,0` at
///   `0x80093094`.
/// - Table: none - unreferenced start; the body reads the 14-word block at
///   `0x802F0420` and the 0x14-stride entries at `0x803573B0`.
/// - Observed: `stwu r1,-0x70`; save `r23`-`r31` through `0x802DCD64`; copy
///   `0x802F0420..0x802F0454` (14 words) to `r1+8`; `r4 =
///   u32[r1+8+(index<<2)]`; `r3 = 0x803573B0 + index*0x14`; `r5 = arg4`,
///   `r6 = arg5`; `bl 0x8008F1B0`; restore and return its `r3`.
///
/// # Arguments
/// * `index` - entry index into the `0x14`-stride table (`r3`).
/// * `arg4` - forwarded as `r5`.
/// * `arg5` - forwarded as `r6`.
///
/// # Returns
/// The `0x8008F1B0` result.
///
/// # Confidence
/// medium - the copy, stride and call registers are literal; the handler
/// semantics are not recovered.
pub unsafe fn request_dvd_load_from_table_a_80092fd0(index: u32, arg4: u32, arg5: u32) -> u32 {
    let mut record = platform::GuestLocal::at_frame(8, [0u32; 14]);
    for (word, item) in record.iter_mut().enumerate() {
        *item = Dat802f0420::at(0x802F_0420).unk_0_by_4(word);
    }
    let dispatch = platform::read_u32(
        record.as_ptr() as usize + ((index << 2) & 0xFFFF_FFFC) as usize,
    );
    let handler = 0x8035_73B0u32.wrapping_add(index.wrapping_mul(0x14));
    platform::call4(0x8008_F1B0, handler, dispatch, arg4, arg5)
}

/// Second copy of [`request_dvd_load_from_table_a_80092fd0`], reading `0x802F0458` and the table at
/// `0x803574D8`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800930A0`; unreferenced
///   `.text` start.
/// - Address: `0x800930A0`, extent `196` bytes, ending at the `bclr 20,0` at
///   `0x80093164`.
/// - Table: none - unreferenced start; the body reads the 14-word block at
///   `0x802F0458` and the 0x14-stride entries at `0x803574D8`.
/// - Observed: instruction for instruction the same shape as
///   [`request_dvd_load_from_table_a_80092fd0`] with the two data bases above; `r3 = 0x803574D8 +
///   index*0x14`.
///
/// # Arguments
/// * `index` - entry index into the `0x14`-stride table (`r3`).
/// * `arg4` - forwarded as `r5`.
/// * `arg5` - forwarded as `r6`.
///
/// # Returns
/// The `0x8008F1B0` result.
///
/// # Confidence
/// medium - the only differences from [`request_dvd_load_from_table_a_80092fd0`] are the two literal
/// data bases, both from the listing.
pub unsafe fn request_dvd_load_from_table_b_800930a0(index: u32, arg4: u32, arg5: u32) -> u32 {
    let mut record = platform::GuestLocal::at_frame(8, [0u32; 14]);
    for (word, item) in record.iter_mut().enumerate() {
        *item = Dat802f0458::at(0x802F_0458).unk_0_by_4(word);
    }
    let dispatch = platform::read_u32(
        record.as_ptr() as usize + ((index << 2) & 0xFFFF_FFFC) as usize,
    );
    let handler = 0x8035_74D8u32.wrapping_add(index.wrapping_mul(0x14));
    platform::call4(0x8008_F1B0, handler, dispatch, arg4, arg5)
}

/// Probes one table entry and submits a small stack record to `0x802D9670`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80093440`; unreferenced
///   `.text` start.
/// - Address: `0x80093440`, extent `140` bytes, ending at the `bclr 20,0` at
///   `0x800934CC`.
/// - Table: none - unreferenced start; the body reads the pointer table at
///   `0x80357368`, the word `0x80357620` and the globals `0x8042A480` /
///   `0x8042AFD0`.
/// - Observed: `stwu r1,-0x10`; `object = u32[0x80357368 + index*4]`; call its
///   vtable slot `+0x0C` (result unused); build a six-byte record at `r1+8`
///   with byte `+0` = 4, halfwords `+2`/`+4` = `u16[object+4] >> 1` and
///   `u16[object+6] >> 1`; `0x802D9670(u32[0x8042AFD0], u32[0x80357620],
///   &record)`, where the second object comes from `u32[0x8042A480]`.
///
/// # Arguments
/// * `index` - pointer-table index (`r3`).
///
/// # Returns
/// The `0x802D9670` result.
///
/// # Confidence
/// medium - every load, shift and call is literal; the record fields are
/// inferred to be a size pair.
pub unsafe fn change_effect_texture_by_index_80093440(index: u32) -> u32 {
    let object = platform::read_u32(
        0x8035_7368usize.wrapping_add((index << 2) as usize),
    );
    let vtable = platform::read_u32(object as usize) as usize;
    platform::call1(platform::read_u32(vtable + 0x0C) as usize, object);

    let shared = platform::read_u32(0x8042_A480) as usize;
    let record = platform::read_u32(shared);
    let record_view = Obj80093440::at(record as usize);
    let mut data = platform::GuestLocal::at_frame(8, [0u8; 8]);
    data[0] = 4;
    platform::write_u16(
        data.as_mut_ptr() as usize + 2,
        record_view.unk_4() >> 1,
    );
    platform::write_u16(
        data.as_mut_ptr() as usize + 4,
        record_view.unk_6() >> 1,
    );
    platform::call3(
        0x802D_9670,
        platform::read_u32(0x8042_AFD0),
        platform::read_u32(0x8035_7620),
        data.as_mut_ptr() as usize as u32,
    )
}

/// Returns `1` when an active player is horizontally closer to `this` than
/// `threshold`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80097800`; unreferenced
///   `.text` start.
/// - Address: `0x80097800`, extent `188` bytes, ending at the `bclr 20,0` at
///   `0x800978BC`.
/// - Table: none - unreferenced start in `work/phase15/v2/v03.tsv`.
/// - Observed: `stwu r1,-0x40`; save `r29`-`r31`, `f31 = f1`, `r31 = 1`,
///   `r30 = 0`, `r29 = r3`; loop 4 slots: `0x8005F900(slot)`, skip null or a
///   slot whose bit is clear in `u8[0x80429CA8]`; `f0 = |f32[actor+0xAC] -
///   f32[this+0xAC]|`; `fcmpo f0,f31` + `bc 4,0` continues unless `f0 <
///   f31`; return `1` on a hit, `0` after the fourth.
///
/// # Arguments
/// * `this` - reference object with its x at `+0xAC` (`r3`).
/// * `threshold` - exclusive horizontal bound (`f1`).
///
/// # Returns
/// `1` on the first player closer than `threshold`, else `0`.
///
/// # Confidence
/// medium - the mask byte, loop bound and comparison are literal; the active
/// mask's exact semantics are inferred from the four-slot loop.
pub unsafe fn test_player_within_x_80097800(this: u32, threshold: f32) -> u32 {
    let obj80097800 = Obj80097800::at(this as usize);
    let player_actor = crate::platform::guest_fn!(0x8005_F900, fn(u32) -> u32);
    for slot in 0..4u32 {
        let actor = player_actor(slot);
        let actor_view = DAcPy::at(actor as usize);
        if actor == 0 {
            continue;
        }
        if platform::read_u8(0x8042_9CA8) & (1u8 << (slot & 7)) == 0 {
            continue;
        }
        let dx = actor_view.as_da_pl_base().as_d_actor().as_d_base_actor().pos().x()
            - obj80097800.unk_ac();
        if dx.abs() < threshold {
            return 1;
        }
    }
    0
}

/// Samples a 25-entry block from `this+0x604`, normalises two vectors, and
/// feeds a scaled blend to the sub-object at `this+0x8E0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8009C8D0`; unreferenced
///   `.text` start.
/// - Address: `0x8009C8D0`, extent `336` bytes, ending at the `bclr 20,0` at
///   `0x8009CA20`.
/// - Table: none - unreferenced start in `work/phase15/v2/v03.tsv`.
/// - Observed: `stwu r1,-0xA0`; save `f31 = f1`; `0x80168180(this+0x604, 25,
///   r1+0x50)`; copy `r1+0x54/0x64/0x74` (V0) to `r1+0x44` and
///   `r1+0x5C/0x6C/0x7C` (V1) to `r1+0x38`; `0x80170980(&V0)`; then
///   `f0/f1/f3 = V1 + 12*V0` stored at `r1+0x2C/0x30/0x34`; when
///   `f31 < 0.4` compute `f31 = 0.01 + 0.09*((0.4-f31)/0.4)` and call the
///   `+0x8E0` vtable slot `+0xA0` with `(r4=0x803126B8, r5=0, r6=&blend,
///   r7=0, r8=0, f1=f31)`, then slot `+0x2C` with `(r4=3, f1=f31)`.
///
/// # Arguments
/// * `this` - object whose `+0x604` sample block and `+0x8E0` child are used.
/// * `radius` - entry `f1`; values `>= 0.4` stop after the sample copy.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every offset, constant and call is literal; the meaning of the
/// sample block and the two virtual slots is inferred from the call shape.
pub unsafe fn spawn_effect_at_node25_8009c8d0(this: u32, radius: f32) {
    let mut samples = platform::GuestLocal::at_frame(0x50, [0f32; 16]);
    platform::call3(
        0x8016_8180,
        this.wrapping_add(0x604),
        25,
        samples.as_mut_ptr() as usize as u32,
    );

    let mut normal = platform::GuestLocal::at_frame(0x44, [samples[1], samples[5], samples[9]]);
    platform::call1(0x8017_0980, normal.as_mut_ptr() as usize as u32);

    let mut output = platform::GuestLocal::at_frame(0x2C, [0f32; 3]);
    output[0] = samples[3] + 12.0 * normal[0];
    output[1] = samples[7] + 12.0 * normal[1];
    output[2] = samples[11] + 12.0 * normal[2];

    if radius >= 0.4 {
        return;
    }

    // The `+0xA0` call still holds the bare product in `f1`; only the `+0x2C`
    // call gets the `0.01 +` sum kept in `f31`.
    let part = 0.09 * ((0.4 - radius) / 0.4);
    let scaled = 0.01 + part;
    let object = this.wrapping_add(0x8E0);
    let vtable = platform::read_u32(object as usize) as usize;
    let method = platform::read_u32(vtable + 0xA0);
    let call = crate::platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, u32, f32) -> u32);
    call(
        object,
        0x8031_26B8,
        0,
        output.as_mut_ptr() as usize as u32,
        0,
        0,
        part,
    );

    let vtable = platform::read_u32(object as usize) as usize;
    let method = platform::read_u32(vtable + 0x2C);
    let tail = crate::platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
    tail(object, 3, scaled);
}

/// Runs one post-collision step: gate on two state bytes, probe two virtual
/// slots, run a per-mode callback, offset a sampled position and report it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800A0B30`; unreferenced
///   `.text` start.
/// - Address: `0x800A0B30`, extent `316` bytes, ending at the `bclr 20,0` at
///   `0x800A0C6C`.
/// - Table: none - unreferenced start; the body reads the float table at
///   `0x8042C300` (via `r2-0x6D80`) and the manager at `0x80429D5C`.
/// - Observed: `stwu r1,-0x30`; saves `r29`-`r31`, `r30 = r4`, `r31 = r5`;
///   return when `u8[this+0x432]` or `u8[this+0x390]` is non-zero;
///   `0x800A0B7C` loads `[this+0x394]` and calls slot `+0x28`, then the
///   result's slot `+0x14` with `r4=0x80368004`; return when that result is
///   non-zero and `u32[this+0x49C]` is non-zero; call the actor `+0x60` slot
///   `+0x98`; `arg5 == 1` calls `0x800A0DC0(this,arg4)` and returns, otherwise
///   `0x800A1190(this,arg4,0)` and then
///   `0x8006CED0(&pos,this)`; `pos.x += f32[0x8042C300 +
///   (u8[this+0x430]<<2)]`; `0x800954D0(this,&pos)`; `0x8006A4B0(&info,
///   this+0xAC)`; `0x80197F00(u32[0x80429D5C], 379, &info, 0)`.
///
/// # Arguments
/// * `this` - actor object (`r3`).
/// * `arg4` - forwarded to the per-mode callback (`r4`).
/// * `arg5` - mode selector: `1` takes the first callback (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the gates, virtual slots, callbacks and stack vectors are literal;
/// the state bytes and the sampled float table are not semantically named.
pub unsafe fn kill_enemy_with_smoke_or_spin_800a0b30(this: u32, arg4: u32, arg5: u32) {
    let base = this as usize;
    let base_view = DEn::at(base);
    if base_view.death_pending() != 0 || base_view.unk_390_u8() != 0 {
        return;
    }

    let sub = this.wrapping_add(0x394);
    let first = vcall0(sub, 0x28);
    let second = vcall1(first, 0x14, 0x8035_8004);
    if second != 0 && base_view.unk_49c() != 0 {
        return;
    }

    let vtable = base_view.as_d_actor_multi_state().as_d_actor().as_d_base_actor().as_d_base().unk_60() as usize;
    platform::call1(platform::read_u32(vtable + 0x98) as usize, this);

    if arg5 == 1 {
        // `bl 0x800A0DC0` then `b 0x800A0C54`: the smoke path ends here.
        platform::call2(0x800A_0DC0, this, arg4);
        return;
    }
    platform::call3(0x800A_1190, this, arg4, 0);

    let mut position = platform::GuestLocal::at_frame(0x10, [0f32; 3]);
    platform::call2(0x8006_CED0, position.as_mut_ptr() as usize as u32, this);

    let index = base_view.death_variant() as u32;
    let delta = platform::read_f32(
        0x8042_C300usize.wrapping_add(((index << 2) & 0xFFFF_FFFC) as usize),
    );
    position[0] += delta;
    platform::call2(0x8009_54D0, this, position.as_mut_ptr() as usize as u32);

    let manager = platform::read_u32(0x8042_9D5C);
    let mut info = platform::GuestLocal::at_frame(8, [0u32; 2]);
    platform::call2(
        0x8006_A4B0,
        info.as_mut_ptr() as usize as u32,
        this.wrapping_add(0xAC),
    );
    platform::call4(
        0x8019_7F00,
        manager,
        379,
        info.as_mut_ptr() as usize as u32,
        0,
    );
}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P90: deferred starts from `work/phase15/deferred/d01.tsv`.
//
// Every address below begins with `stwu r1,...` and is immediately preceded by
// a `bclr 20,0` or a zero word. Extents were measured by walking the listing to
// its own `bclr 20,0`/tail terminator. No data word points at these starts.
// ---------------------------------------------------------------------------

/// Initialises a render/effect object: sends six SDA2 singles to
/// `0x800D80B0`, configures the `0x801C`-style resource through `0x800DF860`,
/// clears the `+0x2C..+0x3B` words and asks `0x800B2EE0` twice for the two
/// `0x10000` handles.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80088DD0`.
/// - Address: `0x80088DD0`, extent `0xAC` bytes (end `0x80088E7C`), ending at
///   the `bclr 20,0` at `0x80088E78`; the two words before the entry are zero.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred/d01.tsv`.
/// - Observed: `stwu r1,-0x20`; `mflr`; loads the SDA2 singles
///   `0x8042BF58` (`0.05`), `0x8042BF5C` (`0.01`), `0x8042BF60` (`2.0`),
///   `0x8042BF64` (`0.0`, also copied into `f5`) and `0x8042BF68` (`0.1`);
///   `bl 0x800D80B0(this,f1..f6)`; `li r0,128` stored at `r1+8`;
///   `bl 0x800DF860(this+0x18,64,32,2,0x800,0,0,8,<stack 128>)`; stores
///   `0.0` at `+0x2C`/`+0x30`, `0` at `+0x34` (halfword) and `+0x3A`/`+0x3B`
///   (bytes); `li r3,0x10000` + `bl 0x800B2EE0` twice, storing the results at
///   `+0x36`/`+0x38` (halfwords); `bl 0x80088E80(this)`; epilogue.
///
/// # Arguments
/// * `this` - object owning the `+0x18` resource and the `+0x2C`-block fields.
///
/// # Returns
/// Nothing; the epilogue leaves the last callee's `r3`.
///
/// # Confidence
/// medium - every constant, offset and call target is literal; the SDA2 values
/// were read from `main.dol`, and the 9th argument is placed on the stack by
/// the call helper exactly as the original's `r1+8` word.
pub unsafe fn init_boat_log_80088dd0(this: u32) {
    let obj80088dd0 = Obj80088dd0::at(this as usize);
    let init = crate::platform::guest_fn!(
        0x800D_80B0,
        fn(u32, f32, f32, f32, f32, f32, f32)
    );
    init(this, 0.05, 0.01, 2.0, 0.0, 0.0, 0.1);
    let setup = crate::platform::guest_fn!(
        0x800D_F860,
        fn(u32, u32, u32, u32, u32, u32, u32, u32, u32)
    );
    setup(this.wrapping_add(0x18), 64, 32, 2, 0x800, 0, 0, 8, 128);
    obj80088dd0.set_unk_2c(0.0);
    obj80088dd0.set_unk_30(0.0);
    obj80088dd0.set_unk_34(0);
    obj80088dd0.set_unk_3a(0);
    obj80088dd0.set_unk_3b(0);
    let first = platform::call1(0x800B_2EE0, 0x1_0000);
    obj80088dd0.set_unk_36(first as u16);
    let second = platform::call1(0x800B_2EE0, 0x1_0000);
    obj80088dd0.set_unk_38(second as u16);
    platform::call1(0x8008_8E80, this);
}

/// Deleting destructor for another class derived from the `0x8016A030` base.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008C1A0`.
/// - Address: `0x8008C1A0`, extent `0x5C` bytes (end `0x8008C1FC`), ending at
///   the `bclr 20,0` at `0x8008C1FC`; the two words before the entry are zero.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred/d01.tsv`.
/// - Observed: `stwu r1,-0x10`; `mflr`; `cmpwi r3,0`; three consecutive `beq`s
///   to the epilogue (the second and third re-test the unchanged `r3` and are
///   redundant); `li r4,0`; `bl 0x8016A030`; `cmpwi r31,0` (`deleting`);
///   `ble` skips `bl 0x802B9280`; the epilogue returns `this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted.
/// * `deleting` - the allocation is freed only when this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - every branch, call and offset is literal; the redundant tests are
/// dropped because `r3` is unchanged between them.
pub unsafe fn destroy_object_8008c1a0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
    }
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Walks five `+0x30` links, calling virtual slot `+0x0C` on each child, then
/// hands the sixth child to `0x8009AAA0` before the common cleanup.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8009A9C0`.
/// - Address: `0x8009A9C0`, extent `0xDC` bytes (end `0x8009AA9C`), ending at
///   the `bclr 20,0` at `0x8009AA98`; the word before the entry is `bclr` and
///   the next word is zero.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred/d01.tsv`.
/// - Observed: `r31 = this`; five times: `r3 = [r31+0x30]`,
///   `r12 = [r3]`, `r12 = [r12+0xC]`, `bcctr` with `r3`; a non-zero result
///   jumps to the cleanup with `r31` unchanged, while a zero result does
///   `r31 = r3`; after the fifth zero result `r3 = [r31+0x30]`,
///   `bl 0x8009AAA0`, `r31 = r3`; cleanup `bl 0x8015F930(r31)`; epilogue.
///
/// # Arguments
/// * `this` - head of the five-link `+0x30` chain.
///
/// # Returns
/// The word that `0x8015F930` returns for the last node (its `+8` word).
///
/// # Confidence
/// medium - the link offset, vtable slot and five iterations are literal; the
/// roles of `0x8009AAA0` and `0x8015F930` are inferred from their call shape.
pub unsafe fn walk_child_chain_8009a9c0(this: u32) -> u32 {
    let mut node = this;
    let mut completed = true;
    for probe in 0..5 {
        let object = Obj8009a9c0::at(node as usize).unk_30();
        let vtable = platform::read_u32(object as usize);
        let method = platform::read_u32(vtable as usize + crate::game::vslot::S_STATE_ID_IS_NULL);
        if platform::call1(method as usize, object) != 0 {
            completed = false;
            break;
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe != 4 {
            node = Obj8009a9c0::at(node as usize).unk_30();
        }
    }
    if completed {
        let object = Obj8009a9c0::at(node as usize).unk_30();
        node = platform::call1(0x8009_AAA0, object);
    }
    // observed: the result of `0x8015F930` stays in r3 through the epilogue.
    platform::call1(0x8015_F930, node)
}

/// Twin of `walk_child_chain_8009a9c0` that hands the sixth child to `0x8009E830`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8009E750`.
/// - Address: `0x8009E750`, extent `0xDC` bytes (end `0x8009E82C`), ending at
///   the `bclr 20,0` at `0x8009E828`; the word before the entry is `bclr` and
///   the next word is zero.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred/d01.tsv`.
/// - Observed: the same five-link walk as `0x8009A9C0` (`r3 = [r31+0x30]`,
///   `r12 = [r12+0xC]`, `bcctr`, `r31 = r3` on success); after five successes
///   `bl 0x8009E830([r31+0x30])`, then `bl 0x8015F930(r31)`; epilogue.
///
/// # Arguments
/// * `this` - head of the five-link `+0x30` chain.
///
/// # Returns
/// The word that `0x8015F930` returns for the last node (its `+8` word).
///
/// # Confidence
/// medium - identical to `walk_child_chain_8009a9c0` except for the sixth-child target, which
/// is literal.
pub unsafe fn walk_child_chain_8009e750(this: u32) -> u32 {
    let mut node = this;
    let mut completed = true;
    for probe in 0..5 {
        let object = Obj8009e750::at(node as usize).unk_30();
        let vtable = platform::read_u32(object as usize);
        let method = platform::read_u32(vtable as usize + crate::game::vslot::S_STATE_ID_IS_NULL);
        if platform::call1(method as usize, object) != 0 {
            completed = false;
            break;
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe != 4 {
            node = Obj8009e750::at(node as usize).unk_30();
        }
    }
    if completed {
        let object = Obj8009e750::at(node as usize).unk_30();
        node = platform::call1(0x8009_E830, object);
    }
    // observed: the result of `0x8015F930` stays in r3 through the epilogue.
    platform::call1(0x8015_F930, node)
}

/// Clears the transient state of a player-like object and resets three flag
/// words after asking `0x8005F900` for its player.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8009EDB0`.
/// - Address: `0x8009EDB0`, extent `0x74` bytes (end `0x8009EE24`), ending at
///   the `bclr 20,0` at `0x8009EE20`; the two words before the entry are zero.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred/d01.tsv`.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r30 = this`;
///   `r3 = (signed byte)[this+0x38D]`; `bl 0x8005F900`;
///   `r4 = this`; `bl 0x8012E510`; `r0 = [this+0x178]`; store byte `0` at
///   `+0x175`; `rlwinm r0,r0,0,25,23` (clears `0x80`); store `r0` at `+0x178`;
///   `bl 0x800D98F0(this+0x2DC,0)`; store `0` at `+0x274`;
///   `rlwinm r0,[this+0x12C],0,0,29` (clears bits 0-1) and store it back;
///   epilogue.
///
/// # Arguments
/// * `this` - player-like object.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every load, mask, store and call target is literal; only the roles
/// of the `0x38D` slot and of `0x8012E510` are inferred.
pub unsafe fn release_player_hold_8009edb0(this: u32) {
    let obj8009edb0 = Obj8009edb0::at(this as usize);
    let slot = obj8009edb0.unk_38d() as i8 as u32;
    let player = platform::call1(0x8005_F900, slot);
    platform::call2(0x8012_E510, player, this);
    obj8009edb0.set_unk_175(0);
    let flags = obj8009edb0.unk_178();
    obj8009edb0.set_unk_178(flags & 0xFFFF_FF7F);
    platform::call2(0x800D_98F0, this.wrapping_add(0x2DC), 0);
    obj8009edb0.set_unk_274(0);
    let flags = obj8009edb0.unk_12c();
    obj8009edb0.set_unk_12c(flags & 0xFFFF_FFFC);
}

/// Separates two actors, runs three scale-by-`1.0` steps through virtual slots
/// `+0x304`/`+0x308` and finishes with slot `+0x3FC` when `0x80056CF0` says the
/// pair is still active.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800A2BF0`.
/// - Address: `0x800A2BF0`, extent `0x108` bytes (end `0x800A2CF8`), ending at
///   the `bclr 20,0` at `0x800A2CF4`; the word before the entry is `bclr` and
///   the next word is zero.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred/d01.tsv`.
/// - Observed: `r31 = [this+4]`, `r30 = [other+4]`; if
///   `(byte)[r30+0x38C] != 1` return; write `[r30+0xAC] - [r31+0xAC]` at
///   `r1+0x10` and `[r30+0xB0] - [r31+0xB0]` at `r1+0x14`;
///   `bl 0x802BE640(r1+0x10)`; multiply both by the SDA2 single `0x8042C334`
///   (`1.0`) and mirror them to `r1+8`/`r1+0xC`/`r1+0x18`/`r1+0x1C`;
///   virtual slot `+0x304` on `r31` (vtable at `+0x60`) with `f1=1.0`, then
///   slot `+0x308` with `f1 = <result>` (`[r1+0x18]` becomes the product), then multiply
///   `[r1+0x1C]` by the second result and store it back; `bl 0x80056CF0(r30,79)`;
///   if it returns `0`, virtual slot `+0x3FC` on `r30` with
///   `(r30,1,0,0,f1=[r1+0x1C],f2=[r1+0x18])`; epilogue.
///
/// # Arguments
/// * `this` - owner whose `+4` word is `r31`.
/// * `other` - pair object whose `+4` word is `r30`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every offset, constant, branch and call target is literal; the two
/// vtable slots and `0x802BE640` are called through their resolved addresses,
/// and their float return/argument shape is read from the register use.
pub unsafe fn push_player_away_from_actor_800a2bf0(this: u32, other: u32) {
    let obj800a2bf0 = Obj800a2bf0::at(this as usize);
    let other_view = Obj800a2bf0Other::at(other as usize);
    let this_fields = obj800a2bf0.fields();
    let this_fields_view = Obj800a2bf0ThisFields::at(this_fields as usize);
    let other_fields = other_view.unk_4();
    let other_fields_view = DaPlBase::at(other_fields as usize);
    if other_fields_view.as_d_actor().kind() != 1 {
        return;
    }
    let mut stack = platform::GuestLocal::at_frame(0x08, [0f32; 6]);
    // `fsubs f0,f1,f0` with `f1` from `r30` (`other`'s fields): other - this.
    stack[2] = other_fields_view.as_d_actor().as_d_base_actor().pos().x()
        - this_fields_view.unk_ac();
    stack[3] = other_fields_view.as_d_actor().as_d_base_actor().pos().y()
        - this_fields_view.unk_b0();
    platform::call1(0x802B_E640, stack.elem_ptr(2) as u32);
    // The SDA2 single at 0x8042C334 is 1.0; the original still multiplies.
    let x = stack[2] * 1.0;
    let y = stack[3] * 1.0;
    stack[0] = x;
    stack[1] = y;
    stack[4] = x;
    stack[5] = y;
    let vtable = this_fields_view.unk_60();
    let method = platform::read_u32(vtable as usize + 0x304);
    let first_call = crate::platform::guest_fn!(method, fn(u32, f32) -> f32);
    let first = first_call(this_fields, 1.0);
    let second_input = stack[4] * first;
    stack[4] = second_input;
    let vtable = this_fields_view.unk_60();
    let method = platform::read_u32(vtable as usize + 0x308);
    let second_call = crate::platform::guest_fn!(method, fn(u32, f32) -> f32);
    // `f1` still holds the `+0x304` result when `+0x308` is called.
    let second = second_call(this_fields, first);
    let third_input = stack[5] * second;
    stack[5] = third_input;
    if platform::call2(0x8005_6CF0, other_fields, 79) != 0 {
        return;
    }
    let vtable = other_fields_view.unk_60();
    let method = platform::read_u32(vtable as usize + 0x3FC);
    let final_call = crate::platform::guest_fn!(
        method,
        fn(u32, u32, u32, u32, f32, f32)
    );
    final_call(other_fields, 1, 0, 0, third_input, stack[4]);
}

/// Checks two conditions on a linked actor pair and arms a `+0x504` timer.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B0840`.
/// - Address: `0x800B0840`, extent 340 bytes, ending at the `bclr 20,0` at
///   `0x800B0994`; the following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d02.tsv`; no data word
///   names this start.
/// - Observed: clears `*out`; `holder = *(*(source + 8) + 4)`; when either
///   `holder+0x1074` or `holder+0x1078` is non-zero and `holder+0xEC > 0.0`,
///   returns `1` with `*out` still `0`. Otherwise `0x80070CB0(holder+0x1EC)`
///   must return `0`, `actor+0xEC` must be `> 0.0`, and `holder+0xB0` must be
///   `>= (holder+0x1090 == 3 ? 4.0 : 10.0) + actor+0xB0`; then the actor's
///   `+0x60` vtable `+0x6C` slot returns a record whose first byte, signed and
///   doubled, selects `actor + 2*byte + 0x504`, where the halfword `24` is
///   stored, `*out = 1`, and the result is `1`.
///
/// # Arguments
/// * `_this` - unused (`r3`).
/// * `out` - flag word cleared on entry, set to `1` when the timer is armed
///   (`r4`).
/// * `actor` - actor whose `+0xEC`/`+0xB0` state and `+0x504` timer are used
///   (`r5`).
/// * `source` - pointer whose `+8` word leads to the state holder (`r6`).
///
/// # Returns
/// `1` when the timer is armed, otherwise `0`.
///
/// # Side effects
/// Writes `*out` and one halfword in the actor; no allocation.
///
/// # Safety
/// `out`, `source`, the holder and the returned record must be readable; the
/// holder's `+0x60` vtable must expose a callable `+0x6C` slot.
///
/// # Confidence
/// medium - every load, compare, branch and store is literal; the actor/state
/// roles are inferred from the `+0xEC`/`+0xB0`/`+0x504` offsets.
pub unsafe fn check_contact_and_arm_hit_timer_800b0840(_this: u32, out: u32, actor: u32, source: u32) -> u32 {
    let source_view = Obj800b0840::at(source as usize);
    let actor_view = Obj800b0840Actor::at(actor as usize);
    platform::write_u32(out as usize, 0);
    let chain = source_view.chain();
    let chain_view = Obj800b0840Chain::at(chain as usize);
    let holder = chain_view.holder();
    let holder_view = Obj800b0840Holder::at(holder as usize);
    let flags = holder_view.unk_1074()
        | holder_view.unk_1078();
    // `fcmpo` + `ble` skip: an unordered (NaN) `+0xEC` still returns `1`.
    if flags != 0 && !(holder_view.unk_ec() <= 0.0) {
        return 1;
    }
    if platform::call1(0x8007_0CB0, holder.wrapping_add(0x1EC)) != 0 {
        return 0;
    }
    if actor_view.unk_ec() <= 0.0 {
        return 0;
    }
    // SDA2 `0x8042C48C` is `4.0`.
    let threshold = if holder_view.unk_1090() == 3 {
        4.0
    } else {
        10.0
    };
    let limit = threshold + actor_view.unk_b0();
    // `cror eq,gt,eq` + `bne`: continue only when ordered and `>=`.
    if !(holder_view.unk_b0() >= limit) {
        return 0;
    }
    // The vtable is the `+0x60` word (`lwz r12,0x60(r30)`), not `+0`.
    let vtable = platform::read_u32(holder as usize + 0x60) as usize;
    let record = platform::call1(platform::read_u32(vtable + 0x6C) as usize, holder);
    let record_view = Obj800b0840Record::at(record as usize);
    let index = record_view.unk_0() as i8 as i32 * 2;
    let slot = actor
        .wrapping_add(index as u32)
        .wrapping_add(0x504);
    platform::write_u16(slot as usize, 24);
    platform::write_u32(out as usize, 1);
    1
}

/// Releases the object when the delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B7C10`.
/// - Address: `0x800B7C10`, extent 60 bytes, ending at the `bclr 20,0` at
///   `0x800B7C4C`; the following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d02.tsv`; no data word
///   names this start.
/// - Observed: `stwu r1,-0x10`; `cmpi cr0,3,r3,0` + `beq` skip everything for a
///   null `this`; `cmpi cr0,4,r4,0` + `bc 4,1` (`ble`) skip the free for a
///   non-positive delete flag; only then `bl 0x802B9280(this)`; `mr r3,r31`
///   returns `this`.
///
/// # Arguments
/// * `this` - object to release (r3); may be null.
/// * `deleting` - positive values run the release (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be a live allocation accepted by `0x802B9280`.
///
/// # Confidence
/// medium - the two tests, the single guarded call and the return are literal;
/// the flag's delete meaning is inferred from the scalar-destructor shape.
pub unsafe fn free_object_800b7c10(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Releases the object when the delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BC2A0`.
/// - Address: `0x800BC2A0`, extent 60 bytes, ending at the `bclr 20,0` at
///   `0x800BC2DC`; the following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d02.tsv`; no data word
///   names this start.
/// - Observed: byte-identical twin of `free_object_800b7c10`; `cmpi cr0,3,r3,0` +
///   `beq` skip the null `this`; `cmpi cr0,4,r4,0` + `bc 4,1` (`ble`) skip a
///   non-positive delete flag; then `bl 0x802B9280(this)`; returns `this`.
///
/// # Arguments
/// * `this` - object to release (r3); may be null.
/// * `deleting` - positive values run the release (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be a live allocation accepted by `0x802B9280`.
///
/// # Confidence
/// medium - every branch and the call are literal; the delete meaning is
/// inferred from the scalar-destructor shape.
pub unsafe fn free_object_800bc2a0(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Compares the second `:`-separated field of the object's string with a key.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BAB20`.
/// - Address: `0x800BAB20`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x800BABA4`; the following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d02.tsv`; no data word
///   names this start.
/// - Observed: instruction-for-instruction twin of `match_name_suffix_800d8020`: searches
///   `text` for `:` (`0x802E1C40`), keeps the byte after it when found, calls
///   the object's `+0x20` virtual slot, searches that result for `:` again,
///   then `0x802E1AB4(second + 1, key)` returns `1` when the byte compare is
///   zero and `0` otherwise.
///
/// # Arguments
/// * `this` - object whose `+0x20` virtual slot is called (r3).
/// * `text` - first key string (r4), advanced past its first `:`.
///
/// # Returns
/// `1` when the field after the second `:` matches `text`, otherwise `0`.
///
/// # Safety
/// `this` must expose a readable vtable with a callable `+0x20` slot; `text`
/// must point at a readable NUL-terminated string.
///
/// # Confidence
/// high - the listing matches the staged `match_name_suffix_800d8020` body instruction for
/// instruction (only the relative call displacements differ).
pub unsafe fn match_name_suffix_800bab20(this: u32, text: u32) -> u32 {
    let mut key = text;
    let colon = platform::call2(0x802E_1C40, key, 0x3A);
    if colon != 0 {
        key = colon.wrapping_add(1);
    }
    let second = crate::game::bases::vmethod0(this as usize, 0x20);
    let colon = platform::call2(0x802E_1C40, second, 0x3A);
    let found = platform::call2(0x802E_1AB4, colon.wrapping_add(1), key);
    if found == 0 {
        1
    } else {
        0
    }
}

/// Applies the per-part tweak selected by a resolved part name: the face turns
/// by two 90-degree units and the arm/leg/root flags scale three-float vectors.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8009DA80`; reached from the
///   data word at `0x80313380`.
/// - Address: `0x8009DA80`, extent 564 bytes, ending at the `bclr 20,0` at
///   `0x8009DCB4`; the next word is zero.
/// - Table: slot `163` of `0x803130F8` (word at `0x80313380`), a 167-slot run.
/// - Observed: `node = 0x8023B300(r6)`, `key = node + u32[node+8]` (zero when
///   that word is zero). A string compare with `0x80427A50` (`"face_1"`) adds
///   `(i16[this->4+0x75C]*90)` and `(i16[this->4+0x75A]*90)`, each divided by
///   `0x4000` toward zero by the `srawi 14`/`addze` pair, to `+0x30`/`+0x34` of the `0x80241710`
///   position and writes it back through `0x80241AA0`. Otherwise the flag bytes
///   at `this->4+0x7B5`/`+0x7B4`/`+0x7B6` gate the `"arm_l1"/"arm_r1"`,
///   `"leg_l1"/"leg_r1"` and `"koopaJr_all_root"` compares, each writing the
///   `0.001` or `0.01` SDA constant into a three-float vector and calling
///   `0x80241A00`.
///
/// # Arguments
/// - `this`: actor/character base (`r3`).
/// - `_arg4`: unused second word (`r4`).
/// - `target`: object passed to the transform calls (`r5`).
/// - `source`: record resolved by `0x8023B300` (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the four key strings, all call targets and every offset are
/// literal; the `0x001000`-scale stores are `0.001`/`0.01` read from SDA2, and
/// the signed `srawi 14`/`addze` divide is reproduced as an `i32` quotient
/// truncated toward zero.
pub unsafe fn adjust_model_node_by_part_name_8009da80(this: u32, _arg4: u32, target: u32, source: u32) {
    let base = this as usize;
    let base_view = Obj8009da80::at(base);
    let node = platform::call2(0x8023_B300, source, _arg4);
    let node_view = Nw4rG3dResNode::at(node as usize);
    let offset = (node_view.relative_offset() as u32);
    let key = if offset != 0 {
        node.wrapping_add(offset)
    } else {
        0
    };
    let selected = |name: u32| platform::call2(0x802E_1AB4, key, name) == 0;

    if selected(0x8042_7A50) {
        let holder = base_view.unk_4() as usize;
        let a = (Obj8009da80Holder::at(holder).unk_75c() as i16 as i32) * 90;
        let b = (Obj8009da80Holder::at(holder).unk_75a() as i16 as i32) * 90;
        // `srawi 14` + `addze`: a signed divide by `0x4000` that truncates.
        let ax = (a / 0x4000) as f32;
        let ay = (b / 0x4000) as f32;
        let mut position = platform::GuestLocal::at_frame_unwritten(0x2C, [0f32; 3]);
        platform::call2(0x8024_1710, target, position.as_mut_ptr() as u32);
        position[1] = platform::fadds(position[1] as f64, ay as f64);
        position[2] = platform::fadds(position[2] as f64, ax as f64);
        platform::call2(0x8024_1AA0, target, position.as_mut_ptr() as u32);
        return;
    }

    let holder = base_view.unk_4() as usize;
    if Obj8009da80Holder::at(holder).unk_7b5() == 0
        && (selected(0x8042_7A58) || selected(0x8042_7A60))
    {
        let mut vector = platform::GuestLocal::at_frame(0x20, [0.001f32; 3]);
        platform::call2(0x8024_1A00, target, vector.as_mut_ptr() as u32);
    }
    if Obj8009da80Holder::at(holder).unk_7b4() == 0
        && (selected(0x8042_7A68) || selected(0x8042_7A70))
    {
        let mut vector = platform::GuestLocal::at_frame(0x14, [0.001f32; 3]);
        platform::call2(0x8024_1A00, target, vector.as_mut_ptr() as u32);
    }
    if Obj8009da80Holder::at(holder).unk_7b6() == 0 && selected(0x8031_2734) {
        let mut vector = platform::GuestLocal::at_frame(0x08, [0.01f32; 3]);
        platform::call2(0x8024_1A00, target, vector.as_mut_ptr() as u32);
    }
}

// ---------------------------------------------------------------------------
// Lane P102 (refreshed unreferenced `.text` slice `x2/x01`) - one four-byte
// empty leaf at `0x80089B70`
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80089B70`.
/// - Address: `0x80089B70`, extent `4` bytes, ending at the `bclr 20,0` at
///   `0x80089B70`; the preceding routine ends at `0x80089B6C` with the tail
///   branch `b 0x802C38E0`, three zero words follow, and the next routine
///   starts at `0x80089B80` (`stwu r1,-0x20`).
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
/// high - the 4-byte body is exactly one `blr`, after an unconditional tail
/// branch and before zero padding. Lane P73 deferred it as padding, but it has
/// the same isolated four-byte shape as the empty leaves staged by P71/P101.
pub unsafe fn noop_80089b70() {}

// ---------------------------------------------------------------------------
// Lane P103 (unreferenced `.text` slice `x2/x02`) - seven empty leaves and
// three constructors
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80092700`.
/// - Address: `0x80092700`, extent `4` bytes, the single word `bclr 20,0` at
///   `0x80092700`; the preceding routine ends with `bclr 20,0` at
///   `0x800926F8`, three zero words follow, the next routine starts at
///   `0x80092710` (`li r0,0; stw r0,0(r3)`).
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
/// high - the 4-byte body is exactly one `blr`, isolated between a neighbouring
/// terminator plus zero padding and the next routine.
pub unsafe fn noop_80092700() {}

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800929E0`.
/// - Address: `0x800929E0`, extent `4` bytes, the single word `bclr 20,0` at
///   `0x800929E0`; the preceding routine ends with `bclr 20,0` at
///   `0x800929D0`, three zero words follow, the next routine starts at
///   `0x800929F0` (`stwu r1,-0x30`).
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
/// high - the 4-byte body is exactly one `blr`, isolated between a neighbouring
/// terminator plus zero padding and the next routine.
pub unsafe fn noop_800929e0() {}

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80097E48`.
/// - Address: `0x80097E48`, extent `4` bytes, the single word `bclr 20,0` at
///   `0x80097E48`; the preceding routine ends with the tail branch
///   `b 0x800CEA20` at `0x80097E44`, one zero word follows, and the next
///   routine starts at `0x80097E50` (`stwu r1,-0x20`).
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
/// high - the 4-byte body is exactly one `blr`, after an unconditional tail
/// branch and before zero padding.
pub unsafe fn noop_80097e48() {}

/// Constructor of the derived actor/effect object at `0x8009AD30`; chains the
/// `0x800983C0` base and initialises the embedded sub-objects up to `+0xC34`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8009AD30`.
/// - Address: `0x8009AD30`, extent `396` bytes, ending at the `bclr 20,0` at
///   `0x8009AEBC`.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `stwu r1,-0x20`; `r11 = r1+0x20` and `bl 0x802DCD74` save
///   `r27..r31` (the save/restore pair is not modelled); `bl 0x800983C0(this)`;
///   store `0x80312748` at `+0x60`; `+0x600 = 0`; `bl 0x80169CD0(+0x604)`;
///   `bl 0x80168D10(+0x644)` then `+0x644 = 0x80303408`; `+0x67C =
///   0x803395D8`, `+0x680/+0x684 = 0`, `bl 0x8016A5E0(+0x688)`; `+0x6A4 = 0`,
///   `+0x67C = 0x80339518`, `+0x6A8..+0x6BC = 0`, `bl 0x80169CD0(+0x6C0)`;
///   `+0x700 = 0x803395D8`, `+0x704/+0x708 = 0`, `bl 0x8016A5E0(+0x70C)`;
///   `+0x728 = 0`, `+0x700 = 0x80339578`, `+0x72C = 0x803395D8`,
///   `+0x730/+0x734 = 0`, `bl 0x8016A5E0(+0x738)`; `+0x72C = 0x80339518`,
///   `+0x754/+0x7A4/+0x7A8 = 0`, `bl 0x802D7AA0(+0x7B8)`; `+0x8CC/+0x8D0 = 0`,
///   bytes `+0x8D4/+0x8D5 = 0`, `+0x8D8/+0x8DC = 0`, `+0x7B8 = 0x80310ED8`,
///   `bl 0x802D7AA0(+0x8E0)`; `+0x9F4/+0x9F8 = 0`, bytes `+0x9FC/+0x9FD = 0`,
///   `+0xA00/+0xA04 = 0`, `+0x8E0 = 0x80310ED8`,
///   `bl 0x802DC9A0(+0xA08, 0x8009AEC0, 0x80046410, 0x114, 2)`; `+0xC34 = this`,
///   `+0xC30 = 0x80312B78`, `bl 0x8009BA50(this)`; the epilogue restores
///   `r27..r31` through `0x802DCDC0` with `r3 = this`.
///
/// # Arguments
/// * `this` - object being constructed (entry `r3`).
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - every store offset, constant address, call target and argument is
/// literal; only the sub-object roles are inferred from their constructors.
pub unsafe fn init_koopa_jr_base_8009ad30(this: u32) -> u32 {
    let base = this as usize;
    let base_view = DEnBossKoopaJrBase::at(base);
    platform::call1(0x8009_83C0, this);
    base_view.as_d_en_boss().as_d_en().as_d_actor_multi_state().as_d_actor().as_d_base_actor().as_d_base().set_unk_60(0x8031_2748);
    base_view.set_res_file_600(0);
    platform::call1(0x8016_9CD0, this + 0x604);
    platform::call1(0x8016_8D10, this + 0x644);
    base_view.set_fanm(0x8030_3408);
    base_view.set_unk_67c(0x8032_95D8);
    base_view.set_unk_680(0);
    base_view.set_unk_684(0);
    platform::call1(0x8016_A5E0, this + 0x688);
    base_view.set_unk_6a4_u32(0);
    base_view.set_unk_67c(0x8032_9518);
    base_view.set_unk_6a8(0);
    base_view.set_unk_6ac(0);
    base_view.set_tex_srt_name(0);
    base_view.set_clr_anim_name(0);
    base_view.set_res_file_6b8(0);
    base_view.set_tex_srt_clip(0);
    platform::call1(0x8016_9CD0, this + 0x6C0);
    base_view.set_unk_700(0x8032_95D8);
    base_view.set_unk_704(0);
    base_view.set_unk_708(0);
    platform::call1(0x8016_A5E0, this + 0x70C);
    base_view.set_unk_728(0);
    base_view.set_unk_700(0x8032_9578);
    base_view.set_unk_72c(0x8032_95D8);
    base_view.set_unk_730(0);
    base_view.set_unk_734(0);
    platform::call1(0x8016_A5E0, this + 0x738);
    base_view.set_unk_72c(0x8032_9518);
    base_view.set_unk_754(0);
    base_view.set_player_no((0u32 as i32));
    base_view.set_partner(0);
    platform::call1(0x802D_7AA0, this + 0x7B8);
    base_view.set_unk_8cc(0);
    base_view.set_unk_8d0(0);
    base_view.set_unk_8d4(0);
    base_view.set_unk_8d5(0);
    base_view.set_unk_8d8(0);
    base_view.set_unk_8dc(0);
    base_view.set_root_effect(0x8031_0ED8);
    platform::call1(0x802D_7AA0, this + 0x8E0);
    base_view.set_unk_9f4(0);
    base_view.set_unk_9f8(0);
    base_view.set_unk_9fc(0);
    base_view.set_unk_9fd(0);
    base_view.set_unk_a00(0);
    base_view.set_unk_a04(0);
    base_view.set_unk_8e0(0x8031_0ED8);
    platform::call5(
        0x802D_C9A0,
        this + 0xA08,
        0x8009_AEC0,
        0x8004_6410,
        0x114,
        2,
    );
    base_view.set_unk_c34(this);
    base_view.set_unk_c30(0x8031_2B78);
    platform::call1(0x8009_BA50, this);
    this
}

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8009B3F0`.
/// - Address: `0x8009B3F0`, extent `4` bytes, the single word `bclr 20,0` at
///   `0x8009B3F0`; the preceding routine ends with the tail branch
///   `b 0x801662F0` at `0x8009B3EC`, two zero words follow, and the next
///   routine starts at `0x8009B400` (`stwu r1,-0x10`).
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
/// high - the 4-byte body is exactly one `blr`, after an unconditional tail
/// branch and before zero padding.
pub unsafe fn noop_8009b3f0() {}

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8009D00C`.
/// - Address: `0x8009D00C`, extent `4` bytes, the single word `bclr 20,0` at
///   `0x8009D00C`; the preceding routine ends with the tail branch
///   `b 0x80166280` at `0x8009D008`, and the next routine starts at
///   `0x8009D010` (`stwu r1,-0x20`).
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
/// high - the 4-byte body is exactly one `blr`, immediately after an
/// unconditional tail branch and before the next routine.
pub unsafe fn noop_8009d00c() {}

/// Constructor of the second derived object at `0x800A2D20`; chains the
/// `0x80094E80` base and initialises the embedded sub-objects up to `+0xD44`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800A2D20`.
/// - Address: `0x800A2D20`, extent `380` bytes, ending at the `bclr 20,0` at
///   `0x800A2E9C`.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `stwu r1,-0x20`; `bl 0x802DCD74` saves `r28..r31` (not
///   modelled); `bl 0x80094E80(this)`; store `0x80313760` at `+0x60`;
///   `bl 0x80069020(+0x524, 0x80313760)`; `+0x540 = 0`;
///   `bl 0x80169CD0(+0x544)`; `bl 0x80168D10(+0x584)` then
///   `+0x584 = 0x80303408`; `+0x5BC = 0x803395D8`, `+0x5C0/+0x5C4 = 0`,
///   `bl 0x8016A5E0(+0x5C8)`; `+0x5E4 = 0`, `+0x5BC = 0x80339518`,
///   `+0x5E8 = 0`, `+0x5EC = 0x803395D8`, `+0x5F0/+0x5F4 = 0`,
///   `bl 0x8016A5E0(+0x5F8)`; `+0x5EC = 0x80339548`, `+0x614/+0x618 = 0`,
///   `bl 0x80168D10(+0x61C)`, `+0x61C = 0x80313BE8`,
///   `bl 0x8007F7A0(+0x654, 0x80313BE8)`; `+0x738 = 0`;
///   `bl 0x802DC9A0(+0x798, 0x8009AEC0, 0x80046410, 0x114, 2)` and the same
///   for `+0x9C0`; `bl 0x802D7AA0(+0xBE8)`; `+0xCFC/+0xD00 = 0`, bytes
///   `+0xD04/+0xD05 = 0`, `+0xD08/+0xD0C = 0`, `+0xBE8 = 0x80310ED8`,
///   `bl 0x800A3060(+0xD30)`; `+0xD44 = this`, `+0xD40 = 0x80313B18`, and the
///   epilogue restores `r28..r31` through `0x802DCDC0` with `r3 = this`.
///
/// # Arguments
/// * `this` - object being constructed (entry `r3`).
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - every store offset, constant address, call target and argument is
/// literal; only the sub-object roles are inferred from their constructors.
pub unsafe fn construct_enemy_subclass_800a2d20(this: u32) -> u32 {
    let base = this as usize;
    let base_view = Obj800a2d20::at(base);
    platform::call1(0x8009_4E80, this);
    base_view.set_unk_60(0x8031_3760);
    platform::call2(0x8006_9020, this + 0x524, 0x8031_3760);
    base_view.set_unk_540(0);
    platform::call1(0x8016_9CD0, this + 0x544);
    platform::call1(0x8016_8D10, this + 0x584);
    base_view.set_unk_584(0x8030_3408);
    base_view.set_unk_5bc(0x8032_95D8);
    base_view.set_unk_5c0(0);
    base_view.set_unk_5c4(0);
    platform::call1(0x8016_A5E0, this + 0x5C8);
    base_view.set_unk_5e4(0);
    base_view.set_unk_5bc(0x8032_9518);
    base_view.set_unk_5e8(0);
    base_view.set_unk_5ec(0x8032_95D8);
    base_view.set_unk_5f0(0);
    base_view.set_unk_5f4(0);
    platform::call1(0x8016_A5E0, this + 0x5F8);
    base_view.set_unk_5ec(0x8032_9548);
    base_view.set_unk_614(0);
    base_view.set_unk_618(0);
    platform::call1(0x8016_8D10, this + 0x61C);
    base_view.set_unk_61c(0x8031_3BE8);
    platform::call2(0x8007_F7A0, this + 0x654, 0x8031_3BE8);
    base_view.set_unk_738(0);
    platform::call5(
        0x802D_C9A0,
        this + 0x798,
        0x8009_AEC0,
        0x8004_6410,
        0x114,
        2,
    );
    platform::call5(
        0x802D_C9A0,
        this + 0x9C0,
        0x8009_AEC0,
        0x8004_6410,
        0x114,
        2,
    );
    platform::call1(0x802D_7AA0, this + 0xBE8);
    base_view.set_unk_cfc(0);
    base_view.set_unk_d00(0);
    base_view.set_unk_d04(0);
    base_view.set_unk_d05(0);
    base_view.set_unk_d08(0);
    base_view.set_unk_d0c(0);
    base_view.set_unk_be8(0x8031_0ED8);
    platform::call1(0x800A_3060, this + 0xD30);
    base_view.set_unk_d44(this);
    base_view.set_unk_d40(0x8031_3B18);
    this
}

/// Constructor of the larger derived object at `0x800A88A0`; chains the
/// `0x800983C0` base, builds the sub-objects up to `+0xAF4` and allocates the
/// four-byte `+0x51C` child.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800A88A0`.
/// - Address: `0x800A88A0`, extent `512` bytes, ending at the `bclr 20,0` at
///   `0x800A8AA0`.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `stwu r1,-0x20`; `bl 0x802DCD74` saves `r27..r31` (not
///   modelled); `bl 0x800983C0(this)`; `+0x60 = 0x80314060`, `+0x600 = 0`,
///   `bl 0x80169CD0(+0x604)`, `bl 0x80168D10(+0x644)`,
///   `+0x644 = 0x80303408`, `+0x67C = 0x803395D8`, `+0x680/+0x684 = 0`,
///   `bl 0x8016A5E0(+0x688)`; `+0x6A4 = 0`, `+0x67C = 0x80339518`,
///   `+0x6A8 = 0`, `+0x6AC = 0x803395D8`, `+0x6B0/+0x6B4 = 0`,
///   `bl 0x8016A5E0(+0x6B8)`; `+0x6D4 = 0`, `+0x6AC = 0x80339548`,
///   `bl 0x80169CD0(+0x6D8)`; `bl 0x80168D10(+0x718)`,
///   `+0x718 = 0x80303408`, `+0x750..+0x760 = 0`, `+0x770/+0x780 = 0`,
///   halfwords `+0x790/+0x792 = 0`, `+0x794 = 1`, `bl 0x8008C200(+0x79C)`;
///   `bl 0x802D7AA0(+0x850)`, `+0x850 = 0x80339958`, `+0x964/+0x968 = 0`,
///   bytes `+0x96C/+0x96D = 0`, `+0x970/+0x974 = 0`, `bl 0x802D7AA0(+0x978)`,
///   `+0x978 = 0x80339958`, `+0xA8C/+0xA90 = 0`, bytes `+0xA94/+0xA95 = 0`,
///   `+0xA98/+0xA9C = 0`, `lfs` `1.0` (`0x8042C410`, `r2-0x6C70`) to `+0xACC`,
///   `+0xAD0/+0xAD4 = -1`, `+0xAF0 = 0`, and
///   `bl 0x802DC9A0(+0xAF4, 0x800A8AB0, 0x80025F60, 0x128, 3)`; then copies the
///   three floats at `+0xAC/+0xB0/+0xB4` to `+0x784/+0x788/+0x78C`, stores the
///   `+0xB4` word at `+0x518` (`li r0,5` at `0x800A8A24` is dead: `lfs r0` at
///   `0x800A8A30` overwrites it), `+0xE6C = 0`, and allocates `4` bytes through
///   `0x802B9210`; a non-null result gets `0x80314F98` at `+0x0`, the old
///   `+0x51C` object is released through its vtable slot `+0x8` with `r4 = 1`,
///   and the new pointer is stored at `+0x51C`; the epilogue restores
///   `r27..r31` through `0x802DCDC0` with `r3 = this`.
///
/// # Arguments
/// * `this` - object being constructed (entry `r3`).
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - every store offset, constant address, call target and argument is
/// literal; the float copy order and the vtable slot are literal too, while the
/// child's role is inferred from its four-byte allocation.
pub unsafe fn init_boss_fields_800a88a0(this: u32) -> u32 {
    let base = this as usize;
    let base_view = DEnBoss::at(base);
    platform::call1(0x8009_83C0, this);
    base_view.as_d_en().as_d_actor_multi_state().as_d_actor().as_d_base_actor().as_d_base().set_unk_60(0x8031_4060);
    base_view.set_unk_600(0);
    platform::call1(0x8016_9CD0, this + 0x604);
    platform::call1(0x8016_8D10, this + 0x644);
    base_view.set_unk_644(0x8030_3408);
    base_view.set_unk_67c(0x8032_95D8);
    base_view.set_unk_680(0);
    base_view.set_unk_684(0);
    platform::call1(0x8016_A5E0, this + 0x688);
    base_view.set_unk_6a4(0);
    base_view.set_unk_67c(0x8032_9518);
    base_view.set_unk_6a8(0);
    base_view.set_unk_6ac(0x8032_95D8);
    base_view.set_unk_6b0(0);
    base_view.set_unk_6b4(0);
    platform::call1(0x8016_A5E0, this + 0x6B8);
    base_view.set_unk_6d4(0);
    base_view.set_unk_6ac(0x8032_9548);
    platform::call1(0x8016_9CD0, this + 0x6D8);
    platform::call1(0x8016_8D10, this + 0x718);
    base_view.set_unk_718(0x8030_3408);
    base_view.set_unk_750(0);
    base_view.set_unk_754(0);
    base_view.set_unk_758(0);
    base_view.set_unk_75c(0);
    base_view.set_unk_760(0);
    base_view.set_unk_770(0);
    base_view.set_unk_780(0);
    base_view.set_unk_790(0);
    base_view.set_unk_792(0);
    base_view.set_unk_794(1);
    platform::call1(0x8008_C200, this + 0x79C);
    platform::call1(0x802D_7AA0, this + 0x850);
    base_view.set_unk_850(0x8032_9958);
    base_view.set_unk_964(0);
    base_view.set_unk_968(0);
    base_view.set_unk_96c(0);
    base_view.set_unk_96d(0);
    base_view.set_unk_970(0);
    base_view.set_unk_974(0);
    platform::call1(0x802D_7AA0, this + 0x978);
    base_view.set_unk_978(0x8032_9958);
    base_view.set_unk_a8c(0);
    base_view.set_unk_a90(0);
    base_view.set_unk_a94(0);
    base_view.set_unk_a95(0);
    base_view.set_unk_a98(0);
    base_view.set_unk_a9c(0);
    // `0x8042C410` = SDA2 (`0x80433080`) - 0x6C70, the `1.0f` constant.
    base_view.set_unk_acc(1.0);
    base_view.set_unk_ad0(0xFFFF_FFFF);
    base_view.set_unk_ad4(0xFFFF_FFFF);
    base_view.set_unk_af0(0);
    platform::call5(
        0x802D_C9A0,
        this + 0xAF4,
        0x800A_8AB0,
        0x8002_5F60,
        0x128,
        3,
    );
    let x = base_view.as_d_en().as_d_actor_multi_state().as_d_actor().as_d_base_actor().pos().x();
    let y = base_view.as_d_en().as_d_actor_multi_state().as_d_actor().as_d_base_actor().pos().y();
    let z = base_view.as_d_en().as_d_actor_multi_state().as_d_actor().as_d_base_actor().pos().z();
    base_view.set_unk_e6c(0);
    base_view.set_unk_784(x);
    base_view.set_unk_788(y);
    base_view.set_unk_78c(z);
    base_view.as_d_en().set_unk_518(5);
    let child = platform::call1(0x802B_9210, 4);
    if child != 0 {
        platform::write_u32(child as usize, 0x8031_4F98);
    }
    let old = base_view.as_d_en().unk_51c();
    if old != 0 {
        let vtable = platform::read_u32(old as usize);
        let method = platform::read_u32(vtable as usize + crate::game::vslot::FUMI_CHECK_DTOR);
        platform::call2(method as usize, old, 1);
    }
    base_view.as_d_en().set_unk_51c(child);
    this
}

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B353C`.
/// - Address: `0x800B353C`, extent `4` bytes, the single word `bclr 20,0` at
///   `0x800B353C`; the preceding routine ends with the tail branch
///   `b 0x8010CED0` at `0x800B3538`, and the next routine starts at
///   `0x800B3540` (`cmpi cr0,5,r5,-1`).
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
/// high - the 4-byte body is exactly one `blr`, immediately after an
/// unconditional tail branch and before the next routine.
pub unsafe fn noop_800b353c() {}

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B3700`.
/// - Address: `0x800B3700`, extent `4` bytes, the single word `bclr 20,0` at
///   `0x800B3700`; the preceding routine ends with `bclr 20,0` at
///   `0x800B36FC`, and the next routine starts at `0x800B3704`
///   (`mr r3,r7; mr r4,r9; b 0x801571A0`).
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
/// medium-high - the 4-byte body is exactly one `blr`, between a neighbouring
/// terminator and a tail-call thunk; it is not zero padding.
pub unsafe fn noop_800b3700() {}

// ---------------------------------------------------------------------------
// Lane P114 (deferred2 slice e00): large/oblique starts in 0x800813xx..0x8008ccxx
// ---------------------------------------------------------------------------

/// Destroys the 4x3 embedded objects at `+0x34` and their twelve `+0x2E8`
/// children, then optionally frees the allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80081300`.
/// - Address: `0x80081300`, extent `0xEC` bytes (end `0x800813EC`), ending at
///   the `bclr 20,0` at `0x800813EC`; the word at `0x800812FC` is zero and the
///   preceding routine ends with `bclr` at `0x800812F8`.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred2/e00.tsv`.
/// - Observed: after the compiler `save` helper, stores vtable `0x8030FDFC`
///   at `[this]`; four outer iterations (`+0xC` stride) each run three inner
///   iterations: for `[this+outer*0xC+inner*4+0x34]`, if non-null, calls
///   virtual slot `+0x08` with `r4 = 1` and clears the word; for
///   `[this+outer*0x10+inner*4+0x2E8]`, if non-null, calls virtual slot
///   `+0x1C` and clears the word; then clears `[r13-0x5890]`; when the second
///   argument is positive it tail-calls `0x802B9280(this)`; returns `this`.
///
/// # Arguments
/// * `this` - object owning the two embedded pointer arrays; null is accepted.
/// * `deleting` - the allocation is freed only when this is positive.
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - every stride, slot and call target is literal; the compiler
/// register-save helper (`0x802DCD64`/`0x802DCDB0`) is omitted because the
/// Rust ABI already preserves the registers it saves.
pub unsafe fn destroy_object_80081300(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::write_u32(this as usize, 0x8030_FDFC);
        for outer in 0..4u32 {
            for inner in 0..3u32 {
                let slot = this + outer * 0x0C + inner * 4 + 0x34;
                let object = platform::read_u32(slot as usize);
                if object != 0 {
                    let vtable = platform::read_u32(object as usize) as usize;
                    let destroy = platform::read_u32(vtable + 0x08) as usize;
                    platform::call2(destroy, object, 1);
                    platform::write_u32(slot as usize, 0);
                }
                let child_slot = this + outer * 0x10 + inner * 4 + 0x2E8;
                let child = platform::read_u32(child_slot as usize);
                if child != 0 {
                    let vtable = platform::read_u32(child as usize) as usize;
                    let destroy = platform::read_u32(vtable + 0x1C) as usize;
                    platform::call1(destroy, child);
                    platform::write_u32(child_slot as usize, 0);
                }
            }
        }
        platform::write_u32(0x8042_9DF0, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Reconfigures the render state and draws four stacked sprites for a `+0x14`
/// flag-selected mode.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008B110`.
/// - Address: `0x8008B110`, extent `0x1C8` bytes (end `0x8008B2D8`), ending at
///   the `bclr 20,0` at `0x8008B2D8`; the preceding word is the unconditional
///   tail `bcctr 20,0` at `0x8008B10C`.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred2/e00.tsv`.
/// - Observed: `0x802C17E0(0,1,0)`, `0x802C3000(1)`, `0x802C3020(0)`,
///   `0x801C86C0(4,0,0,7,0)`, `0x801C8EB0(0)`; `inner = [[this+8]+0xC]`;
///   when `this[0x14] == 0` sets `inner[9] = 1`; builds the `r1+0x10` matrix
///   with `0x802C0BA0(inner, r1+0x10)`, `0x801C7130(r1+0x10,0,0)` and
///   `0x801C74C0(r1+0x10,0)`; if the flag is zero runs the GX setup
///   `0x801C8600(0,0,1)`, `0x801C8640(1,0,0,0,0)`, `0x801C82F0(0,15,15,15,2)`,
///   `0x801C8370(0,0,0,0,1,0)`, `0x801C8330(0,7,4,1,7)`,
///   `0x801C83D0(0,0,0,0,1,0)`, `0x801C8430(1,&this[0x10])` and
///   `0x801C8E70(1,3,0)`; always `0x8000EDF0(0,1,this[0xC])`,
///   `0x802D3370(inner)`, `[[this+8]+0xC] = 0`, and with a zero flag the closing
///   `0x801C8600(0,0,0)`/`0x801C8640(1,0,0,0,3)` pair.
///
/// # Arguments
/// * `this` - scene object; `+0x08` holds the display object, `+0x0C` a float,
///   `+0x10` a word passed by address and `+0x14` the mode byte.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - all constants, flags and call targets are literal; the two GX
/// helper groups are transcribed only for their argument registers.
pub unsafe fn draw_captured_texture_screen_8008b110(this: u32) {
    let obj8008b110 = Obj8008b110::at(this as usize);
    platform::call3(0x802C_17E0, 0, 1, 0);
    platform::call1(0x802C_3000, 1);
    platform::call1(0x802C_3020, 0);
    platform::call5(0x801C_86C0, 4, 0, 0, 7, 0);
    platform::call1(0x801C_8EB0, 0);
    let flag = obj8008b110.unk_14();
    let inner = platform::read_u32(obj8008b110.unk_8() as usize + 0xC);
    let inner_view = EGGCpuTexture::at(inner as usize);
    if flag == 0 {
        inner_view.set_unk_9(1);
    }
    let matrix = platform::GuestLocal::at_frame(0x10, [0u32; 12]);
    platform::call2(
        0x802C_0BA0,
        inner,
        matrix.as_mut_ptr() as u32,
    );
    platform::call3(0x801C_7130, matrix.as_mut_ptr() as u32, 0, 0);
    platform::call2(0x801C_74C0, matrix.as_mut_ptr() as u32, 0);
    if flag == 0 {
        platform::call3(0x801C_8600, 0, 0, 1);
        platform::call5(0x801C_8640, 1, 0, 0, 0, 0);
        platform::call5(0x801C_82F0, 0, 15, 15, 15, 2);
        platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
        platform::call5(0x801C_8330, 0, 7, 4, 1, 7);
        platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
        let word = platform::GuestLocal::at_frame(0x08, obj8008b110.unk_10());
        platform::call2(0x801C_8430, 1, word.as_ptr() as u32);
        platform::call3(0x801C_8E70, 1, 3, 0);
    }
    let draw = platform::guest_fn!(0x8000_EDF0, fn(u32, u32, f32));
    draw(0, 1, obj8008b110.unk_c());
    platform::call1(0x802D_3370, inner);
    platform::write_u32(
        obj8008b110.unk_8() as usize + 0xC,
        0,
    );
    if flag == 0 {
        platform::call3(0x801C_8600, 0, 0, 0);
        platform::call5(0x801C_8640, 1, 0, 0, 0, 3);
    }
}

/// Draws four `2000.0`-deep textured quads from the `r13-0x5840` screen data.
///
/// The quads show the texture of the capture object at `+0x08`, each moved by
/// `1.5` (right, left, up or down: the `r2-0x70B4` float against `0.0`), and
/// the result is then captured again with `0x8008A380`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008B2F0`.
/// - Address: `0x8008B2F0`, extent `0x200` bytes (end `0x8008B4EC`), ending at
///   the `bclr 20,0` at `0x8008B4EC`; the word at `0x8008B2EC` is zero and the
///   preceding routine ends with the tail `b 0x8008B030` at `0x8008B2E8`.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred2/e00.tsv`.
/// - Observed: `0x801C8E40(1)`, `0x802C17E0(0,1,0)`, `0x802C3000(1)`,
///   `0x801C86C0(4,0,0,7,0)`, `0x801C8EB0(0)`; `inner = [[this+8]+0xC]`,
///   `inner[9] = 1`; builds the `r1+0x38` matrix with `0x802C0BA0` and applies
///   `0x801C7130(...,1,1)`/`0x801C74C0(...,0)`; then the GX setup
///   `0x801C82F0(0,15,15,15,8)`, `0x801C8370(0,0,0,0,1,0)`,
///   `0x801C8330(0,7,7,7,4)`, `0x801C83D0(0,0,0,0,1,0)`,
///   `0x801C8E70(1,3,0)` and `0x801C8DC0(1,1,1,0)`; initialises the
///   `r13-0x5840` block (`+8`/`+0xC` to `1.0`, flag byte to `1`) when its flag
///   is zero; four times builds `{r13-0x5848, r13-0x5844}` at `r1+8` and the
///   pair from the `r1+0x18` table at `r1+0x10`, then calls
///   `0x8000EEB0(0,1,r1+0x10,r1+8,2000.0)`; `0x802D3370(inner)`;
///   `0x8008A380([this+8],0,1)`; `0x801C8E40(0)`.
///
/// # Arguments
/// * `this` - scene object; `+0x08` holds the display object.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every constant, offset and call target is literal; the `r13`
/// block's fields are only known through these accesses.
pub unsafe fn draw_captured_texture_four_quads_8008b2f0(this: u32) {
    let obj8008b2f0 = Obj8008b2f0::at(this as usize);
    platform::call1(0x801C_8E40, 1);
    platform::call3(0x802C_17E0, 0, 1, 0);
    platform::call1(0x802C_3000, 1);
    platform::call5(0x801C_86C0, 4, 0, 0, 7, 0);
    platform::call1(0x801C_8EB0, 0);
    let inner = platform::read_u32(obj8008b2f0.unk_8() as usize + 0xC);
    let inner_view = EGGCpuTexture::at(inner as usize);
    inner_view.set_unk_9(1);
    let matrix = platform::GuestLocal::at_frame(0x38, [0u32; 12]);
    platform::call2(
        0x802C_0BA0,
        inner,
        matrix.as_mut_ptr() as u32,
    );
    platform::call3(0x801C_7130, matrix.as_mut_ptr() as u32, 1, 1);
    platform::call2(0x801C_74C0, matrix.as_mut_ptr() as u32, 0);
    platform::call5(0x801C_82F0, 0, 15, 15, 15, 8);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 7, 7, 4);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call3(0x801C_8E70, 1, 3, 0);
    platform::call4(0x801C_8DC0, 1, 1, 1, 0);
    if platform::read_u8(0x8042_9E30) == 0 {
        platform::write_f32(0x8042_9E38, 1.0);
        platform::write_f32(0x8042_9E3C, 1.0);
        platform::write_u8(0x8042_9E30, 1);
    }
    let mut vectors = platform::GuestLocal::at_frame(0x18, [0f32; 8]);
    vectors[0] = 1.5;
    vectors[1] = 0.0;
    vectors[2] = -1.5;
    vectors[3] = 0.0;
    vectors[4] = 0.0;
    vectors[5] = -1.5;
    vectors[6] = 0.0;
    vectors[7] = 1.5;
    let mut out = platform::GuestLocal::at_frame(0x08, [0u32; 4]);
    for i in 0..4usize {
        out[0] = platform::read_u32(0x8042_9E38);
        out[1] = platform::read_u32(0x8042_9E3C);
        out[2] = vectors[i * 2].to_bits();
        out[3] = vectors[i * 2 + 1].to_bits();
        let draw = platform::guest_fn!(0x8000_EEB0, fn(u32, u32, u32, u32, f32));
        draw(
            0,
            1,
            out.elem_ptr(2) as u32,
            out.elem_ptr(0) as u32,
            2000.0,
        );
    }
    platform::call1(0x802D_3370, inner);
    platform::call3(0x8008_A380, obj8008b2f0.unk_8(), 0, 1);
    platform::call1(0x801C_8E40, 0);
}

/// Extends a 2-D segment between two objects by the `r13` block's pad and
/// reports whether either segment hits.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008CC50`.
/// - Address: `0x8008CC50`, extent `0x148` bytes (end `0x8008CD94`), ending at
///   the `bclr 20,0` at `0x8008CD94`; the word at `0x8008CC4C` is zero and the
///   preceding routine ends with `bclr` at `0x8008CC48`.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred2/e00.tsv`.
/// - Observed: for each argument, `0x8008C510` gives a height and
///   `0x8008C570` feeds `0x80101AA0(z)` (both return `f1`); the pairs
///   `{y_a,height_a}` at `r1+0x20` and `{y_b,height_b}` at `r1+0x18` go to
///   `0x8008CA50(a,b,r1+0x20,r1+0x18)`; a non-zero result returns `1`;
///   otherwise, with `f1 = y_a` and `f0 = y_b`, `y_b >= y_a` adds
///   `[[r13-0x58B0]+0x8FEA0]` to `y_b`, else to `y_a`; the adjusted pairs go
///   through a second `0x8008CA50(a,b,r1+0x10,r1+8)` and return `1` on a hit,
///   else `0`.
///
/// # Arguments
/// * `a` - first object (`r3`) passed to both hit tests.
/// * `b` - second object (`r4`) passed to both hit tests.
///
/// # Returns
/// `1` if either segment test hits, else `0`.
///
/// # Confidence
/// medium - all calls, offsets and the `fadds` pad are literal; the object
/// fields behind `0x8008C510`/`0x8008C570` are not named.
pub unsafe fn test_overlap_with_pad_8008cc50(a: u32, b: u32) -> u32 {
    let height_of = platform::guest_fn!(0x8008_C510, fn(u32) -> f32);
    let offset_of = platform::guest_fn!(0x8008_C570, fn(u32) -> f32);
    let centre_of = platform::guest_fn!(0x8010_1AA0, fn(f32) -> f32);
    let height_a = height_of(a);
    let y_a = centre_of(offset_of(a));
    let height_b = height_of(b);
    let y_b = centre_of(offset_of(b));
    let p = platform::GuestLocal::at_frame(0x20, [y_a, height_a]);
    let q = platform::GuestLocal::at_frame(0x18, [y_b, height_b]);
    let hit = platform::call4(
        0x8008_CA50,
        a,
        b,
        p.as_mut_ptr() as u32,
        q.as_mut_ptr() as u32,
    );
    if hit != 0 {
        return 1;
    }
    let mut adj = platform::GuestLocal::at_frame(0x28, [y_b, height_b, y_a, height_a]);
    let table = platform::read_u32(0x8042_9DD0) as usize;
    let table_view = Obj8008cc50::at(table);
    let pad = table_view.unk_8fea0();
    if adj[2] >= adj[0] {
        adj[0] = platform::fadds(f64::from(adj[0]), f64::from(pad));
    } else {
        adj[2] = platform::fadds(f64::from(adj[2]), f64::from(pad));
    }
    let v5 = platform::GuestLocal::at_frame(0x10, [adj[2], adj[3]]);
    let v6 = platform::GuestLocal::at_frame(0x08, [adj[0], adj[1]]);
    let hit = platform::call4(
        0x8008_CA50,
        a,
        b,
        v5.as_mut_ptr() as u32,
        v6.as_mut_ptr() as u32,
    );
    if hit != 0 {
        1
    } else {
        0
    }
}

// ===========================================================================
// Lane P113 (residual sweep) - three starts at `0x8009EE30`, `0x800B32E0`
// and `0x800B43D0`
// ===========================================================================
//
// Re-read from the refreshed `work/phase15/candidates.tsv` /
// `unreferenced.tsv` after filtering the ledger, every `fn_<addr>` under `src/`
// and every staged `# Original (untabled)` address. Each word 0 is
// `9421xxxx` and the preceding word is zero or `bclr 20,0`. `0x80081300` had
// been staged by another lane by the time this edit landed, so it is not
// repeated here.

/// Updates one actor's colour/scale slot from its `+0x38F` selector, its
/// `+0x130` index and the `+0xB64` child list.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8009EE30`; reached from the
///   data word at `0x80313380`.
/// - Address: `0x8009EE30`, extent 352 bytes, ending at the `bclr 20,0` at
///   `0x8009EF88`; the next routine starts at `0x8009EF90`.
/// - Table: word at `0x80313380` (single pointer site), role unknown.
/// - Observed: `stwu r1,-0x20`; save `r31`/`r30`; `r30 = this`;
///   `call 0x8005F900(sign_extend(*(this+0x38D)))`; return unless
///   `*(this+0x12C) & 1`; index `*(this+0x130)` is stored at `+0x348` and
///   picks a signed halfword from `0x8043C1A4` into `+0x102`; `0x800963B0`
///   either dispatches `0x8009EC30(this, slot)` or applies a signed-byte
///   delta from `0x8043C1A0` to `+0xAC`, then virtual `+0x6C` on the slot
///   stores `+0x38D`, and `+0x12C & 2` selects virtual `+0x280`/`+0x284` or
///   adds the `+0xB0` delta and calls virtual `+0x288`.
///
/// # Arguments
/// * `this` - actor base (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every offset, mask, call and vtable slot is literal; the colour
/// and scale roles are inferred from the byte/float slots.
pub unsafe fn update_released_carried_enemy_8009ee30(this: u32) {
    let d_enemy_carry = DEnemyCarry::at(this as usize);
    let player = platform::call1(
        0x8005_F900,
        (d_enemy_carry.player_slot() as i8) as i32 as u32,
    );
    let player_view = DAcPy::at(player as usize);
    if d_enemy_carry.unk_12c() & 1 == 0 {
        return;
    }
    let selector = d_enemy_carry.unk_130() as u32;
    d_enemy_carry.set_unk_348(selector as u8);
    let half = platform::read_u16((0x8042_C1A4 + selector * 2) as usize) as i16;
    d_enemy_carry.set_unk_102(half as u16);
    if platform::call1(0x8009_63B0, this) != 0 {
        platform::call2(0x8009_EC30, this, player);
        return;
    }
    let selected = d_enemy_carry.unk_348() as u32;
    if d_enemy_carry.unk_274() & (0x15u32 << selected) == 0 {
        let delta = (platform::read_u8((0x8042_C1A0 + selected) as usize) as i8) as f32;
        let scale = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x6DC0);
        let current = d_enemy_carry.unk_ac();
        d_enemy_carry.set_unk_ac(current + scale * delta);
    }
    let player_vtable = player_view.as_da_pl_base().unk_60() as usize;
    // The `+0x284` and `+0x288` calls do not reload `r4`: each passes the `r4`
    // the previous call left behind, so those calls return `(r3 << 32) | r4`.
    let get_plr_no = crate::platform::guest_fn!(
        platform::read_u32(player_vtable + crate::game::vslot::D_ACTOR_GET_PLR_NO),
        fn(u32) -> u64
    );
    let returned = get_plr_no(player);
    let selected = (returned >> 32) as u32;
    let left_r4 = returned as u32;
    d_enemy_carry.set_player_slot(platform::read_u8(selected as usize));
    if d_enemy_carry.unk_12c() & 2 != 0 {
        let vtable = d_enemy_carry.unk_60() as usize;
        let set_throw_speed = crate::platform::guest_fn!(
            platform::read_u32(vtable + crate::game::vslot::D_ENEMY_CARRY_SET_THROW_SPEED),
            fn(u32, u32) -> u64
        );
        let left_r4 = set_throw_speed(this, player) as u32;
        let vtable = d_enemy_carry.unk_60() as usize;
        platform::call2(
            platform::read_u32(vtable + crate::game::vslot::D_ENEMY_CARRY_CLEAR_524_AND_CHANGE_STATE) as usize,
            this,
            left_r4,
        );
    } else {
        let bump = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x6DBC);
        d_enemy_carry.set_unk_b0(d_enemy_carry.unk_b0() + bump);
        let vtable = d_enemy_carry.unk_60() as usize;
        platform::call2(
            platform::read_u32(vtable + crate::game::vslot::D_ENEMY_CARRY_SET_524_AND_CHANGE_STATE) as usize,
            this,
            left_r4,
        );
    }
}

/// Rescales two unsigned halfwords from the `SDA1-0x5200` table and writes
/// `this + 0..+8`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B32E0`.
/// - Address: `0x800B32E0`, extent 224 bytes, ending at the `bclr 20,0` at
///   `0x800B33C0`; two zero words follow and the next routine starts at
///   `0x800B33D0`.
/// - Table: none - found by `work/phase15/scan-text.mjs` as an unreferenced
///   `.text` start.
/// - Observed: `stwu r1,-0x40`; save `r31`/`r30`; `r31 = source`, `r30 = this`;
///   `r5 = *(SDA1-0x5200)`, `r5 = *r5`; `f31/f30 = (u16 at +6 / +4)` through
///   the `4330` bias; `call 0x800B54B0`, and when its low byte is `1` the `+4`
///   value is multiplied by `SDA1-0x6F30`; then `scale = SDA2-0x6B08`,
///   `rate = SDA2-0x6AF8`, `+8 = source[2]`, `+4 = scale*f31 + source[1]`,
///   `+0 = scale*f30 - ((scale*f30 - (scale*f30+source[0])) * f30/rate)`.
///
/// # Arguments
/// * `this` - destination object (`r3`).
/// * `source` - three-float source record (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - all arithmetic, constants and stores are literal; the halfword
/// pair's meaning is inferred from the `4330` conversion.
pub unsafe fn map_position_to_screen_coords_800b32e0(this: u32, source: u32) {
    let source_view = Obj800b32e0::at(source as usize);
    let obj800b32e0_this = Obj800b32e0This::at(this as usize);
    let table = platform::read_u32(crate::boot::entry::SDA1_BASE - 0x5200);
    let object = platform::read_u32(table as usize);
    let object_view = Obj800b32e0Object::at(object as usize);
    let high = object_view.unk_6() as f32;
    let low = object_view.unk_4() as f32;
    let probe = crate::platform::guest_fn!(0x800B_54B0usize, fn() -> u32);
    let scaled_low = if probe() & 0xFF == 1 {
        low * platform::read_f32(crate::boot::entry::SDA1_BASE - 0x6F30)
    } else {
        low
    };
    let scale = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x6B08);
    let rate = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x6AF8);
    let s0 = source_view.unk_0();
    let s1 = source_view.unk_4();
    let s2 = source_view.unk_8();
    obj800b32e0_this.set_unk_8(s2);
    let lower = scale * scaled_low;
    let upper = scale * high;
    let sum = lower + s0;
    obj800b32e0_this.set_unk_4(upper + s1);
    let tail = lower - sum;
    obj800b32e0_this.set_unk_0(lower - tail * (scaled_low / rate));
}

/// Registers this object in two `SDA1` lists, then walks the `+0x10` handle's
/// list and applies/discards each entry.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B43D0`.
/// - Address: `0x800B43D0`, extent 252 bytes, ending at the `bclr 20,0` at
///   `0x800B44C8`; the next routine starts at `0x800B44D0`.
/// - Table: none - found by `work/phase15/scan-text.mjs` as an unreferenced
///   `.text` start.
/// - Observed: `stwu r1,-0x60`; save `r27`..`r31`; `r27 = this`, `r28 = r4`;
///   `0x80168400(this)` is kept at `r1+0x10`; `0x80164C50` runs twice with
///   `SDA1-0x7B38` / `SDA1-0x7B30`; a loop on `0x8023B8C0(r1+0x10)` visits
///   `this+4` with virtual slot `+0x08` (marker `0x80308FF0`), builds
///   `0x8025C660(r1+0x14, accepted ? entry : 0, index)`, and when
///   `0x8025C510(r1+0x14, 0)` is non-zero calls `0x8023D120(r1+0x0C, 3)`.
///
/// # Arguments
/// * `this` - object with the `+0x04` list head (`r3`).
/// * `arg4` - second word forwarded to both `0x80164C50` calls (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the two list registrations, the iterator and the three callees
/// are literal; what the entries represent is inferred.
pub unsafe fn apply_light_maps_to_model_800b43d0(this: u32, arg4: u32) {
    let m3d_bmdl = M3dBmdl::at(this as usize);
    let handle = platform::call1(0x8016_8400, this);
    platform::call3(
        0x8016_4C50,
        (crate::boot::entry::SDA1_BASE - 0x7B38) as u32,
        this,
        arg4,
    );
    platform::call3(
        0x8016_4C50,
        (crate::boot::entry::SDA1_BASE - 0x7B30) as u32,
        this,
        arg4,
    );

    let mut iterator = platform::GuestLocal::at_frame(0x10, handle);
    let marker = 0x802F_8FF0u32;
    let mut index = 0u32;
    loop {
        let count = platform::call1(
            0x8023_B8C0,
            iterator.as_mut_ptr() as u32,
        );
        if index >= count {
            break;
        }
        let entry = m3d_bmdl.unk_4();
        let mut accepted = 0u32;
        if entry != 0 {
            let mut slot = platform::GuestLocal::at_frame(0x08, marker);
            let vtable = platform::read_u32(entry as usize) as usize;
            if platform::call2(
                platform::read_u32(vtable + 8) as usize,
                entry,
                slot.as_mut_ptr() as u32,
            ) != 0
            {
                accepted = 1;
            }
        }
        let mut value = platform::GuestLocal::at_frame(0x14, 0u32);
        let argument = if accepted != 0 { entry } else { 0 };
        platform::call3(
            0x8025_C660,
            value.as_mut_ptr() as u32,
            argument,
            index,
        );
        let found = platform::call2(
            0x8025_C510,
            value.as_mut_ptr() as u32,
            0,
        );
        if found != 0 {
            let stored = platform::GuestLocal::at_frame(0x0C, found);
            platform::call2(0x8023_D120, stored.as_ptr() as u32, 3);
        }
        index += 1;
    }
}

/// Builds two three-float points around `this + 0xAC`, offsets one by a signed
/// byte, and forwards both to `0x80075FD0` and the `+0xAF0` manager.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800AAF80`.
/// - Address: `0x800AAF80`, extent 324 bytes, ending at the `bclr 20,0` at
///   `0x800AB0B8`; the next routine starts at `0x800AB0C0`.
/// - Table: none - found by `work/phase15/scan-text.mjs` as an unreferenced
///   `.text` start.
/// - Observed: `stwu r1,-0x50`; save `r31`/`r30`; `r30 = this`;
///   `*(*(this+0xAF0)+0x44) == 0` returns; `r31 = *(this+0xE8) <
///   SDA2-0x6C0C` via `fcmpo`/`cror 2,1,2`/`cntlzw`; `0x80073070(this+0x1EC,
///   r1+0x2C, 0)` fills two floats; the `+0x20` point is `[+0xAC, +0xB0+lift,
///   +0xB4]`; the `+0x14` point is `[+0xAC + (SDA2-0x6C64)*signed(+0x348),
///   +0xB0+lift, +0xB4]`; `0x80075FD0(&+0x20, &+0x14, &+0x08, *(this+0x38F), 1,
///   0)`; the `+0x08` float replaces the first word, `+0x20+8 =
///   SDA2-0x6C44`, a three-halfword record gets `0`, the `i16` at
///   `SDA2-0x6C38 + r31*2`, `0`, and `0x8016C890(manager, 0, &+0x20,
///   &record, 0)` is called.
///
/// # Arguments
/// * `this` - actor base (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every offset, constant, call and mask is literal; the point-pair
/// role is inferred from the two-vector calls.
pub unsafe fn spawn_effect_at_wall_check_hit_800aaf80(this: u32) {
    let obj800aaf80 = Obj800aaf80::at(this as usize);
    let owner = obj800aaf80.owner();
    let owner_view = Obj800aaf80Owner::at(owner as usize);
    if owner_view.unk_44() == 0 {
        return;
    }
    let below = (!(obj800aaf80.unk_e8()
        >= platform::read_f32(crate::boot::entry::SDA2_BASE - 0x6C6C))) as u32;
    let scale = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x6C64);

    let lifted = platform::GuestLocal::at_frame(0x2C, [0u32; 2]);
    platform::call3(
        0x8007_3070,
        this.wrapping_add(0x1EC),
        lifted.as_ptr() as u32,
        0,
    );
    let lift = platform::read_f32(lifted.as_ptr() as usize + 4);

    let near = platform::GuestLocal::at_frame(0x20, [0u32; 3]);
    platform::write_f32(
        near.as_ptr() as usize,
        obj800aaf80.unk_ac(),
    );
    platform::write_f32(
        near.as_ptr() as usize + 4,
        obj800aaf80.unk_b0() + lift,
    );
    platform::write_f32(
        near.as_ptr() as usize + 8,
        obj800aaf80.unk_b4(),
    );

    let far = platform::GuestLocal::at_frame(0x14, [0u32; 3]);
    let signed = platform::read_u8(0x8042_C1A0 + obj800aaf80.unk_348() as usize) as i8 as f32;
    platform::write_f32(
        far.as_ptr() as usize,
        obj800aaf80.unk_ac() + scale * signed,
    );
    platform::write_f32(
        far.as_ptr() as usize + 4,
        obj800aaf80.unk_b0() + lift,
    );
    platform::write_f32(
        far.as_ptr() as usize + 8,
        obj800aaf80.unk_b4(),
    );

    let out = platform::GuestLocal::at_frame(0x08, 0u32);
    platform::call6(
        0x8007_5FD0,
        near.as_ptr() as u32,
        far.as_ptr() as u32,
        out.as_ptr() as u32,
        obj800aaf80.unk_38f() as u32,
        1,
        0,
    );

    let tail = platform::GuestLocal::at_frame(0x0C, [0u16; 3]);
    platform::write_f32(
        near.as_ptr() as usize,
        platform::read_f32(out.as_ptr() as usize),
    );
    platform::write_f32(
        near.as_ptr() as usize + 8,
        platform::read_f32(crate::boot::entry::SDA2_BASE - 0x6C44),
    );
    let table = crate::boot::entry::SDA2_BASE - 0x6C38;
    let entry = Obj800aaf80Table::at(table).unk_0_by_2(below as usize) as i16;
    platform::write_u16(tail.as_ptr() as usize, 0);
    platform::write_u16(tail.as_ptr() as usize + 2, entry as u16);
    platform::write_u16(tail.as_ptr() as usize + 4, 0);
    let manager = platform::read_u32(
        obj800aaf80.owner() as usize + 0x44,
    );
    platform::call5(
        0x8016_C890,
        manager,
        0,
        near.as_ptr() as u32,
        tail.as_ptr() as u32,
        0,
    );
}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P115 - deferred2 starts of `work/phase15/deferred2/e01.tsv`
//
// Two of the twenty deferred starts in this band were settled here; the rest
// are large float/vector state machines or stack-ABI bodies, listed with
// reasons in `work/phase15/lane-P115.md`.
// ---------------------------------------------------------------------------

/// Finds a free slot from a distance-scaled index and writes its 80-unit
/// position into the caller's float.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800A79A0`.
/// - Address: `0x800A79A0`, extent `576` bytes, ending at the `bclr 20,0` at
///   `0x800A7BE0`; three zero words follow and the next routine starts at
///   `0x800A7BF0`.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/deferred2/e01.tsv` as an unreferenced `.text` start.
/// - Observed: `stwu r1,-0x40`; `*out = 0.0f`; the 32 words at
///   `this+0..this+0x7C` are scanned for the first zero; the margin is
///   `16.0f + *(*(r13-0x58B0)+0x8FE70)`, `start = trunc((f1-margin)/80.0f)`;
///   `0x800A78D0(this, i, r5)` is tried from `start` down to `0`, then from
///   `start+1` up to `31`; on a hit `*out = margin + 80.0f*slot`,
///   `*(this+slot*4+0x80) = slot`, `*(this+slot*4) = r5+1`; returns the slot
///   index or `-1`.
///
/// # Arguments
/// * `this` - 32-word slot table with its parallel `+0x80` array (`r3`).
/// * `out` - single-float output receiving the chosen slot's position (`r4`).
/// * `seed` - word stored plus one in the chosen slot (`r5`).
/// * `distance` - input distance used to pick the starting slot (`f1`).
///
/// # Returns
/// The chosen slot (`0..31`), or `0xFFFFFFFF` when all 32 slots are busy.
///
/// # Confidence
/// medium - the scan, both search directions, the predicate call and every
/// store are literal; the margin's role is inferred from the arithmetic.
pub unsafe fn claim_free_slot_800a79a0(this: u32, out: u32, seed: u32, distance: f32) -> u32 {
    let holder = platform::read_u32(crate::boot::entry::SDA1_BASE - 0x58B0);
    let holder_view = Obj800a79a0::at(holder as usize);
    let margin = platform::fadds(
        16.0f32 as f64,
        holder_view.unk_8fe70() as f64,
    );
    platform::write_f32(out as usize, 0.0);

    let mut slot = 0xFFFF_FFFFu32;
    let mut index = 0u32;
    while index < 32 {
        if Obj800a79a0This::at(this as usize).unk_0_by_4((index as usize)) == 0 {
            slot = index;
            break;
        }
        index += 1;
    }
    if slot == 0xFFFF_FFFF {
        return slot;
    }

    // `fctiwz`: out-of-range values saturate like `as`, but NaN gives
    // `0x80000000`, not `0`.
    let quotient = platform::fsubs(distance as f64, margin as f64) / 80.0;
    let start = if quotient.is_nan() { i32::MIN } else { quotient as i32 };
    let mut cursor = start;
    let mut chosen = -1i32;
    while cursor >= 0 {
        if platform::call3(0x800A_78D0, this, cursor as u32, seed) != 0 {
            chosen = cursor;
            break;
        }
        cursor -= 1;
    }
    if chosen == -1 {
        cursor = start.wrapping_add(1);
        while cursor < 32 {
            if platform::call3(0x800A_78D0, this, cursor as u32, seed) != 0 {
                chosen = cursor;
                break;
            }
            cursor += 1;
        }
        if chosen == -1 {
            return 0xFFFF_FFFF;
        }
    }

    let position = platform::fadds(
        margin as f64,
        // The `xoris`/`fsubs` conversion rounds the index to single first.
        platform::fmuls(80.0, chosen as f32 as f64) as f64,
    );
    platform::write_f32(out as usize, position);
    Obj800a79a0This::at(this as usize).set_unk_80_by_4((slot as usize), chosen as u32);
    Obj800a79a0This::at(this as usize).set_unk_0_by_4((slot as usize), seed.wrapping_add(1));
    slot
}

/// Places a chain of child nodes along the direction derived from `this+0x24`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B9E40`.
/// - Address: `0x800B9E40`, extent `380` bytes, ending at the `bclr 20,0` at
///   `0x800B9FBC`; the next routine starts at `0x800B9FC0`.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/deferred2/e01.tsv` as an unreferenced `.text` start.
/// - Observed: `stwu r1,-0x70`; the three-float frame at `r1+0x38` is set to
///   `(*(+0x62C)-*(+0x638), *(0x630)-*(0x63C), *(+0x664)-*(+0x664))` and
///   normalised by `0x80170980`; each component is multiplied by `0x8042C6C8`
///   (`6.0f`); starting from `(*(+0x638), *(+0x63C), *(+0x664))` the loop runs
///   while `index < *(this+0x1C)` (re-read, signed) over the `+0x20` list,
///   writes the previous `(x,y,z)` and `(x+dx,y+dy,z+dz)` at
///   `child+0x68..+0x7C`, calls `0x800BAE60(child, *(this+0x24))` and
///   advances the position and the child to its `+0x88` word.
///
/// # Arguments
/// * `this` - parent object with the counts, child list and orientation
///   record (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every offset, call and store is literal.
pub unsafe fn place_chain_pieces_800b9e40(this: u32) {
    let obj800b9e40 = Obj800b9e40::at(this as usize);
    let obj = obj800b9e40.unk_24();
    let obj_view = Obj800b9e40Obj::at(obj as usize);
    let vx = platform::fsubs(
        obj_view.unk_62c() as f64,
        obj_view.unk_638() as f64,
    );
    let vy = platform::fsubs(
        obj_view.unk_630() as f64,
        obj_view.unk_63c() as f64,
    );
    // `fsubs f7,f2,f2` on `+0x664`: `0.0` unless that single is Inf/NaN.
    let start_z = platform::read_f32(obj as usize + 0x664);
    let vz = platform::fsubs(start_z as f64, start_z as f64);
    let direction = platform::GuestLocal::at_frame(0x38, [0u32; 3]);
    platform::write_f32(direction.elem_ptr(0) as usize, vx);
    platform::write_f32(direction.elem_ptr(1) as usize, vy);
    platform::write_f32(direction.elem_ptr(2) as usize, vz);
    platform::call1(0x8017_0980, direction.as_mut_ptr() as u32);

    let scale = platform::read_f32(0x8042_C6C8);
    let nx = platform::fmuls(
        platform::read_f32(direction.elem_ptr(0) as usize) as f64,
        scale as f64,
    );
    let ny = platform::fmuls(
        platform::read_f32(direction.elem_ptr(1) as usize) as f64,
        scale as f64,
    );
    let nz = platform::fmuls(
        platform::read_f32(direction.elem_ptr(2) as usize) as f64,
        scale as f64,
    );

    // The walk starts at `(+0x638, +0x63C, +0x664)`, read before the
    // `0x80170980` call.
    let mut px = obj_view.unk_638();
    let mut py = obj_view.unk_63c();
    let mut pz = start_z;

    let mut child = obj800b9e40.unk_20();
    let place = platform::guest_fn!(0x800B_AE60, fn(u32, u32));
    let mut index = 0i32;
    // `lwz r0,0x1C(r29)` / `cmpw` is re-read every pass.
    while index < obj800b9e40.unk_1c() as i32 {
        let next_x = platform::fadds(px as f64, nx as f64);
        let next_y = platform::fadds(py as f64, ny as f64);
        let next_z = platform::fadds(pz as f64, nz as f64);
        DIggyWanKusariPiece::at(child as usize).set_start_x(px);
        DIggyWanKusariPiece::at(child as usize).set_start_y(py);
        DIggyWanKusariPiece::at(child as usize).set_start_z(pz);
        DIggyWanKusariPiece::at(child as usize).set_end_x(next_x);
        DIggyWanKusariPiece::at(child as usize).set_end_y(next_y);
        DIggyWanKusariPiece::at(child as usize).set_end_z(next_z);
        // `r4` is the `+0x24` word itself (`lwz r4,0x24(r29)`); the callee
        // reads only `r3`.
        place(child, obj800b9e40.unk_24());
        px = next_x;
        py = next_y;
        pz = next_z;
        child = DIggyWanKusariPiece::at(child as usize).next_piece();
        index += 1;
    }
}

// ===========================================================================
// Lane P118 (deferred3 slice `g00`) - three range/jump-table dispatchers in
// `0x800861d0..0x80086a5c`
// ===========================================================================
//
// `work/phase15/deferred3/g00.tsv` lists these three starts plus `0x800B2F0`
// (already staged by an earlier lane) and the large `0x80086370` body. The
// jump table and the halfword id lists were read from `main.dol`.

/// Maps the `0x80085E40` code through the `0x80310778` table and applies the
/// matching six- or four-entry actor id list.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800861D0`.
/// - Address: `0x800861D0`, extent `404` bytes, ending at the `bclr 20,0` at
///   `0x80086360`; the word at `0x800861CC` is zero.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred3/g00.tsv`; the body itself indexes the 78-word
///   switch table at `0x80310778`.
/// - Observed: `stwu r1,-0x20`; `mflr`; `r28 = this`, `r29 = r4`, `r30 = r5`;
///   `0x80085E80(this, r4, r5)`, `0x80085FF0(this, r4, r5)`,
///   `0x80085E40(this, r4, r5)`; `index = (result & 0xFFFF) - 0x19C`; only
///   `index <= 0x4D` dispatches through `*(0x80310778 + index*4)`; the nine
///   non-default targets `0x8008624C/6268/6284/62A0/62BC/62D8/62F4/6310/632C`
///   call `0x80086FE0`/`0x80086EC0`/`0x80086D10` with `(this, r4, list, count,
///   r5)` and lists at `0x804279B8/79C0/79C8/79D0/79D8/79E0` (four halfwords)
///   or `0x8031046C/0478/0484` (six halfwords); `0x80086344` is the default.
///
/// # Arguments
/// * `this` - actor/scene object (`r3`).
/// * `arg4` - second argument, forwarded to every call (`r4`).
/// * `arg5` - fifth argument, forwarded to every call (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the table lookup, index bound, nine handlers and their list
/// addresses are literal; the meaning of the ids is inferred from the callee.
pub unsafe fn randomise_tile_by_code_table_800861d0(this: u32, arg4: u32, arg5: u32) {
    platform::call3(0x8008_5E80, this, arg4, arg5);
    platform::call3(0x8008_5FF0, this, arg4, arg5);
    let code = platform::call3(0x8008_5E40, this, arg4, arg5) & 0xFFFF;
    let index = code.wrapping_sub(0x19C);
    if index > 0x4D {
        return;
    }
    match platform::read_u32(0x8031_0778usize.wrapping_add(index as usize * 4)) {
        0x8008_624C => {
            platform::call5(0x8008_6FE0, this, arg4, 0x8042_79B8, 4, arg5);
        }
        0x8008_6268 => {
            platform::call5(0x8008_6FE0, this, arg4, 0x8042_79C0, 4, arg5);
        }
        0x8008_6284 => {
            platform::call5(0x8008_6FE0, this, arg4, 0x8042_79C8, 4, arg5);
        }
        0x8008_62A0 => {
            platform::call5(0x8008_6FE0, this, arg4, 0x8042_79D0, 4, arg5);
        }
        0x8008_62BC => {
            platform::call5(0x8008_6EC0, this, arg4, 0x8031_046C, 6, arg5);
        }
        0x8008_62D8 => {
            platform::call5(0x8008_6D10, this, arg4, 0x8031_0478, 6, arg5);
        }
        0x8008_62F4 => {
            platform::call5(0x8008_6EC0, this, arg4, 0x8031_0484, 6, arg5);
        }
        0x8008_6310 => {
            platform::call5(0x8008_6FE0, this, arg4, 0x8042_79D8, 4, arg5);
        }
        0x8008_632C => {
            platform::call5(0x8008_6FE0, this, arg4, 0x8042_79E0, 4, arg5);
        }
        _ => {}
    }
}

/// Applies one of six halfword id lists selected by the `0x80085E40` code.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80086760`.
/// - Address: `0x80086760`, extent `376` bytes, ending at the `bclr 20,0` at
///   `0x800868D4`; the word at `0x8008675C` is zero.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred3/g00.tsv`.
/// - Observed: `stwu r1,-0x20`; `mflr`; `r28 = this`, `r29 = r4`, `r30 = r5`,
///   `r31 = 0x8030FE60`; `code = 0x80085E40(this, r4, r5) & 0xFFFF`; the
///   nested `cmpli` tree sends `0x14E/0x15E/0x16E/0x17E` to `0x80086FE0`
///   with `0x804279E8` (four halfwords), `0x14F..0x15D/0x15F/0x16F/0x17F` to
///   `0x80086FE0` with `0x804279F0`, `0x10A..0x10F` to `0x80086EC0` with
///   `0x80310490`, `0x11A..0x11F` to `0x80086D10` with `0x8031049C` and
///   `0x12A..0x12F` to `0x80086EC0` with `0x803104A8`; every call receives
///   `(this, r4, list, count, r5)` with six halfwords for the `0x8031` lists.
///
/// # Arguments
/// * `this` - actor/scene object (`r3`).
/// * `arg4` - second argument (`r4`).
/// * `arg5` - fifth argument (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every code boundary, list address and call target is literal; the
/// id-list roles are inferred from the callee shape.
pub unsafe fn randomise_tile_by_code_ranges_a_80086760(this: u32, arg4: u32, arg5: u32) {
    let code = platform::call3(0x8008_5E40, this, arg4, arg5) & 0xFFFF;
    if matches!(code, 0x14E | 0x15E | 0x16E | 0x17E) {
        platform::call5(0x8008_6FE0, this, arg4, 0x8042_79E8, 4, arg5);
    } else if (0x14F..=0x15D).contains(&code)
        || matches!(code, 0x15F | 0x16F | 0x17F)
    {
        platform::call5(0x8008_6FE0, this, arg4, 0x8042_79F0, 4, arg5);
    } else if (0x10A..=0x10F).contains(&code) {
        platform::call5(0x8008_6EC0, this, arg4, 0x8031_0490, 6, arg5);
    } else if (0x11A..=0x11F).contains(&code) {
        platform::call5(0x8008_6D10, this, arg4, 0x8031_049C, 6, arg5);
    } else if (0x12A..=0x12F).contains(&code) {
        platform::call5(0x8008_6EC0, this, arg4, 0x8031_04A8, 6, arg5);
    }
}

/// Applies one of six halfword id lists selected by the `0x80085E40` code,
/// after the `0x80085E80` prelude.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800868E0`.
/// - Address: `0x800868E0`, extent `384` bytes, ending at the `bclr 20,0` at
///   `0x80086A5C`; the word at `0x800868DC` is zero.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred3/g00.tsv`.
/// - Observed: `stwu r1,-0x20`; `mflr`; `r28 = this`, `r29 = r4`, `r30 = r5`,
///   `r31 = 0x8030FE60`; `0x80085E80(this, r4, r5)`; then
///   `code = 0x80085E40(this, r4, r5) & 0xFFFF`; the `cmpli` tree maps
///   `0x16A..0x16F` to `0x80086EC0` with `0x803108B0`, `0x17A..0x17F` to
///   `0x80086D10` with `0x803108BC`, `0x18A..0x18F` to `0x80086EC0` with
///   `0x803108C8`, `0x19A..0x19F` to `0x80086EC0` with `0x803108D4`,
///   `0x1AA..0x1AF` to `0x80086D10` with `0x803108E0` and `0x1BA..0x1BF` to
///   `0x80086EC0` with `0x803108EC`; each call passes `(this, r4, list, 6, r5)`.
///
/// # Arguments
/// * `this` - actor/scene object (`r3`).
/// * `arg4` - second argument (`r4`).
/// * `arg5` - fifth argument (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every range boundary, list address and call target is literal; the
/// id-list roles are inferred from the callee shape.
pub unsafe fn randomise_tile_by_code_ranges_b_800868e0(this: u32, arg4: u32, arg5: u32) {
    platform::call3(0x8008_5E80, this, arg4, arg5);
    let code = platform::call3(0x8008_5E40, this, arg4, arg5) & 0xFFFF;
    if (0x16A..=0x16F).contains(&code) {
        platform::call5(0x8008_6EC0, this, arg4, 0x8031_08B0, 6, arg5);
    } else if (0x17A..=0x17F).contains(&code) {
        platform::call5(0x8008_6D10, this, arg4, 0x8031_08BC, 6, arg5);
    } else if (0x18A..=0x18F).contains(&code) {
        platform::call5(0x8008_6EC0, this, arg4, 0x8031_08C8, 6, arg5);
    } else if (0x19A..=0x19F).contains(&code) {
        platform::call5(0x8008_6EC0, this, arg4, 0x8031_08D4, 6, arg5);
    } else if (0x1AA..=0x1AF).contains(&code) {
        platform::call5(0x8008_6D10, this, arg4, 0x8031_08E0, 6, arg5);
    } else if (0x1BA..=0x1BF).contains(&code) {
        platform::call5(0x8008_6EC0, this, arg4, 0x8031_08EC, 6, arg5);
    }
}

// ===========================================================================
// Lane P119 - deferred3/g01 starts in `0x8009xxxx..0x800Bxxxx`
// ===========================================================================
//
// Slice `work/phase15/deferred3/g01.tsv` re-derives fifteen large/oblique
// bodyless starts that every earlier lane deferred. Eight of them have since
// been staged by the residual sweep, so this section keeps only the starts
// that were still free when it was written; the skipped ones are listed with
// reasons in `work/phase15/lane-P119.md`.

/// Runs one step of the actor's state dispatcher using the two linked
/// objects' state and sub-state bytes.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80095950`.
/// - Address: `0x80095950`, extent 696 bytes, ending at the `bclr 20,0` at
///   `0x80095C04`; the following word is zero.
/// - Table: none - `deferred3` in `work/phase15/deferred3/g01.tsv`; no data
///   word points at the start.
/// - Observed: `stwu r1,-0x20`; `actor = *[r3+4]`, `other = *[r4+4]`; a
///   non-zero `u8[actor+0x432]` just sets bit 1 of `u8[r3+0xA1]`; otherwise
///   the `u8[other+0x38C]` status selects: `3` dispatches actor vtable slots
///   `+0xE4` then `+0xF4` with `(actor, r3, r4)`; `1` optionally calls
///   `0x80096300(r3, f1 = *(actor+0xB0))` when bit 24 of `[actor+0x4FC]` is
///   clear, then slot `+0xE8`, and when `u8[r4+0x2C] == 1` reads a byte from
///   slot `+0x6C` of `other`'s `+0x60` table and tests `u16[actor+0x504+2*b]`;
///   `2` performs the same slot-`+0x6C` probe, the `+0x154` slot when
///   `u8[r4+0x2D] == 0xF`, otherwise `0x80096300`, slot `+0xEC` and
///   `u16[actor+0x504+2*b]`; any other status calls slot `+0xF0`. A non-zero
///   dispatch result stores `u32[r3+0x18]` at `actor+0x434` and sets bit 1 of
///   `u8[r3+0xA1]`; the `+0x504` path instead writes the halfword `5`.
///
/// # Arguments
/// * `first` - caller's `r3`, whose `+4` word is the actor and whose `+0x18`
///   and `+0xA1` are written.
/// * `second` - caller's `r4`, whose `+4` word supplies the status byte and
///   whose `+0x2C`/`+0x2D` bytes gate two arms.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to three actor-vtable calls and the `+0xA1`/`+0x434`/`+0x504` stores.
///
/// # Confidence
/// medium - every branch, slot and store is literal; the actor/other field
/// roles are inferred from the two dereferences and the `dEn_c`-sized state
/// byte, not from a name table.
pub unsafe fn dispatch_enemy_collision_by_kind_80095950(first: u32, second: u32) {
    let first_view = Obj80095950::at(first as usize);
    let second_view = Obj80095950Second::at(second as usize);
    let actor = first_view.actor();
    let actor_view = Obj80095950::at(actor as usize);
    let other = second_view.unk_4();
    let other_view = DActor::at(other as usize);

    if actor_view.unk_432() != 0 {
        first_view.set_unk_a1(first_view.unk_a1() | 2);
        return;
    }

    let status = other_view.kind();
    match status {
        3 => {
            if p119_actor_vcall3(actor, 0xE4, first, second) != 0 {
                first_view.set_unk_a1(first_view.unk_a1() | 2);
            } else {
                let _ = p119_actor_vcall3(actor, 0xF4, first, second);
            }
        }
        1 => {
            if (actor_view.unk_4fc() & 0x0100_0000) == 0 {
                let probe = platform::guest_fn!(0x8009_6300usize, fn(u32, f32) -> u32);
                if probe(first, actor_view.unk_b0()) != 0 {
                    return;
                }
            }
            if p119_actor_vcall3(actor, 0xE8, first, second) != 0 {
                actor_view.set_unk_434(first_view.unk_18());
                first_view.set_unk_a1(first_view.unk_a1() | 2);
            } else if second_view.unk_2c() != 1 {
                let object = p119_actor_vcall0(other, 0x6C);
                let byte = Obj80095950Object::at(object as usize).unk_0();
                if byte <= 3 {
                    let index = byte as i8 as i32;
                    let slot = actor.wrapping_add((index as u32).wrapping_mul(2));
                    if Obj80095950Slot::at(slot as usize).unk_504() == 0 {
                        Obj80095950Slot::at(slot as usize).set_unk_504(5);
                        let _ = p119_actor_vcall3(actor, 0xF8, first, second);
                    }
                }
            }
        }
        2 => {
            let object = p119_actor_vcall0(other, 0x6C);
            let byte = Obj80095950Object::at(object as usize).unk_0();
            if byte <= 3 {
                if second_view.unk_2d() == 0xF {
                    let _ = p119_actor_vcall3(actor, 0x154, first, second);
                } else {
                    let probe = platform::guest_fn!(0x8009_6300usize, fn(u32, f32) -> u32);
                    if probe(first, actor_view.unk_b0()) == 0 {
                        if p119_actor_vcall3(actor, 0xEC, first, second) != 0 {
                            actor_view.set_unk_434(first_view.unk_18());
                            first_view.set_unk_a1(first_view.unk_a1() | 2);
                        } else {
                            let index = Obj80095950Object::at(object as usize).unk_0() as i8 as i32;
                            let slot = actor.wrapping_add((index as u32).wrapping_mul(2));
                            if Obj80095950Slot::at(slot as usize).unk_504() == 0 {
                                Obj80095950Slot::at(slot as usize).set_unk_504(5);
                                let _ = p119_actor_vcall3(actor, 0xFC, first, second);
                            }
                        }
                    }
                }
            }
        }
        _ => {
            if p119_actor_vcall3(actor, 0xF0, first, second) != 0 {
                actor_view.set_unk_434(first_view.unk_18());
                first_view.set_unk_a1(first_view.unk_a1() | 2);
            }
        }
    }
}

/// Advances the actor's slope/ledge state: timer, contact flags, the
/// `+0x740`/`+0x744`/`+0xE8`/`+0xEC` fields and two vtable slots.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800A4E90`.
/// - Address: `0x800A4E90`, extent 812 bytes, ending at the `bclr 20,0` at
///   `0x800A51B8`; two zero words follow.
/// - Table: none - `deferred3` in `work/phase15/deferred3/g01.tsv`; the
///   preceding word is zero.
/// - Observed: `stwu r1,-0x50`; `f31 = 5.0` from `0x802F0874`; clears
///   `u8[this+0xD29]`; decrements the `u32[this+0xD2C]` timer when non-zero;
///   `0x800A4C10(this) != 0` copies `u8[this+0xD30]` into `+0xD29`; when
///   `u8[this+0xD33]` is set and `f32[this+0xEC] < 1.5` it calls actor vtable
///   slot `+0x2E0` with `0.04`, and when `u8[this+0xD34]` is set and
///   `f32[this+0xEC] > -1.5` with `-0.04`; a set `+0xD29` calls slot `+0x3B0`,
///   sets the timer to `25`, builds the direction `(-1,0,0)` when `+0xD31`
///   else `(0,-1,0)` (also forced to `-1` in y by `+0xD33`/`+0xD34`),
///   normalises it with `0x80170980`, stores `30.0` at `+0x740`, and
///   `0.1 * direction` at `+0xE8`/`+0xEC`; otherwise `+0xD31` swings
///   `int16[this+0x744]` toward `+512` (clamped at `-8192`), `+0xD32` toward
///   `-512` (clamped at `8192`), stores the truncation back, and calls slot
///   `+0x2E4` with `r4 = 1`/`0`, `f1 = +0x11C +/- 0.1` and `f2 = 5.0`;
///   finally `0x800A5210(this)`.
///
/// # Arguments
/// * `this` - actor whose state bytes, timer and movement fields are updated
///   (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to three actor-vtable calls, one helper call, and the field stores.
///
/// # Confidence
/// medium - all offsets, constants and branch polarities are literal; the
/// slope/ledge meaning of the state bytes is inferred from this body alone.
pub unsafe fn update_jr_clown_control_800a4e90(this: u32) {
    let d_en_jr_clown_base = DEnJrClownBase::at(this as usize);
    let timer = d_en_jr_clown_base.unk_d2c();
    d_en_jr_clown_base.set_unk_d29(0);
    if timer != 0 {
        d_en_jr_clown_base.set_unk_d2c(timer.wrapping_sub(1));
    }
    if platform::call1(0x800A_4C10, this) != 0 {
        d_en_jr_clown_base.set_unk_d29(d_en_jr_clown_base.unk_d30());
    }
    // `fcmpo` + `bge`/`ble` skip: unordered speeds skip the call.
    if d_en_jr_clown_base.unk_d33() != 0
        && d_en_jr_clown_base
            .as_d_en()
            .as_d_actor_multi_state()
            .as_d_actor()
            .as_d_base_actor()
            .speed()
            .y()
            < 1.5
    {
        let _ = p119_actor_call_f1(this, 0x2E0, 0.04);
    }
    if d_en_jr_clown_base.unk_d34() != 0
        && d_en_jr_clown_base
            .as_d_en()
            .as_d_actor_multi_state()
            .as_d_actor()
            .as_d_base_actor()
            .speed()
            .y()
            > -1.5
    {
        let _ = p119_actor_call_f1(this, 0x2E0, -0.04);
    }

    if d_en_jr_clown_base.unk_d29() != 0 {
        let _ = p119_actor_vcall0(this, 0x3B0);
        d_en_jr_clown_base.set_unk_d2c(25);
        let mut direction = platform::GuestLocal::at_frame(8, [0.0f32; 3]);
        if d_en_jr_clown_base.unk_d31() != 0 {
            direction[0] = -1.0;
        } else if d_en_jr_clown_base.unk_d32() != 0 {
            direction[0] = 1.0;
        } else {
            direction[1] = 1.0;
        }
        if d_en_jr_clown_base.unk_d33() != 0 {
            direction[1] = 1.0;
        } else if d_en_jr_clown_base.unk_d34() != 0 {
            direction[1] = -1.0;
        }
        platform::call1(0x8017_0980, direction.as_mut_ptr() as u32);
        d_en_jr_clown_base.set_propeller_speed(30.0);
        let speed = 5.0f32;
        d_en_jr_clown_base
            .as_d_en()
            .as_d_actor_multi_state()
            .as_d_actor()
            .as_d_base_actor()
            .speed()
            .set_y(direction[1] * speed);
        d_en_jr_clown_base
            .as_d_en()
            .as_d_actor_multi_state()
            .as_d_actor()
            .as_d_base_actor()
            .speed()
            .set_x(direction[0] * speed);
    } else if d_en_jr_clown_base.unk_d31() != 0 {
        let turn = d_en_jr_clown_base.unk_744() as i16 as i32;
        let angle = (turn + 512) as f32;
        let angle = if angle < -8192.0 { -8192.0 } else { angle };
        d_en_jr_clown_base.set_unk_744(angle as i32 as u32 as u16);
        d_en_jr_clown_base
            .as_d_en()
            .as_d_actor_multi_state()
            .as_d_actor()
            .set_facing(1);
        let base = d_en_jr_clown_base
            .as_d_en()
            .as_d_actor_multi_state()
            .as_d_actor()
            .as_d_base_actor()
            .accel();
        let f1 = if !(d_en_jr_clown_base
            .as_d_en()
            .as_d_actor_multi_state()
            .as_d_actor()
            .as_d_base_actor()
            .speed_target()
            .x()
            < 0.0)
        {
            base - 0.1
        } else {
            base + 0.1
        };
        let _ = p119_actor_call_r4_f2(this, 0x2E4, 1, f1, 5.0);
    } else if d_en_jr_clown_base.unk_d32() != 0 {
        let turn = d_en_jr_clown_base.unk_744() as i16 as i32;
        let angle = (turn - 512) as f32;
        let angle = if angle > 8192.0 { 8192.0 } else { angle };
        d_en_jr_clown_base.set_unk_744(angle as i32 as u32 as u16);
        d_en_jr_clown_base
            .as_d_en()
            .as_d_actor_multi_state()
            .as_d_actor()
            .set_facing(0);
        let base = d_en_jr_clown_base
            .as_d_en()
            .as_d_actor_multi_state()
            .as_d_actor()
            .as_d_base_actor()
            .accel();
        let f1 = if !(d_en_jr_clown_base
            .as_d_en()
            .as_d_actor_multi_state()
            .as_d_actor()
            .as_d_base_actor()
            .speed_target()
            .x()
            > 0.0)
        {
            base - 0.1
        } else {
            base + 0.1
        };
        let _ = p119_actor_call_r4_f2(this, 0x2E4, 0, f1, 5.0);
    }
    platform::call1(0x800A_5210, this);
}

/// Spawns the `+0xBE8` emitter from a normalised axis column of this actor.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800A5460`.
/// - Address: `0x800A5460`, extent 328 bytes, ending at the `bclr 20,0` at
///   `0x800A55A4`; two zero words follow.
/// - Table: none - `deferred3` in `work/phase15/deferred3/g01.tsv`; the
///   preceding word is zero.
/// - Observed: `stwu r1,-0x80`; `f31 = f1`; the body is skipped when
///   `f1 >= 0.75`; `0x80168180(this+0x544, 0, &block)` fills three 0x10-byte
///   axis records; the vector `(block[4], block[0x14], block[0x24])` (the
///   second component of each axis) is normalised by `0x80170980`; actor
///   vtable slot `+0x314` returns `f1`; the normalised vector is scaled by
///   `0.75 * f1`; `alpha = 0.1 * (0.75 - f31) / 0.75`; the emitter at
///   `+0xBE8` is called through its slot `+0xA0` with
///   `(0x8031374C, 0, &position, 0, 0, f1 = alpha)`, where
///   `position = (+0xAC,+0xB0,+0xB4) + scaled vector`; then slot `+0x2C`
///   receives `r4 = 3`, `f1 = 0.05 + alpha`.
///
/// # Arguments
/// * `this` - actor whose model-axis block, emitter and `+0xAC..+0xB4`
///   position are used (`r3`).
/// * `amount` - single-precision selector (`f1`); the body does nothing at or
///   above `0.75`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One axis read, one normalise, and two emitter-vtable calls.
///
/// # Confidence
/// medium - every register, offset and float operation is literal; the
/// spawned effect and the `+0x314` slot's return are inferred from use.
pub unsafe fn spawn_effect_along_node_axis_800a5460(this: u32, amount: f32) {
    let d_actor = DActor::at(this as usize);
    if amount >= 0.75 {
        return;
    }
    let mut block = platform::GuestLocal::new([0.0f32; 12]);
    platform::call3(
        0x8016_8180,
        this.wrapping_add(0x544),
        0,
        block.as_mut_ptr() as u32,
    );
    let mut normal = platform::GuestLocal::new([block[1], block[5], block[9]]);
    platform::call1(0x8017_0980, normal.as_mut_ptr() as u32);

    let scale = p119_actor_call_f1_ret(this, 0x314) * 0.75;
    let dx = normal[0] * scale;
    let dy = normal[1] * scale;
    let dz = normal[2] * scale;

    let ratio = (0.75 - amount) / 0.75;
    // SDA2 `0x8042C378` is `0x3DCCCCCE`, one ulp above `0.1f32`.
    let alpha = f32::from_bits(0x3DCC_CCCE) * ratio;
    let threshold = 0.05 + alpha;

    let mut position = platform::GuestLocal::new([
        d_actor.as_d_base_actor().pos().x() + dx,
        d_actor.as_d_base_actor().pos().y() + dy,
        d_actor.as_d_base_actor().pos().z() + dz,
    ]);
    let emitter = this.wrapping_add(0xBE8);
    let vtable = platform::read_u32(emitter as usize);
    let spawn = platform::read_u32((vtable + 0xA0) as usize);
    let spawn_fn = platform::guest_fn!(
        spawn as usize,
        fn(u32, u32, u32, u32, u32, u32, f32) -> u32
    );
    let _ = spawn_fn(
        emitter,
        0x8031_374C,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
        alpha,
    );
    let update = platform::read_u32((vtable + 0x2C) as usize);
    let update_fn = platform::guest_fn!(update as usize, fn(u32, u32, f32) -> u32);
    let _ = update_fn(emitter, 3, threshold);
}

/// Calls actor vtable slot `slot` with `(r3 = object)`.
///
/// # Safety
/// `object` must be a live actor whose `+0x60` word is its vtable.
unsafe fn p119_actor_vcall0(object: u32, slot: u32) -> u32 {
    let object_view = DActor::at(object as usize);
    let vtable = object_view.as_d_base_actor().as_d_base().unk_60();
    let method = platform::read_u32((vtable + slot) as usize);
    platform::call1(method as usize, object)
}

/// Calls actor vtable slot `slot` with `(r3 = object, r4 = a, r5 = b)`.
///
/// # Safety
/// `object` must be a live actor whose `+0x60` word is its vtable.
unsafe fn p119_actor_vcall3(object: u32, slot: u32, a: u32, b: u32) -> u32 {
    let object_view = DActor::at(object as usize);
    let vtable = object_view.as_d_base_actor().as_d_base().unk_60();
    let method = platform::read_u32((vtable + slot) as usize);
    platform::call3(method as usize, object, a, b)
}

/// Calls actor vtable slot `slot` with `(r3 = object, f1 = value)`.
///
/// # Safety
/// `object` must be a live actor whose `+0x60` word is its vtable.
unsafe fn p119_actor_call_f1(object: u32, slot: u32, value: f32) -> u32 {
    let object_view = DActor::at(object as usize);
    let vtable = object_view.as_d_base_actor().as_d_base().unk_60();
    let method = platform::read_u32((vtable + slot) as usize);
    let f = platform::guest_fn!(method as usize, fn(u32, f32) -> u32);
    f(object, value)
}

/// Calls actor vtable slot `slot` with `(r3 = object)` and returns `f1`.
///
/// # Safety
/// `object` must be a live actor whose `+0x60` word is its vtable.
unsafe fn p119_actor_call_f1_ret(object: u32, slot: u32) -> f32 {
    let object_view = DActor::at(object as usize);
    let vtable = object_view.as_d_base_actor().as_d_base().unk_60();
    let method = platform::read_u32((vtable + slot) as usize);
    let f = platform::guest_fn!(method as usize, fn(u32) -> f32);
    f(object)
}

/// Calls actor vtable slot `slot` with `(r3 = object, r4 = a, f1, f2)`.
///
/// # Safety
/// `object` must be a live actor whose `+0x60` word is its vtable.
unsafe fn p119_actor_call_r4_f2(object: u32, slot: u32, a: u32, f1: f32, f2: f32) -> u32 {
    let object_view = DActor::at(object as usize);
    let vtable = object_view.as_d_base_actor().as_d_base().unk_60();
    let method = platform::read_u32((vtable + slot) as usize);
    let f = platform::guest_fn!(method as usize, fn(u32, u32, f32, f32) -> u32);
    f(object, a, f1, f2)
}

/// Calls the shared tile-placement helper `0x80085E80` and randomly remaps
/// selected tile IDs at `arg4 + 0xC10` using `.sdata` variant tables.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80086370`.
/// - Address: `0x80086370`, extent `0x334` bytes (820 bytes, end `0x800866A4`),
///   ending at the `bclr 20,0` at `0x800866A0`.
/// - Table: data-ref site `0x80310534` (preceded by a zero word at `0x8008636C`).
/// - Observed: `stwu r1,-0x20(r1)`; `mflr r0`; saves `r29..r31`; reads
///   `lhz r0,0xC10(r4)` masked to 10 bits (`& 0x3FF`); `bl 0x80085E80(r3,r4,r5)`;
///   normalizes the tile ID by subtracting `0`/`256`/`512` for `r5 == 1`/`2`/`3`
///   and setting `r30 = 0`/`256`/`512`; runs two sequential `if`/`else if`
///   chains checking 14 tile ranges (`0x108..=0x109`, `0x118..=0x119`,
///   `0x10A..=0x10B`, `0x11A..=0x11B`, `0x1B0..=0x1B1`, `0x1C0..=0x1C1`,
///   `0x1B2..=0x1B3`, `0x1C2 | 0x1C3B`; then `0x1B4..=0x1B5`, `0x1C4..=0x1C5`,
///   `0x1B6..=0x1B7`, `0x1C6..=0x1C7`, `0x128..=0x12A`, `0x13A..=0x13D`); on a
///   match, draws a random index via `bl 0x801613A0(2|3|4)`, loads `u16` from
///   the corresponding `.sdata` table (`0x80427978..0x804279B0`), subtracts
///   `r30` (`subf r0,r30,r0`), and stores the result at `0xC10(r4)`.
///
/// # Arguments
/// * `this` - tile-renderer / placement object (`r3`).
/// * `arg4` - tile placement state carrying the `u16` tile ID at `+0xC10` (`r4`).
/// * `arg5` - tileset slot selector (`1`, `2`, `3`, or other) (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every range check (including the literal `0x1C3B` compare),
/// `.sdata` table address, RNG bound and `subf` store is exact.
pub unsafe fn pick_tile_variant_80086370(this: u32, arg4: u32, arg5: u32) {
    let mut tile = (platform::read_u16(arg4.wrapping_add(0xC10) as usize) as u32) & 0x3FF;
    platform::call3(0x8008_5E80, this, arg4, arg5);

    let offset = match arg5 {
        1 => 0u32,
        2 => {
            tile = tile.wrapping_sub(256) & 0xFFFF;
            256u32
        }
        3 => {
            tile = tile.wrapping_sub(512) & 0xFFFF;
            512u32
        }
        _ => arg5,
    };

    let pick_and_store = |count: u32, table_addr: u32| unsafe {
        let idx = platform::call1(0x8016_13A0, count);
        let picked = platform::read_u16(table_addr.wrapping_add(idx.wrapping_shl(1)) as usize);
        platform::write_u16(
            arg4.wrapping_add(0xC10) as usize,
            picked.wrapping_sub(offset as u16),
        );
    };

    if (tile.wrapping_sub(0x108) & 0xFFFF) <= 1 {
        pick_and_store(2, 0x8042_7978);
    } else if (tile.wrapping_sub(0x118) & 0xFFFF) <= 1 {
        pick_and_store(2, 0x8042_797C);
    } else if (tile.wrapping_sub(0x10A) & 0xFFFF) <= 1 {
        pick_and_store(2, 0x8042_7980);
    } else if (tile.wrapping_sub(0x11A) & 0xFFFF) <= 1 {
        pick_and_store(2, 0x8042_7984);
    } else if (tile.wrapping_sub(0x1B0) & 0xFFFF) <= 1 {
        pick_and_store(2, 0x8042_7988);
    } else if (tile.wrapping_sub(0x1C0) & 0xFFFF) <= 1 {
        pick_and_store(2, 0x8042_798C);
    } else if (tile.wrapping_sub(0x1B2) & 0xFFFF) <= 1 {
        pick_and_store(2, 0x8042_7990);
    } else if (tile & 0xFFFF) == 0x1C2 || (tile & 0xFFFF) == 0x1C3B {
        pick_and_store(2, 0x8042_7994);
    }

    if (tile.wrapping_sub(0x1B4) & 0xFFFF) <= 1 {
        pick_and_store(2, 0x8042_7998);
    } else if (tile.wrapping_sub(0x1C4) & 0xFFFF) <= 1 {
        pick_and_store(2, 0x8042_799C);
    } else if (tile.wrapping_sub(0x1B6) & 0xFFFF) <= 1 {
        pick_and_store(2, 0x8042_79A0);
    } else if (tile.wrapping_sub(0x1C6) & 0xFFFF) <= 1 {
        pick_and_store(2, 0x8042_79A4);
    } else if (0x128..=0x12A).contains(&(tile & 0xFFFF)) {
        pick_and_store(3, 0x8042_79A8);
    } else if (0x13A..=0x13D).contains(&(tile & 0xFFFF)) {
        pick_and_store(4, 0x8042_79B0);
    }
}

/// Initializes a 4-fragment debris/shatter effect object, lazy-populating two
/// static offset/velocity tables at `0x80356000` and `0x80356020`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008FE30`.
/// - Address: `0x8008FE30`, extent `0x400` bytes (1024 bytes, end `0x80090230`),
///   ending at the `bclr 20,0` at `0x8009022C`.
/// - Table: data-ref site `0x8031132C` (preceded by a zero word at `0x8008FE2C`).
/// - Observed: `stwu r1,-0x140(r1)`; saves `f15..f31` and `r22..r31` via
///   `bl 0x802DCD60`; extracts `variant = (this[+0x44] >> 8) & 0xFF`; initializes
///   `+0x3C = -0.1875`, `+0x1C/+0x24 = 0.0`, `+0x20 = -4.0`, `+0x34/+0x36/+0x38 = 0`,
///   `+0x48 = 240`, `+0x2D0 = 4`, `+0x2D8 = variant`, and `+0x28..+0x30 = 0.8` for
///   variants `{2,4,7,8}` else `1.0`; calls `bl 0x80090600(this)`; sets
///   `+0x0C = 5500.0` when `+0x2D8 != 6`; loops `i = 0..this[+0x2D0]` over
///   `0x1C`-byte fragments at `this + 0x230`, lazy-initializing `0x80356000`
///   (guarded by `0x80429ED0`) and `0x80356020` (guarded by `0x80429ED1`),
///   offsetting `(x, y)` and `(vx, vy)` (adding `bl 0x800B2F10(1.0f)` to `vy`),
///   and scaling `(vx, vy)` by `0.75` for variants `{3,7}` or `0.9` for `{2,4,8}`.
///
/// # Arguments
/// * `this` - effect object base (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every `.sdata2` constant address, static guard byte, fragment stride,
/// helper call and variant scale branch is literal.
pub unsafe fn init_element_array_8008fe30(this: u32) {
    let raw_settings = platform::read_u32(this.wrapping_add(0x44) as usize);
    let variant = (raw_settings >> 8) & 0xFF;

    let f_zero = platform::read_f32(0x8042_C054);
    let f_neg_01875 = platform::read_f32(0x8042_C050);
    let f_neg_4 = platform::read_f32(0x8042_C058);

    platform::write_f32(this.wrapping_add(0x3C) as usize, f_neg_01875);
    platform::write_f32(this.wrapping_add(0x1C) as usize, f_zero);
    platform::write_f32(this.wrapping_add(0x20) as usize, f_neg_4);
    platform::write_f32(this.wrapping_add(0x24) as usize, f_zero);
    platform::write_u16(this.wrapping_add(0x34) as usize, 0);
    platform::write_u16(this.wrapping_add(0x36) as usize, 0);
    platform::write_u16(this.wrapping_add(0x38) as usize, 0);
    platform::write_u16(this.wrapping_add(0x48) as usize, 240);
    platform::write_u32(this.wrapping_add(0x2D0) as usize, 4);
    platform::write_u32(this.wrapping_add(0x2D8) as usize, variant);

    let scale = if matches!(variant, 2 | 4 | 7 | 8) {
        platform::read_f32(0x8042_C05C)
    } else {
        platform::read_f32(0x8042_C060)
    };
    platform::write_f32(this.wrapping_add(0x28) as usize, scale);
    platform::write_f32(this.wrapping_add(0x2C) as usize, scale);
    platform::write_f32(this.wrapping_add(0x30) as usize, scale);

    platform::call1(0x8009_0600, this);

    let post_kind = platform::read_u32(this.wrapping_add(0x2D8) as usize);
    let pattern = platform::read_u32(this.wrapping_add(0x44) as usize) & 0x3;
    if post_kind != 6 {
        platform::write_f32(
            this.wrapping_add(0x0C) as usize,
            platform::read_f32(0x8042_C064),
        );
    }

    let f15 = platform::read_f32(0x8042_C068);
    let f16 = platform::read_f32(0x8042_C06C);
    let f17 = platform::read_f32(0x8042_C070);
    let f18 = platform::read_f32(0x8042_C074);
    let f19 = platform::read_f32(0x8042_C078);
    let f20 = platform::read_f32(0x8042_C07C);
    let f21 = platform::read_f32(0x8042_C080);
    let f22 = platform::read_f32(0x8042_C084);
    let f23 = platform::read_f32(0x8042_C088);
    let f24 = platform::read_f32(0x8042_C08C);
    let f25 = platform::read_f32(0x8042_C090);
    let f26 = platform::read_f32(0x8042_C094);
    let f27 = platform::read_f32(0x8042_C098);
    let f28 = platform::read_f32(0x8042_C09C);
    let f29 = platform::read_f32(0x8042_C0A0);
    let f30 = platform::read_f32(0x8042_C054);
    let f31 = platform::read_f32(0x8042_C0A4);

    let rand_f32 = platform::guest_fn!(0x800B_2F10, fn(f32) -> f32);

    let mut elem = this.wrapping_add(0x230);
    let mut offset_ptr = 0x8035_6000u32;
    let mut vel_ptr = 0x8035_6020u32.wrapping_add(pattern << 5);
    let mut i = 0i32;

    while i < (platform::read_u32(this.wrapping_add(0x2D0) as usize) as i32) {
        let base_x = platform::read_f32(this.wrapping_add(0x04) as usize);
        let base_y = platform::read_f32(this.wrapping_add(0x08) as usize);
        let base_z = platform::read_f32(this.wrapping_add(0x0C) as usize);
        platform::write_f32(elem as usize, base_x);
        platform::write_f32(elem.wrapping_add(0x08) as usize, base_z);
        platform::write_f32(elem.wrapping_add(0x04) as usize, base_y + f15);

        if (platform::read_u8(0x8042_9ED0) as i8) == 0 {
            platform::write_f32(0x8035_6000, f16);
            platform::write_f32(0x8035_6004, f17);
            platform::write_f32(0x8035_6008, f16);
            platform::write_f32(0x8035_600C, f16);
            platform::write_f32(0x8035_6010, f17);
            platform::write_f32(0x8035_6014, f17);
            platform::write_f32(0x8035_6018, f17);
            platform::write_f32(0x8035_601C, f16);
            platform::write_u8(0x8042_9ED0, 1);
        }

        let ox = platform::read_f32(offset_ptr as usize);
        let oy = platform::read_f32(offset_ptr.wrapping_add(4) as usize);
        let ex = platform::read_f32(elem as usize);
        platform::write_f32(elem as usize, ex + ox);
        let ey = platform::read_f32(elem.wrapping_add(4) as usize);
        platform::write_f32(elem.wrapping_add(4) as usize, ey + oy);

        if (platform::read_u8(0x8042_9ED1) as i8) == 0 {
            platform::write_f32(0x8035_6020, f18);
            platform::write_f32(0x8035_6024, f19);
            platform::write_f32(0x8035_6028, f20);
            platform::write_f32(0x8035_602C, f21);
            platform::write_f32(0x8035_6030, f22);
            platform::write_f32(0x8035_6034, f23);
            platform::write_f32(0x8035_6038, f24);
            platform::write_f32(0x8035_603C, f25);
            platform::write_f32(0x8035_6040, f26);
            platform::write_f32(0x8035_6044, f27);
            platform::write_f32(0x8035_6048, f18);
            platform::write_f32(0x8035_604C, f28);
            platform::write_f32(0x8035_6050, f29);
            platform::write_f32(0x8035_6054, f21);
            platform::write_f32(0x8035_6058, f24);
            platform::write_f32(0x8035_605C, f19);
            platform::write_u8(0x8042_9ED1, 1);
        }

        platform::write_f32(
            elem.wrapping_add(0x0C) as usize,
            platform::read_f32(vel_ptr as usize),
        );
        platform::write_f32(
            elem.wrapping_add(0x10) as usize,
            platform::read_f32(vel_ptr.wrapping_add(4) as usize),
        );
        let jitter = rand_f32(platform::read_f32(0x8042_C060));
        let vy = platform::read_f32(elem.wrapping_add(0x10) as usize) + jitter;
        platform::write_f32(elem.wrapping_add(0x10) as usize, vy);
        platform::write_f32(elem.wrapping_add(0x14) as usize, f30);
        platform::write_u8(elem.wrapping_add(0x19) as usize, i as u8);

        let kind = platform::read_u32(this.wrapping_add(0x2D8) as usize);
        if kind == 3 || kind == 7 {
            let vx = platform::read_f32(elem.wrapping_add(0x0C) as usize) * f22;
            platform::write_f32(elem.wrapping_add(0x0C) as usize, vx);
            let vy2 = platform::read_f32(elem.wrapping_add(0x10) as usize) * f22;
            platform::write_f32(elem.wrapping_add(0x10) as usize, vy2);
        } else if kind == 2 || kind == 4 || kind == 8 {
            let vx = platform::read_f32(elem.wrapping_add(0x0C) as usize) * f31;
            platform::write_f32(elem.wrapping_add(0x0C) as usize, vx);
            let vy2 = platform::read_f32(elem.wrapping_add(0x10) as usize) * f31;
            platform::write_f32(elem.wrapping_add(0x10) as usize, vy2);
        }

        elem = elem.wrapping_add(0x1C);
        offset_ptr = offset_ptr.wrapping_add(8);
        vel_ptr = vel_ptr.wrapping_add(8);
        i = i.wrapping_add(1);
    }
}

/// Empty `blr` leaf at `0x80085E64`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80085E64`.
/// - Address: `0x80085E64`, extent `4` bytes, the single word `blr` at
///   `0x80085E64`; the preceding word is a terminator or zero padding.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start in `candidates-unreferenced.tsv`.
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
/// high - the 4-byte body is exactly one `blr` and it follows padding or a
/// terminator rather than a live instruction stream.
pub unsafe fn noop_80085e64() {}

/// Tail stub: reloads the object's `+0x08` word into `r4` and branches to the
/// stack-node effect submitter `0x80092DC0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80092DA0`.
/// - Address: `0x80092DA0`, extent `8` bytes (`lwz` + `b`), ending at the tail
///   branch `b 0x80092DC0` at `0x80092DA4`; two zero words follow it and
///   `0x80092DB0` is the byte-identical twin.
/// - Table: `docs/UNTABLED_POINTER_TABLES.md` "Unreferenced entries" row 53
///   (`gap:0x80092D94`, 1 entry, 108 bytes, entry `0x80092DC0`).
/// - Observed: `80830008 lwz r4,0x8(r3)`; `4800001C b 0x80092DC0`. The
///   callee's `# Original` block records exactly this branch
///   (`b 0x80092DC0` at `0x80092DA4`) as its inbound reach.
///
/// # Arguments
/// * `this` - object whose `+0x08` word becomes the callee's `mode`.
///
/// # Returns
/// Whatever `0x80092DC0` returns, i.e. the address of its stack node.
///
/// # Safety
/// `this + 0x08` must be readable, and the `0x80092DC0` contract applies: every
/// container helper there must accept a fresh zeroed `0x2E4`-byte node and
/// `mode` must be acceptable to `0x80093F10`.
///
/// # Confidence
/// high - both instructions are literal and the only forward word is the
/// branch the callee documents.
pub unsafe fn forward_to_scene_effect_submit_80092da0(this: usize) -> u32 {
    let obj80092da0 = Obj80092da0::at(this);
    let mode = obj80092da0.unk_8();
    platform::call2(0x8009_2DC0, this as u32, mode)
}

/// Tail stub: the byte-identical twin of [`forward_to_scene_effect_submit_80092da0`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80092DB0`.
/// - Address: `0x80092DB0`, extent `8` bytes, ending at the tail branch
///   `b 0x80092DC0` at `0x80092DB4`; two zero words follow it and the next
///   body starts at `0x80092DC0` ([`crate::game::stage::scene_temp_node_submit_effect`]).
/// - Table: same gap row as [`forward_to_scene_effect_submit_80092da0`] (row 53, `gap:0x80092D94`); the
///   two thunks are the `0x80092DA0`/`0x80092DB0` pair that callee names.
/// - Observed: `80830008 lwz r4,0x8(r3)`; `4800000C b 0x80092DC0`.
///
/// # Arguments
/// * `this` - object whose `+0x08` word becomes the callee's `mode`.
///
/// # Returns
/// Whatever `0x80092DC0` returns.
///
/// # Safety
/// Same as [`forward_to_scene_effect_submit_80092da0`].
///
/// # Confidence
/// high - same two instructions and same branch target as [`forward_to_scene_effect_submit_80092da0`].
pub unsafe fn forward_to_scene_effect_submit_80092db0(this: usize) -> u32 {
    let obj80092db0 = Obj80092db0::at(this);
    let mode = obj80092db0.unk_8();
    platform::call2(0x8009_2DC0, this as u32, mode)
}

/// Steps the signed heading at `+0x102` by a table-selected halfword, then
/// clamps it to the open band the caller supplies.
///
/// The step is `table[+0x348]`, where `+0x348` is an unsigned byte used as a
/// halfword index. The new heading is written before the band test. When the
/// result stays strictly inside `(band[0], band[1])` the function returns `0`
/// and keeps the stepped heading; when it reaches or leaves either end the
/// heading is overwritten with `band[+0x348]` (the matching limit) and the
/// function returns `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80097B30`.
/// - Address: `0x80097B30`, extent `84` bytes (21 words), ending at the `bclr
///   20,0` at `0x80097B80`; a second `bclr 20,0` at `0x80097B78` serves the
///   inner return, three zero words follow at `0x80097B84` and the next body
///   starts at `0x80097B90` ([`crate::game::stage::actor_select_action_timer_from_state`]).
/// - Table: `docs/UNTABLED_POINTER_TABLES.md` "Unreferenced entries" row 134
///   (`gap:0x80097B28`, 1 entry, 172 bytes, entry `0x80097B90`); the row names
///   the following body, not this leaf.
/// - Observed: `88030348 lbz r0,0x348(r3)`; `A8E30102 lha r7,0x102(r3)`;
///   `5406083C rlwinm r6,r0,1,0,30`; `A8040000 lha r0,0x0(r4)`;
///   `7CA532AE lhax r5,r5,r6`; `7CA72A14 add r5,r7,r5`;
///   `B0A30102 sth r5,0x102(r3)`; `7CA50734 extsh r5,r5`;
///   `7C002800 cmp cr0,r0,r5`; `40810010 bc 4,1,+0x10` (ble to the clamp);
///   `A8040002 lha r0,0x2(r4)`; `7C050000 cmp cr0,r5,r0`;
///   `4181001C bc 12,1,+0x1C` (bgt to the `0` return); then the clamp
///   `88030348`/`5400083C`/`7C0402AE lhax r0,r4,r0`/`B0030102 sth r0,0x102(r3)`
///   with `38600001 li r3,1`, and the `0` path `38600000 li r3,0`.
///
/// # Arguments
/// * `this` - actor; `+0x348` is the band index byte and `+0x102` the signed
///   heading.
/// * `band` - two signed halfwords: `[0]` is the high limit, `[2]` the low
///   limit; the same array is also the clamp source, indexed by the byte.
/// * `table` - halfword step table, indexed by the `+0x348` byte.
///
/// # Returns
/// `1` when the heading hit a band end (and was clamped), `0` when it stayed
/// strictly inside.
///
/// # Safety
/// `this + 0x102` and `+0x348` must be readable/writable; `band` must hold at
/// least two readable halfwords and `table` at least `byte + 1` readable
/// halfwords.
///
/// # Confidence
/// high - every load, the sign extensions and both branch senses were decoded
/// from the raw words; only the field *names* (heading, band) are inferred.
pub unsafe fn step_within_band_80097b30(this: usize, band: usize, table: usize) -> u32 {
    let band_view = Obj80097b30Band::at(band);
    let obj80097b30 = Obj80097b30::at(this);
    let index = usize::from(obj80097b30.unk_348());
    let low = i32::from(band_view.unk_0() as i16);
    let step = i32::from(Obj80097b30Table::at(table).unk_0_by_2(index) as i16);
    let stepped = i32::from(obj80097b30.unk_102() as i16).wrapping_add(step);
    obj80097b30.set_unk_102(stepped as u16);
    let stepped = i32::from(stepped as i16);
    if low > stepped {
        let high = i32::from(band_view.unk_2() as i16);
        if stepped > high {
            return 0;
        }
    }
    let limit = i32::from(Obj80097b30Band::at(band).unk_0_by_2(index) as i16);
    obj80097b30.set_unk_102(limit as u16);
    1
}

/// Tail getter: samples the shared transition-factor record on `r13 - 0x573C`.
///
/// The address operand is `0x80429F44`, the same record [`scale_by_random_unit_signed`] and
/// `0x800B2F10` hand to the LCG samplers, so the leaf returns the current
/// `[-0.5, 0.5)` draw without scaling it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B2F50`.
/// - Address: `0x800B2F50`, extent `8` bytes (`addi` + `b`), ending at the tail
///   branch `b 0x801614E0` at `0x800B2F54`; two zero words follow and the next
///   body starts at `0x800B2F60` ([`crate::game::stage::scale_by_random_unit_signed`]).
/// - Table: `docs/UNTABLED_POINTER_TABLES.md` "Unreferenced entries" row 149
///   (`gap:0x800B2F4C`, 1 entry, 68 bytes, entry `0x800B2F60`); the entry is
///   the following body, the size is that body's.
/// - Observed: `386DA8C4 addi r3,r13,-0x573C`; `480AE58C b 0x801614E0`. The
///   `r13 - 0x573C` record is `W50_F_SCALE_RECORD` (`0x80429F44`) in
///   `src/game/stage.rs`, and `0x801614E0` is
///   [`crate::resource::registry::c_random_get_random_f2_by_asm`], which returns in `f1`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The LCG sample in `[-0.5, 0.5)` as `f32`, passed straight through in `f1`.
///
/// # Side effects
/// Advances the 32-bit LCG state stored in the transition record.
///
/// # Safety
/// `0x80429F44` must be a writable `u32` LCG state; the record must be
/// initialised before the first call.
///
/// # Confidence
/// high - both words are literal and the callee's return register is fixed by
/// the translated twin [`scale_by_random_unit_signed`].
pub unsafe fn call_c_random_get_random_f2_by_asm_800b2f50() -> f32 {
    // `0x801614E0` returns its value in `f1`, not `r3`.
    crate::resource::registry::c_random_get_random_f2_by_asm(0x8042_9F44)
}

/// Sets two flag bytes on the object reachable from the stage record, with a
/// null guard at each hop.
///
/// `0x8042A1C8` (`r13 - 0x54B8`) is the stage/player-manager pointer. The body
/// returns silently if it or the word at `+0x11E8` is null; otherwise it stores
/// `1` into `+0x2D9` and `+0x2E0` of the resolved object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B48F0`.
/// - Address: `0x800B48F0`, extent `40` bytes (10 words), ending at the `bclr
///   20,0` at `0x800B4914`; the two `bclr 12,2` early-outs are at
///   `0x800B48F8` and `0x800B4904`, two zero words follow and the next leaf
///   starts at `0x800B4920` (a sibling that also writes `+0x2D9`, untranslated).
/// - Table: `docs/UNTABLED_POINTER_TABLES.md` "Unreferenced entries" row 154
///   (`gap:0x800B48E4`, 1 entry, 200 bytes, entry `0x800B4CA0`); the row's
///   entry is a later body in the same gap, not this leaf.
/// - Observed: `806DAB48 lwz r3,-0x54B8(r13)`; `2C030000 cmpi cr0,3,r3,0`;
///   `4D820020 bclr 12,2` (beqlr); `806311E8 lwz r3,0x11E8(r3)`;
///   `2C030000 cmpi cr0,3,r3,0`; `4D820020 bclr 12,2`; `38000001 li r0,1`;
///   `980302D9 stb r0,0x2D9(r3)`; `980302E0 stb r0,0x2E0(r3)`;
///   `4E800020 bclr 20,0`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `0x8042A1C8` must be null or a readable record; a non-null `+0x11E8` word
/// must address an object writable at `+0x2D9` and `+0x2E0`.
///
/// # Confidence
/// high - both guards, the two byte stores and the constant are literal; the
/// flags' meaning is unknown.
pub unsafe fn set_object_flags_800b48f0() {
    let record = read_u32(0x8042_A1C8) as usize;
    let record_view = Obj800b4ca0Context::at(record);
    if record == 0 {
        return;
    }
    let object = record_view.unk_11e8() as usize;
    let object_view = Obj800b48f0Object::at(object);
    if object == 0 {
        return;
    }
    object_view.set_unk_2d9(1);
    object_view.set_unk_2e0(1);
}

/// Tail thunk: calls the virtual `+0x14` method of the sub-object at `+0x08`.
///
/// `lwzu` loads the holder pointer and advances `r3` by the same 8 bytes, so
/// the callee receives `this + 0x08` in `r3`; `r4` onwards are untouched and
/// the method's `r3` is returned through the `bctr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800B6520`.
/// - Address: `0x800B6520`, extent `16` bytes (4 words), ending at the
///   `bcctr 20,0` at `0x800B652C`; the next body starts at `0x800B6530`
///   (a `stwu r1,-0xC0` body).
/// - Table: `docs/UNTABLED_POINTER_TABLES.md` "Unreferenced entries" row 39
///   (`gap:0x800B6514`, 2 entries, 296 bytes, entries `0x800B66F0` and
///   `0x800B6790`); neither entry is this thunk.
/// - Observed: `85830008 lwzu r12,0x8(r3)`; `818C0014 lwz r12,0x14(r12)`;
///   `7D8903A6 mtspr ctr,r12`; `4E800420 bcctr 20,0`. `4E800420` has `LK = 0`,
///   so the word is a tail branch (`bctr`), not a return.
///
/// # Arguments
/// * `this` - object holding the sub-object pointer at `+0x08`.
/// * `arg` - forwarded unchanged in `r4`.
///
/// # Returns
/// The virtual method's `r3`.
///
/// # Safety
/// `this + 0x08` must hold a live object with a readable vtable whose `+0x14`
/// slot is a valid function accepting `(this + 0x08, arg, ...)`.
///
/// # Confidence
/// high - the `lwzu` write-back, the slot offset and the `LK` bit are literal;
/// the receiver's identity and the method's remaining arguments are unknown.
pub unsafe fn forward_subobject08_vslot14_800b6520(this: usize, arg: u32) -> u32 {
    let object = this.wrapping_add(8);
    let holder = read_u32(object) as usize;
    let holder_view = Obj800b6520::at(holder);
    let method = holder_view.unk_14() as usize;
    platform::call2(method, object as u32, arg)
}

/// Resets the lift record to its rest state: `0.0` floor, `1.0` height, the
/// `0x2000` limit word and state byte `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800BFF90`; no data word holds
///   the address and no branch targets it, so it is an unreferenced `.text`
///   leaf.
/// - Address: `0x800BFF90`, extent `36` bytes, ending at the `bclr 20,0` at
///   `0x800BFFB0`. The set-3 entry `0x800BFF88` is the two zero words in front
///   of it; the previous body ends at `0x800BFF84`.
/// - Table: none - row 22 of `docs/UNTABLED_POINTER_TABLES.md`
///   (`## Unreferenced entries`) starts in this padding and lists the entries
///   `0x800C0010`, `0x800C01A0` and `0x800C0210`, all of which follow this
///   leaf; the leaf itself is not a table word.
/// - Observed: `lfs f1,-0x68B8(r2)` (`0.0f`) and `lfs f0,-0x68B4(r2)`
///   (`1.0f`); `li r4,0x2000`, `li r0,1`; `stfs f1,0(r3)`, `stfs f0,4(r3)`,
///   `sth r4,8(r3)`, `stb r0,0xA(r3)`; `bclr 20,0`.
///
/// # Arguments
/// * `this` - lift record: `+0x00` float floor, `+0x04` float height, `+0x08`
///   `u16` limit, `+0x0A` state byte.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be writable through `+0x0A`.
///
/// # Confidence
/// high - both constant loads, all four stores and the return are literal; the
/// record layout and the state-byte role come from the siblings at
/// `0x800BFFC0` (state `3`/`0` from a float test) and `0x800BFFF0` (state `2`,
/// `+0x00` = `1.0f`) and from the `W100` field names in `src/game/stage.rs`.
pub unsafe fn init_rest_state_800bff90(this: usize) {
    let obj800bff90 = Obj800bff90::at(this);
    let rest = crate::platform::read_f32(crate::boot::entry::SDA2_BASE - 0x68B8);
    let height = crate::platform::read_f32(crate::boot::entry::SDA2_BASE - 0x68B4);
    obj800bff90.set_unk_0(rest);
    obj800bff90.set_unk_4(height);
    obj800bff90.set_unk_8(0x2000);
    obj800bff90.set_unk_a(1);
}

/// Tail branch to `0x80085e80` with the incoming registers unchanged.
///
/// # Original (untabled)
/// - Address: `0x800866b0`, extent 4 bytes, ending at `0x800866b0`; no `functions.tsv` row.
/// - Observed: `b 0x80085e80`.
///
/// # Arguments
/// - `this`: forwarded in `r3` as received.
///
/// # Returns
/// Whatever the target returns.
///
/// # Safety
/// The target must accept the caller's argument registers.
///
/// # Confidence
/// high - single literal branch.
pub unsafe fn forward_to_randomise_normal_terrain_800866b0(this: usize) -> u32 {
    crate::platform::call1(0x8008_5e80, this as u32)
}

/// Returns `1` when `this+0x40` equals the word at `this+0x7c`.
///
/// # Original (untabled)
/// - Address: `0x80098120`, extent 24 bytes, ending at `0x80098134`; no `functions.tsv` row.
/// - Observed: `lwz r4,0x7c(r3)` / `addi r0,r3,0x40` / `subf r0,r4,r0` /
///   `cntlzw r0,r0` / `rlwinm r3,r0,27,5,31` / `blr`.
///
/// # Arguments
/// - `this`: object under test.
///
/// # Returns
/// `1` on equality, else `0`.
///
/// # Safety
/// `this+0x7c` must be readable.
///
/// # Confidence
/// high - `cntlzw` + `rlwinm` is the equality idiom.
pub unsafe fn check_member_self_80098120(this: usize) -> u32 {
    let obj80098120 = Obj80098120::at(this);
    let stored = obj80098120.member_ptr();
    (this as u32 + 0x40 == stored) as u32
}

/// Stores `this+0x40` at `this+0x7c`, then tail-dispatches its `+0x18` slot.
///
/// # Original (untabled)
/// - Address: `0x800981a0`, extent 28 bytes, ending at `0x800981b8`; no `functions.tsv` row.
/// - Observed: `addi r0,r3,0x40` / `stw r0,0x7c(r3)` / `mr r3,r0` /
///   `lwz r12,0x0(r3)` / `lwz r12,0x18(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// The embedded object at `this+0x40` must hold a readable vtable.
///
/// # Confidence
/// high - all seven instructions are literal.
pub unsafe fn claim_member_800981a0(this: usize) -> u32 {
    let obj80098120 = Obj80098120::at(this);
    let member = this + 0x40;
    obj80098120.set_member_ptr(member as u32);
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Loads `this+0x7c` and tail-dispatches its vtable entry `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80098290`, extent 20 bytes, ending at `0x800982a0`; no `functions.tsv` row.
/// - Observed: `lwz r3,0x7c(r3)` / `lwz r12,0x0(r3)` / `lwz r12,0x20(r12)` /
///   `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x7c` must hold a readable object whose vtable has `+0x20`.
///
/// # Confidence
/// high - the five instructions are literal.
pub unsafe fn forward_member7c_vslot20_80098290(this: usize) -> u32 {
    let obj80098120 = Obj80098120::at(this);
    let member = obj80098120.member_ptr() as usize;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_MGR_GET_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Loads `this+0x7c` and tail-dispatches its vtable entry `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x800982b0`, extent 20 bytes, ending at `0x800982c0`; no `functions.tsv` row.
/// - Observed: `lwz r3,0x7c(r3)` / `lwz r12,0x0(r3)` / `lwz r12,0x24(r12)` /
///   `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x7c` must hold a readable object whose vtable has `+0x24`.
///
/// # Confidence
/// high - the five instructions are literal.
pub unsafe fn forward_member7c_vslot24_800982b0(this: usize) -> u32 {
    let obj80098120 = Obj80098120::at(this);
    let member = obj80098120.member_ptr() as usize;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_MGR_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800982d0`, extent 16 bytes, ending at `0x800982dc`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot0c_800982d0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// `li r3,6; blr` constant-return leaf.
///
/// # Original (untabled)
/// - Address: `0x8009a150`, extent 8 bytes, ending at `0x8009a154`; no `functions.tsv` row.
/// - Observed: `li r3,6` / `blr`.
///
/// # Returns
/// `6` in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn return_6_8009a150() -> u32 { 6 }

/// `li r3,6; blr` constant-return leaf.
///
/// # Original (untabled)
/// - Address: `0x8009a160`, extent 8 bytes, ending at `0x8009a164`; no `functions.tsv` row.
/// - Observed: `li r3,6` / `blr`.
///
/// # Returns
/// `6` in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn return_6_8009a160() -> u32 { 6 }

/// `li r3,6; blr` constant-return leaf.
///
/// # Original (untabled)
/// - Address: `0x8009a170`, extent 8 bytes, ending at `0x8009a174`; no `functions.tsv` row.
/// - Observed: `li r3,6` / `blr`.
///
/// # Returns
/// `6` in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn return_6_8009a170() -> u32 { 6 }

/// `li r3,6; blr` constant-return leaf.
///
/// # Original (untabled)
/// - Address: `0x8009a180`, extent 8 bytes, ending at `0x8009a184`; no `functions.tsv` row.
/// - Observed: `li r3,6` / `blr`.
///
/// # Returns
/// `6` in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn return_6_8009a180() -> u32 { 6 }

/// `li r3,6; blr` constant-return leaf.
///
/// # Original (untabled)
/// - Address: `0x8009a190`, extent 8 bytes, ending at `0x8009a194`; no `functions.tsv` row.
/// - Observed: `li r3,6` / `blr`.
///
/// # Returns
/// `6` in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn return_6_8009a190() -> u32 { 6 }

/// `li r3,6; blr` constant-return leaf.
///
/// # Original (untabled)
/// - Address: `0x8009a1a0`, extent 8 bytes, ending at `0x8009a1a4`; no `functions.tsv` row.
/// - Observed: `li r3,6` / `blr`.
///
/// # Returns
/// `6` in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn return_6_8009a1a0() -> u32 { 6 }

/// `li r3,6; blr` constant-return leaf.
///
/// # Original (untabled)
/// - Address: `0x8009a1b0`, extent 8 bytes, ending at `0x8009a1b4`; no `functions.tsv` row.
/// - Observed: `li r3,6` / `blr`.
///
/// # Returns
/// `6` in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn return_6_8009a1b0() -> u32 { 6 }

/// Tail-dispatches vtable entry `+0x10` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800b1980`, extent 16 bytes, ending at `0x800b198c`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot10_800b1980(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800b2020`, extent 16 bytes, ending at `0x800b202c`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot18_800b2020(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800b27f0`, extent 16 bytes, ending at `0x800b27fc`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot0c_800b27f0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-calls `0x8000F320(this)`.
///
/// # Original (untabled)
/// - `0x80083480`, extent 4 bytes, the single `b 0x8000F320`.
/// - observed: unconditional tail branch.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_to_reset_on_change_80083480(this: usize) -> u32 {
    crate::platform::call1(0x8000_F320, this as u32)
}

/// Tail-calls `0x8008A380(this, *(this + 0x10), 1)`.
///
/// # Original (untabled)
/// - `0x8008A370`, extent 12 bytes, ending at `b 0x8008A380` at `0x8008A378`.
/// - observed: `lwz r4,0x10(r3); li r5,1; b 0x8008A380`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn capture_with_current_mode_8008a370(this: usize) -> u32 {
    let d_capture = DCapture::at(this);
    let arg = d_capture.mode();
    crate::platform::call3(0x8008_A380, this as u32, arg, 1)
}

/// Returns if `+0x08` is null, else tail-calls the function pointer there.
///
/// # Original (untabled)
/// - `0x8008A690`, extent 20 bytes, ending at `bcctr 20,0` at `0x8008A6A0`.
/// - observed: `lwz r12,0x8(r3); cmpi r12,0; bclr 12,2` (beqlr),
///   `mtspr ctr,r12; bcctr`.
///
/// # Returns
/// The callee's `r3`, or unchanged `this` when the slot is null.
///
/// # Confidence
/// high - literal.
pub unsafe fn call_optional_callback_08_8008a690(this: usize) -> u32 {
    let obj8008a690 = Obj8008a690::at(this);
    let function = obj8008a690.unk_8() as usize;
    if function == 0 {
        return this as u32;
    }
    crate::platform::call1(function, this as u32)
}

/// Returns if `+0x0C` is null, else tail-calls the function pointer there.
///
/// # Original (untabled)
/// - `0x8008A6B0`, extent 20 bytes, ending at `bcctr 20,0` at `0x8008A6C0`.
/// - observed: `lwz r12,0xc(r3); cmpi r12,0; bclr 12,2` (beqlr),
///   `mtspr ctr,r12; bcctr`.
///
/// # Returns
/// The callee's `r3`, or unchanged `this` when the slot is null.
///
/// # Confidence
/// high - literal.
pub unsafe fn call_optional_callback_0c_8008a6b0(this: usize) -> u32 {
    let obj8008a6b0 = Obj8008a6b0::at(this);
    let function = obj8008a6b0.unk_c() as usize;
    if function == 0 {
        return this as u32;
    }
    crate::platform::call1(function, this as u32)
}

/// Forwards to `vtable[0x10]` of the holder at `+0x08`, passing `this + 0x08`.
///
/// # Original (untabled)
/// - `0x8008A770`, extent 16 bytes, ending at `bcctr 20,0` at `0x8008A77C`.
/// - observed: `lwzu r12,0x8(r3); lwz r12,0x10(r12); mtspr ctr,r12; bcctr`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_subobject08_vslot10_8008a770(this: usize) -> u32 {
    let object = this + 8;
    let holder = crate::platform::read_u32(object) as usize;
    let holder_view = Obj8008a770::at(holder);
    let method = holder_view.unk_10() as usize;
    crate::platform::call1(method, object as u32)
}

/// Forwards to `vtable[0x20]` of `this`.
///
/// # Original (untabled)
/// - `0x8008B0F0`, extent 16 bytes, ending at `bcctr 20,0` at `0x8008B0FC`.
/// - observed: `lwz r12,0(r3); lwz r12,0x20(r12); mtspr ctr,r12; bcctr`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn dispatch_own_vslot20_8008b0f0(this: usize) -> u32 {
    let vtable = crate::platform::read_u32(this) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::M3D_SCN_LEAF_DRAW_CAPTURED_TEXTURE) as usize;
    crate::platform::call1(method, this as u32)
}

/// Forwards to `vtable[0x20]` of `this`.
///
/// # Original (untabled)
/// - `0x8008B510`, extent 16 bytes, ending at `bcctr 20,0` at `0x8008B51C`.
/// - observed: byte-identical to [`dispatch_own_vslot20_8008b0f0`].
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn dispatch_own_vslot20_8008b510(this: usize) -> u32 {
    let vtable = crate::platform::read_u32(this) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::M3D_SCN_LEAF_DRAW_CAPTURED_TEXTURE) as usize;
    crate::platform::call1(method, this as u32)
}

/// Returns `0`.
///
/// # Original (untabled)
/// - `0x8008F600`, extent 8 bytes, ending at `bclr 20,0` at `0x8008F604`.
/// - observed: `li r3,0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - literal.
pub unsafe fn return_0_8008f600() -> u32 {
    0
}

/// Returns the word at `+0x70`.
///
/// # Original (untabled)
/// - `0x8008F750`, extent 8 bytes, ending at `bclr 20,0` at `0x8008F754`.
/// - observed: `lwz r3,0x70(r3)`.
///
/// # Returns
/// `*(u32*)(this + 0x70)`.
///
/// # Confidence
/// high - literal.
pub unsafe fn get_unk_70_8008f750(this: usize) -> u32 {
    let obj8008f750 = Obj8008f750::at(this);
    obj8008f750.unk_70()
}

/// Stores `0` through the `r4` pointer.
///
/// # Original (untabled)
/// - `0x80098220`, extent 12 bytes, ending at `bclr 20,0` at `0x80098228`.
/// - observed: `li r0,0; stw r0,0(r4)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal.
pub unsafe fn clear_word_80098220(_this: usize, out: usize) {
    crate::platform::write_u32(out, 0);
}

/// Forwards through the object at `this + 8` to vtable slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80098230`, extent `0x80098230..0x8009824C` (28 bytes), ending at
///   the `bcctr` at `0x80098248`; the preceding word is zero.
/// - Observed: `mr r4,r3`; `lwz r3,0x8(r3)`; `lwz r4,0x4(r4)`; `lwz r12,0(r3)`;
///   `lwz r12,0x28(r12)`; `mtspr ctr,r12`; `bcctr`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - the two loads, the slot word and the tail branch are literal.
pub unsafe fn forward_member08_vslot28_with_arg04_80098230(this: usize) -> u32 {
    let obj80098230 = Obj80098230::at(this);
    let object = obj80098230.unk_8() as usize;
    let argument = obj80098230.unk_4();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_F_STATE_ID_INITIALIZE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Forwards through the object at `this + 8` to vtable slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80098250`, extent `0x80098250..0x8009826C` (28 bytes), ending at
///   the `bcctr` at `0x80098268`; the preceding word is zero.
/// - Observed: same shape as `0x80098230` with `lwz r12,0x2c(r12)`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - only the slot offset differs from the neighbouring thunk.
pub unsafe fn forward_member08_vslot2c_with_arg04_80098250(this: usize) -> u32 {
    let obj80098250 = Obj80098250::at(this);
    let object = obj80098250.unk_8() as usize;
    let argument = obj80098250.unk_4();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_F_STATE_ID_EXECUTE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Forwards through the object at `this + 8` to vtable slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80098270`, extent `0x80098270..0x8009828C` (28 bytes), ending at
///   the `bcctr` at `0x80098288`; the preceding word is zero.
/// - Observed: same shape as `0x80098230` with `lwz r12,0x30(r12)`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - only the slot offset differs from the neighbouring thunk.
pub unsafe fn forward_member08_vslot30_with_arg04_80098270(this: usize) -> u32 {
    let obj80098270 = Obj80098270::at(this);
    let object = obj80098270.unk_8() as usize;
    let argument = obj80098270.unk_4();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_F_STATE_ID_FINALIZE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Tail-branches to `0x80197A70` with `r5` sign-extended.
///
/// # Original (untabled)
/// - Address: `0x8009A130`, extent `0x8009A130..0x8009A138` (8 bytes), ending at
///   the tail branch `b 0x80197A70`; the preceding word is zero.
/// - Observed: `extsh r5,r5`; `b 0x80197A70` (four-word entry, `r5` as `s16`).
///
/// # Returns
/// Whatever `0x80197A70` leaves in `r3`.
///
/// # Confidence
/// high - two literal instructions; the argument count comes from the callee's
/// prologue, which saves `r3`..`r6`.
pub unsafe fn forward_to_publish_cue_reuse_kind1_8009a130(a: u32, b: u32, c: i16, d: u32) -> u32 {
    crate::platform::call4(0x8019_7A70, a, b, c as u32, d)
}

/// Tail-branches to `0x80197650` with the three argument words unchanged.
///
/// # Original (untabled)
/// - Address: `0x8009A140`, extent `0x8009A140..0x8009A144` (4 bytes), a single
///   tail branch `b 0x80197650`; the preceding word is zero.
/// - Observed: the body is only `b 0x80197650`; the callee reads `r3`, `r4` and
///   `r5`.
///
/// # Returns
/// Whatever `0x80197650` leaves in `r3`.
///
/// # Confidence
/// high - one literal branch, argument count from the callee's prologue.
pub unsafe fn forward_to_publish_cue_first_free_8009a140(a: u32, b: u32, c: u32) -> u32 {
    crate::platform::call3(0x8019_7650, a, b, c)
}

/// Sets the `+0x524` mode byte and forwards to vtable slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x8009EBF0`, extent `0x8009EBF0..0x8009EC10` (32 bytes), ending at
///   the `bcctr` at `0x8009EC0C`; the preceding word is the `blr` at `0x8009EBEC`
///   and `0x8009EC10` is the next function's prologue.
/// - Observed: `li r0,0`; `stb r0,0x524(r3)`; `lis r4,0x8035`; `lwz r12,0x60(r3)`;
///   `addi r4,r4,31604` (`0x80357B74`); `lwz r12,0xd4(r12)`; `mtspr ctr,r12`;
///   `bcctr`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - the store, the vtable word and the argument address are literal.
pub unsafe fn clear_mode524_and_change_state_8009ebf0(this: usize) -> u32 {
    let obj8009ebf0 = Obj8009ebf0::at(this);
    obj8009ebf0.set_unk_524(0);
    let vtable = obj8009ebf0.unk_60() as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize;
    crate::platform::call2(method, this as u32, 0x8035_7B74)
}

/// Clears two flag bits and zeroes the `+0x175`, `+0x11C` and `+0xF4` fields.
///
/// # Original (untabled)
/// - Address: `0x8009EFD0`, extent `0x8009EFD0..0x8009EFF8` (40 bytes), ending at
///   the `bclr 20,0` at `0x8009EFF4`; the preceding word is zero.
/// - Observed: `lwz r5,0x178(r3)`; `li r4,-161` (`~0xA0`); `lfs f0,r2-0x6DC8`
///   (`0.0`); `li r0,0`; `and r4,r5,r4`; `stw r4,0x178(r3)`; `stb r0,0x175(r3)`;
///   `stfs f0,0x11C(r3)`; `stfs f0,0xF4(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the mask, the byte store and the two zero-float stores are literal; the
/// pool word at `r2 - 0x6DC8` (`0x8042C2B8`) is `0.0`.
pub unsafe fn reset_state_fields_8009efd0(this: usize) {
    let obj8009efd0 = Obj8009efd0::at(this);
    let flags = obj8009efd0.unk_178();
    obj8009efd0.set_unk_178(flags & !0xA0);
    obj8009efd0.set_unk_175(0);
    obj8009efd0.set_unk_11c(0.0);
    obj8009efd0.set_unk_f4(0.0);
}

/// Returns the constant `1`.
///
/// # Original (untabled)
/// - Address: `0x800A69F0`, extent `0x800A69F0..0x800A69F8` (8 bytes), ending at
///   the `bclr 20,0` at `0x800A69F4`; the preceding word is zero.
/// - Observed: `li r3,1`; `blr`.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_1_800a69f0() -> u32 {
    1
}

/// Reports whether the owner behind `context` is below the `+0xEC` threshold.
///
/// # Original (untabled)
/// - Address: `0x800B0800`, extent `0x800B0800..0x800B083C` (60 bytes), ending at
///   the `bclr 20,0` at `0x800B0838`; the preceding word is the `blr` at
///   `0x800B07FC`.
/// - Observed: `li r0,0`; `stw r0,0(r4)`; `lwz r3,0x8(r6)`; `lwz r3,0x4(r3)`;
///   `lwz r0,0x10D4(r3)`; `rlwinm. r0,r0,0,31,31`; `bc 4,2` (skip when bit 0 is
///   set); `lfs f1,0xEC(r3)`; `fcmpo` against the `0.0` pool word; `bc 4,0`
///   (skip when `f1 >= 0.0`); `li r0,1`; `stw r0,0(r4)`; `li r3,1`.
///
/// # Returns
/// `1` in every path.
///
/// # Confidence
/// high - the flag test, the float compare and the two stores are literal.
pub unsafe fn check_owner_falling_without_flag_800b0800(_this: usize, out: usize, _arg: u32, context: usize) -> u32 {
    let context_view = Obj800b0800Context::at(context);
    crate::platform::write_u32(out, 0);
    let inner = context_view.unk_8() as usize;
    let inner_view = Obj800b0800Inner::at(inner);
    let owner = inner_view.unk_4() as usize;
    let owner_view = Obj800b0800Owner::at(owner);
    let flags = owner_view.unk_10d4();
    if (flags & 1) == 0 && owner_view.unk_ec() < 0.0 {
        crate::platform::write_u32(out, 1);
    }
    1
}

/// Tail-branches to `0x800C9380` with `this + 4` and the `+0x22C` word.
///
/// # Original (untabled)
/// - Address: `0x800B21E0`, extent `0x800B21E0..0x800B21EC` (12 bytes), ending at
///   the tail branch `b 0x800C9380`; the preceding word is zero.
/// - Observed: `lwz r4,0x22C(r3)`; `addi r3,r3,4`; `b 0x800C9380`.
///
/// # Returns
/// `0x800C9380`'s result (the entry pointer it indexes).
///
/// # Confidence
/// high - three literal instructions.
pub unsafe fn dfukidashi_info_finalize_state_on_stage_start(this: usize) -> u32 {
    let obj800b21e0 = Obj800b21e0::at(this);
    let index = obj800b21e0.unk_22c();
    crate::platform::call2(0x800C_9380, (this + 4) as u32, index)
}

/// Reloads the `+0x220` table slot and re-arms the `+0x230` countdown.
///
/// # Original (untabled)
/// - Address: `0x800B21F0`, extent `0x800B21F0..0x800B2230` (64 bytes), ending at
///   the `bclr 20,0` at `0x800B222C`; the preceding word is the zero at
///   `0x800B21EC`.
/// - Observed: `lwz r0,0x220(r3)`; `lis r4,0x802F`; `addi r4,r4,2720`
///   (`0x802F0AA0`); `rlwinm r0,r0,2,0,29`; `lwzx r0,r4,r0`; `lwz r6,0x230(r3)`;
///   `lwz r5,0x228(r3)`; `stw r5,0x224(r3)`; `stw r0,0x234(r3)`; `bclr 12,0`
///   (return when `r6 < 0`); then `li r0,-1`; `stw r6,0x224(r3)`;
///   `stw r0,0x234(r3)`; `stw r0,0x230(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the table address, the shift and the signed early return are literal.
pub unsafe fn dfukidashi_info_initialize_state_move(this: usize) {
    let obj800b21f0 = Obj800b21f0::at(this);
    let mode = obj800b21f0.unk_220();
    let entry = crate::platform::read_u32(0x802F_0AA0usize + mode.wrapping_mul(4) as usize);
    let countdown = obj800b21f0.unk_230() as i32;
    let value = obj800b21f0.unk_228();
    obj800b21f0.set_unk_224(value);
    obj800b21f0.set_unk_234(entry);
    if countdown < 0 {
        return;
    }
    obj800b21f0.set_unk_224(countdown as u32);
    obj800b21f0.set_unk_234(0xFFFF_FFFF);
    obj800b21f0.set_unk_230(0xFFFF_FFFF);
}

/// Tail-branches to `0x800C92F0` with mode `6` and a null third word.
///
/// # Original (untabled)
/// - Address: `0x800B2440`, extent `0x800B2440..0x800B244C` (12 bytes), ending at
///   the tail branch `b 0x800C92F0`; the preceding word is zero.
/// - Observed: `li r4,6`; `li r5,0`; `addi r3,r3,4`; `b 0x800C92F0`.
///
/// # Returns
/// `0x800C92F0`'s result.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn dfukidashi_info_initialize_state_exit(this: usize) -> u32 {
    crate::platform::call3(0x800C_92F0, (this + 4) as u32, 6, 0)
}

/// Stores zero through the output pointer.
///
/// # Original (untabled)
/// - Address: `0x800B2780`, extent `0x800B2780..0x800B278C` (12 bytes), ending at
///   the `bclr 20,0` at `0x800B2788`; the preceding word is the `blr` at
///   `0x800B277C`.
/// - Observed: `li r0,0`; `stw r0,0(r4)`; `blr`; `r3` is untouched.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one store.
pub unsafe fn clear_word_800b2780(_this: usize, out: usize) {
    crate::platform::write_u32(out, 0);
}

/// Forwards through the object at `this + 8` to vtable slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x800B2790`, extent `0x800B2790..0x800B27AC` (28 bytes), ending at
///   the `bcctr` at `0x800B27A8`; the preceding word is the zero at `0x800B278C`.
/// - Observed: `mr r4,r3`; `lwz r3,0x8(r3)`; `lwz r4,0x4(r4)`; `lwz r12,0(r3)`;
///   `lwz r12,0x28(r12)`; `mtspr ctr,r12`; `bcctr`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - the thunk shape is identical to `0x80098230`.
pub unsafe fn forward_member08_vslot28_with_arg04_800b2790(this: usize) -> u32 {
    let obj800b2790 = Obj800b2790::at(this);
    let object = obj800b2790.unk_8() as usize;
    let argument = obj800b2790.unk_4();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_F_STATE_ID_INITIALIZE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Forwards through the object at `this + 8` to vtable slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x800B27B0`, extent `0x800B27B0..0x800B27CC` (28 bytes), ending at
///   the `bcctr` at `0x800B27C8`; the preceding word is zero.
/// - Observed: same shape as `0x800B2790` with `lwz r12,0x2c(r12)`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - only the slot offset differs.
pub unsafe fn forward_member08_vslot2c_with_arg04_800b27b0(this: usize) -> u32 {
    let obj800b27b0 = Obj800b27b0::at(this);
    let object = obj800b27b0.unk_8() as usize;
    let argument = obj800b27b0.unk_4();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_F_STATE_ID_EXECUTE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Forwards through the object at `this + 8` to vtable slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x800B27D0`, extent `0x800B27D0..0x800B27EC` (28 bytes), ending at
///   the `bcctr` at `0x800B27E8`; the preceding word is zero.
/// - Observed: same shape as `0x800B2790` with `lwz r12,0x30(r12)`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - only the slot offset differs.
pub unsafe fn forward_member08_vslot30_with_arg04_800b27d0(this: usize) -> u32 {
    let obj800b27d0 = Obj800b27d0::at(this);
    let object = obj800b27d0.unk_8() as usize;
    let argument = obj800b27d0.unk_4();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_F_STATE_ID_FINALIZE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Returns the constant `0`.
///
/// # Original (untabled)
/// - Address: `0x800B7EA0`, extent `0x800B7EA0..0x800B7EA8` (8 bytes), ending at
///   the `bclr 20,0` at `0x800B7EA4`; the preceding word is the `blr` at
///   `0x800B7E9C`.
/// - Observed: `li r3,0`; `blr`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_0_800b7ea0() -> u32 {
    0
}

/// Tail-branches to `0x800B9E40`.
///
/// # Original (untabled)
/// - Address: `0x800BA370`, extent `0x800BA370..0x800BA374` (4 bytes), a single
///   tail branch `b 0x800B9E40`; the preceding word is zero.
/// - Observed: the body is only `b 0x800B9E40`; the callee reads `r3`.
///
/// # Returns
/// Whatever `0x800B9E40` leaves in `r3`.
///
/// # Confidence
/// high - one literal branch.
pub unsafe fn iggy_wan_kusari_execute_state_tight(this: usize) -> u32 {
    crate::platform::call1(0x800B_9E40, this as u32)
}

/// Tail-branches to `0x800B9FC0`.
///
/// # Original (untabled)
/// - Address: `0x800BA3A0`, extent `0x800BA3A0..0x800BA3A4` (4 bytes), a single
///   tail branch `b 0x800B9FC0`; the preceding word is zero.
/// - Observed: the body is only `b 0x800B9FC0`; the callee reads `r3`.
///
/// # Returns
/// Whatever `0x800B9FC0` leaves in `r3`.
///
/// # Confidence
/// high - one literal branch.
pub unsafe fn iggy_wan_kusari_execute_state_release(this: usize) -> u32 {
    crate::platform::call1(0x800B_9FC0, this as u32)
}

/// Stage-block render pass: reprograms the GX state, loads the display object's
/// world matrix, then draws two quads through rotation matrices built from the
/// static stage-block descriptor, and frees the display block.
///
/// # Original (untabled)
/// - Address: `0x8008B520`, extent `784` bytes, ending at the `bclr 20,0` at `0x8008B82C`.
/// - Observed: `0x802C17E0(0,1,0)`, `0x802C3000(1)`, `0x801C86C0(4,0,0,7,0)`,
///   `0x801C8EB0(0)`; `inner = [[this+8]+0xC]`, `inner[9] = 1`; the world matrix
///   from `0x802C0BA0(inner, r1+0x30)` is loaded with `0x801C7130(...,1,1)` and
///   `0x801C74C0(...,0)`; seven more GX-state calls; then twice
///   `0x8008A090(r1+0xB0, descriptor+0x18)` / `0x8008A090(r1+0xB0,
///   descriptor+0x1C)` followed by
///   `0x8000EF20(0, matrix, pair_a, pair_b, -6900.0f)` then
///   `0x8000EF20(0, matrix, pair_a, pair_b, -6890.0f)`, `pair_a` being the
///   block-A pair and `pair_b` the block-B pair; finally `0x802D3370(inner)`
///   and `[[this+8]+0xC] = 0`.
/// - Table: the word at `0x80310CF0` in `.data` is exactly `0x8008B520`, in the
///   same run as the sibling drawers `0x8008B510` (`0x80310CE8`), `0x8008BFB0`
///   (`0x80310CEC`), `0x8008B2F0` (`0x80310D0C`) and `0x8008B110`
///   (`0x80310D14`), so it is one entry of the stage model/draw table rather
///   than a vtable slot. It is the direct successor of the virtual tail
///   `0x8008B510` (`lwz r12,0(r3)`; `lwz r12,0x20(r12)`; `mtspr ctr,r12`;
///   `bcctr`), which is why it looks tabled but is not.
/// - Frame: `stwu r1,-0x120(r1)`; `addi r11,r1,0x110` plus `0x802DCD5C`
///   (`_savegpr_21`) saves `r21`..`r31` at `r1+0xE4..r1+0x10C`, and
///   `0x802DCDA8` (`_restgpr_21`) restores them at `0x8008B81C`; the `f64` copy
///   of `f31` sits at `r1+0x110` (`stfd`), its paired-single copy at `r1+0x118`
///   (`psq_st`), the LR at `r1+0x124` (the caller's `sp+4`).
/// - Stack slots: `r1+0x08` the word handed by address to `0x801C8430`;
///   `r1+0x20`/`r1+0x28` the two 2-word pairs of the first draw (`r6`/`r5`);
///   `r1+0x10`/`r1+0x18` the same two pairs of the second draw;
///   `r1+0x30` the 12-word matrix `0x802C0BA0` fills (`0x30..0x60`);
///   `r1+0x50` the 12-word matrix of the second draw (`0x50..0x80`, which
///   aliases the tail of that `0x30` matrix - the overlap is the original's);
///   `r1+0x80` the 12-word matrix of the first draw (`0x80..0xB0`); and
///   `r1+0xB0` the 12-word matrix `0x8008A090` rebuilds, used by both draws.
/// - Data: `r13` is the SDA base `0x8042F680` and `r2` the SDA2 base
///   `0x80433080`. The two lazily seeded blocks are BSS (no file bytes in
///   `work/main.elf`), so both flag bytes start at zero: block `A` at
///   `r13-0x5840` = `0x80429E40` (byte at `+0`, floats at `0x80429E48` /
///   `0x80429E4C`) and block `B` at `r13-0x5830` = `0x80429E50` (byte at `+0`,
///   floats at `0x80429E58` / `0x80429E5C`). The seed constants are
///   `r2-0x70D8` = `0x8042BFA8` = `0.0f` for `A` and `r2-0x70D0` = `0x8042BFB0`
///   = `1.0f` for `B`, both read verbatim from the ELF.
/// - Data: `0x800890E0` returns `0x80310A94` (`lis`/`addi` only), the shipped
///   stage-block descriptor; `+0x18` = `42.0f` and `+0x1C` = `40.6500015f` are
///   the only fields this function reads. The depths are `r2-0x708C` =
///   `0x8042BFF4` = `-6900.0f` and `r2-0x7088` = `0x8042BFF8` = `-6890.0f`.
/// - Callees whose role is not established: `0x802C17E0`, `0x802C3000`,
///   `0x801C86C0`, `0x801C8EB0`, `0x801C7130`, `0x801C74C0`, `0x801C82F0`,
///   `0x801C8370`, `0x801C8330`, `0x801C83D0`, `0x801C8430`, `0x801C8E70`,
///   `0x801C8DC0` (all pure setters, taken as literal argument lists, the same
///   way `stage_render_mode_a` in `src/game/stage.rs` takes them) and
///   `0x8008A090`, which builds the 0x30-byte matrix at its `r3` from the
///   descriptor and its single-precision argument (`0x802BFDA0` stores three
///   products of that argument at `+0x50..+0x58` of a local record, `0x802BFE10`
///   the argument at `+0x60`, and `0x801C0540` copies the composed matrix out).
///   `0x802D3370` is the memory manager's free-block routine (`src/runtime/cpp.rs`).
///
/// # Arguments
/// * `this` - incoming `r3`, the stage object: `+0x08` holds the display object,
///   whose `+0x0C` word is the draw block released at the end; `+0x10` is a word
///   passed by address to `0x801C8430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes GX render state, writes two global float pairs guarded by their own
/// flag bytes, draws two quads, frees `[[this+8]+0xC]` and clears that word.
///
/// # Safety
/// `this` must be the live stage object; `[this+8]` must be a readable display
/// object whose `+0x0C` word is either zero or a live heap block that may be
/// freed; `0x80429E40`/`0x80429E50` must be writable; the GX pipeline must be
/// initialised, since every `0x801C8xxx` call programs it.
///
/// # Confidence
/// high - all 196 instructions are literal: every call target, argument,
/// stack offset, flag test, constant address and store order is observed, and
/// the two seeding blocks and all four floats were read back from
/// `work/main.elf`. medium only for the roles of the unnamed GX setters, which
/// are taken as argument-register transcriptions.
pub unsafe fn draw_captured_texture_projected_quads_8008b520(this: usize) {
    let obj8008b520 = Obj8008b520::at(this);
    // 0x8008B538..0x8008B570: render-state prologue. // unknown: the two
    // 0x802C calls and every 0x801C8xxx call below are GX state setters; the
    // selectors are literal, the state names are not recoverable here.
    platform::call3(0x802C_17E0, 0, 1, 0);
    platform::call1(0x802C_3000, 1);
    platform::call5(0x801C_86C0, 4, 0, 0, 7, 0);
    platform::call1(0x801C_8EB0, 0);

    // 0x8008B578..0x8008B5B0: the display object's current draw block, flagged
    // live at +0x09, and its world matrix copied into r1+0x30 by 0x802C0BA0.
    let display = obj8008b520.unk_8();
    let display_view = Obj8008b520Display::at(display as usize);
    let inner = display_view.unk_c();
    let inner_view = EGGCpuTexture::at(inner as usize);
    inner_view.set_unk_9(1);
    let world = crate::platform::GuestLocal::at_frame_unwritten(0x30, [0u32; 12]);
    platform::call2(0x802C_0BA0, inner, world.as_mut_ptr() as u32);
    platform::call3(0x801C_7130, world.as_mut_ptr() as u32, 1, 1);
    platform::call2(0x801C_74C0, world.as_mut_ptr() as u32, 0);

    // 0x8008B5B0..0x8008B648: the remaining state, including the +0x10 word
    // handed over by address.
    platform::call5(0x801C_82F0, 0, 15, 15, 15, 2);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 4, 1, 7);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    let word = crate::platform::GuestLocal::at_frame(0x08, obj8008b520.unk_10());
    platform::call2(0x801C_8430, 1, word.as_ptr() as u32);
    platform::call3(0x801C_8E70, 1, 3, 0);
    platform::call4(0x801C_8DC0, 1, 4, 5, 0);

    // 0x8008B650..0x8008B66C: block A (`r13-0x5840`) seeded with 0.0f on both
    // floats the first time the flag byte is seen clear. The two stores are
    // `stfs f0,(r3)` then `stfs f0,0x4(r3)` with `r3 = r13-0x5838`.
    if platform::read_u8(0x8042_9E40) == 0 {
        let zero = platform::read_f32(0x8042_BFA8); // 0.0f
        platform::write_f32(0x8042_9E48, zero);
        platform::write_f32(0x8042_9E4C, zero);
        platform::write_u8(0x8042_9E40, 1);
    }

    // 0x8008B670..0x8008B690: block B (`r13-0x5830`) seeded with 1.0f. The two
    // `stfs` print as `stfs r0` in the dump, but D-form names the float
    // register: they are `stfs f0`. `li r0,1` only feeds the flag store.
    if platform::read_u8(0x8042_9E50) == 0 {
        let one = platform::read_f32(0x8042_BFB0); // 1.0f
        platform::write_f32(0x8042_9E58, one);
        platform::write_f32(0x8042_9E5C, one);
        platform::write_u8(0x8042_9E50, 1);
    }

    // 0x8008B694..0x8008B6A4: the first rotation matrix, from descriptor
    // +0x18 (42.0f), built at r1+0xB0.
    let get_descriptor = crate::platform::guest_fn!(0x8008_90E0, fn() -> u32);
    let build_matrix = crate::platform::guest_fn!(0x8008_A090, fn(u32, f32));
    let matrix = crate::platform::GuestLocal::at_frame_unwritten(0xB0, [0u32; 12]);
    build_matrix(
        matrix.as_mut_ptr() as u32,
        platform::read_f32(get_descriptor() as usize + 0x18),
    );

    // 0x8008B6A8..0x8008B738: block B's pair to r1+0x20, block A's pair to
    // r1+0x28 (stored in that order), then the twelve matrix words to r1+0x80.
    let mut pair_hi = crate::platform::GuestLocal::at_frame(0x20, [0u32; 2]);
    pair_hi[0] = platform::read_u32(0x8042_9E58);
    pair_hi[1] = platform::read_u32(0x8042_9E5C);
    let mut pair_lo = crate::platform::GuestLocal::at_frame(0x28, [0u32; 2]);
    pair_lo[0] = platform::read_u32(0x8042_9E48);
    pair_lo[1] = platform::read_u32(0x8042_9E4C);
    let mut first = crate::platform::GuestLocal::at_frame(0x80, [0u32; 12]);
    for i in 0..12usize {
        first[i] = platform::read_u32(matrix.as_ptr() as usize + i * 4);
    }

    // 0x8008B73C: `0x8000EF20(0, matrix, pair_lo, pair_hi, -6900.0f)`; the
    // callee feeds `0x8000E910(0, 1, pair_lo, pair_hi)` and closes with
    // `0x801C47D0`/`0x801C9A80`/`0x8000EBF0`/`0x8000EDD0`.
    let draw = crate::platform::guest_fn!(0x8000_EF20, fn(u32, u32, u32, u32, f32));
    draw(
        0,
        first.as_mut_ptr() as u32,
        pair_lo.as_ptr() as u32,
        pair_hi.as_ptr() as u32,
        -6900.0,
    );

    // 0x8008B740..0x8008B760: the second rotation matrix, from descriptor
    // +0x1C (40.6500015f), rebuilt in the same r1+0xB0 slot.
    build_matrix(
        matrix.as_mut_ptr() as u32,
        platform::read_f32(get_descriptor() as usize + 0x1C),
    );
    platform::call3(0x801C_8E70, 1, 6, 0);

    // 0x8008B764..0x8008B7F4: the pairs now live at r1+0x10 (block B) and
    // r1+0x18 (block A), the matrix at r1+0x50.
    let mut pair_hi_b = crate::platform::GuestLocal::at_frame(0x10, [0u32; 2]);
    pair_hi_b[0] = platform::read_u32(0x8042_9E58);
    pair_hi_b[1] = platform::read_u32(0x8042_9E5C);
    let mut pair_lo_b = crate::platform::GuestLocal::at_frame(0x18, [0u32; 2]);
    pair_lo_b[0] = platform::read_u32(0x8042_9E48);
    pair_lo_b[1] = platform::read_u32(0x8042_9E4C);
    let mut second = crate::platform::GuestLocal::at_frame(0x50, [0u32; 12]);
    for i in 0..12usize {
        second[i] = platform::read_u32(matrix.as_ptr() as usize + i * 4);
    }

    // 0x8008B7F8: `0x8000EF20(0, matrix, pair_lo, pair_hi, -6890.0f)`.
    draw(
        0,
        second.as_mut_ptr() as u32,
        pair_lo_b.as_ptr() as u32,
        pair_hi_b.as_ptr() as u32,
        -6890.0,
    );

    // 0x8008B7FC..0x8008B80C: free the draw block and drop the display
    // object's pointer to it (the word is re-read from memory, not the cached
    // `display` register).
    platform::call1(0x802D_3370, inner);
    platform::write_u32(obj8008b520.unk_8() as usize + 0x0C, 0);
}


/// Tail-dispatches `vtable[0x20]` of the object at `this` (no adjustor).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8008B100`.
/// - Address: `0x8008B100`, extent `0x10` bytes, ending at the `bcctr 20,0` at
///   `0x8008B10C`; the next word (`0x8008B110`, `stwu`) starts a real body, so
///   there is no data-word site.
/// - Observed: `lwz r12,0x0(r3)` takes the vtable straight from the receiver,
///   `lwz r12,0x20(r12)` the slot, then `mtspr ctr` / `bcctr`. Unlike the
///   `lwzu` family there is no this-adjustment.
///
/// # Arguments
/// * `this` - object whose first word is the vtable.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn dispatch_own_vslot20_8008b100(this: u32) -> u32 {
    let vtable = crate::platform::read_u32(this as usize);
    crate::platform::call1(
        crate::platform::read_u32(vtable as usize + crate::game::vslot::M3D_SCN_LEAF_DRAW_CAPTURED_TEXTURE) as usize,
        this,
    )
}

/// Tail-dispatches slot `+0x10` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x800982E0`, extent `0x800982E0..0x800982F0` (16 bytes), ending at
///   the `bcctr 20,0` at `0x800982EC`; the preceding word is the `bcctr` ending the
///   `+0xC` sibling at `0x800982DC`.
/// - Data word: `0x80311F08`, the `+0x10` slot of the table at `0x80311EF8` (copy at
///   `0x80311F38`).
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x10(r12)`; `mtspr ctr,r12`;
///   `bcctr`. The `lwzu` leaves `r3 = this + 0x18`, so the member is the receiver;
///   `r4` and up pass through untouched.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions; receiver and slot offset explicit.
pub unsafe fn forward_member18_vslot10_800982e0(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(method, member as u32)
}

/// Tail-dispatches slot `+0x14` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x800982F0`, extent `0x800982F0..0x80098300` (16 bytes), ending at
///   the `bcctr 20,0` at `0x800982FC`; the preceding word is the `bcctr` at
///   `0x800982EC`.
/// - Data word: `0x80311F0C`, the `+0x14` slot of the table at `0x80311EF8` (copy at
///   `0x80311F3C`).
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x14(r12)`; `mtspr ctr,r12`;
///   `bcctr`; only the slot offset differs from `0x800982E0`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_member18_vslot14_800982f0(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(method, member as u32)
}

/// Tail-dispatches slot `+0x18` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x80098300`, extent `0x80098300..0x80098310` (16 bytes), ending at
///   the `bcctr 20,0` at `0x8009830C`; the preceding word is the `bcctr` at
///   `0x800982FC`.
/// - Data word: `0x80311F10`, the `+0x18` slot of the table at `0x80311EF8` (copy at
///   `0x80311F40`).
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x18(r12)`; `mtspr ctr,r12`;
///   `bcctr`; only the slot offset differs from `0x800982E0`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_member18_vslot18_80098300(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(method, member as u32)
}

/// Tail-dispatches slot `+0x1C` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x80098310`, extent `0x80098310..0x80098320` (16 bytes), ending at
///   the `bcctr 20,0` at `0x8009831C`; the preceding word is the `bcctr` at
///   `0x8009830C`.
/// - Data word: `0x80311F14`, the `+0x1C` slot of the table at `0x80311EF8` (copy at
///   `0x80311F44`).
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x1C(r12)`; `mtspr ctr,r12`;
///   `bcctr`; only the slot offset differs from `0x800982E0`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_member18_vslot1c_80098310(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(method, member as u32)
}

/// Tail-dispatches slot `+0x20` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x80098320`, extent `0x80098320..0x80098330` (16 bytes), ending at
///   the `bcctr 20,0` at `0x8009832C`; the preceding word is the `bcctr` at
///   `0x8009831C`.
/// - Data word: `0x80311F18`, the `+0x20` slot of the table at `0x80311EF8` (copy at
///   `0x80311F48`).
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x20(r12)`; `mtspr ctr,r12`;
///   `bcctr`; only the slot offset differs from `0x800982E0`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_member18_vslot20_80098320(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call1(method, member as u32)
}

/// Tail-dispatches slot `+0x24` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x80098330`, extent `0x80098330..0x80098340` (16 bytes), ending at
///   the `bcctr 20,0` at `0x8009833C`; the preceding word is the `bcctr` at
///   `0x8009832C`.
/// - Data word: `0x80311F1C`, the `+0x24` slot of the table at `0x80311EF8` (copy at
///   `0x80311F4C`).
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x24(r12)`; `mtspr ctr,r12`;
///   `bcctr`; only the slot offset differs from `0x800982E0`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_member18_vslot24_80098330(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(method, member as u32)
}

/// Tail-dispatches slot `+0x2C` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x80098340`, extent `0x80098340..0x80098350` (16 bytes), ending at
///   the `bcctr 20,0` at `0x8009834C`; the preceding word is the `bcctr` at
///   `0x8009833C`.
/// - Data word: `0x80311F24`, the `+0x2C` slot of the table at `0x80311EF8` (copy at
///   `0x80311F54`); this run of thunks has no `+0x28` entry, that slot holding
///   `0x80029590`.
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x2C(r12)`; `mtspr ctr,r12`;
///   `bcctr`; the next word is the `lis r3,0x8037` of `0x80098350`, so the extent
///   stops here.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions plus the following prologue word.
pub unsafe fn forward_member18_vslot2c_80098340(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(method, member as u32)
}

/// Returns the constant `0`.
///
/// # Original (untabled)
/// - Address: `0x800993A0`, extent `0x800993A0..0x800993A8` (8 bytes), ending at
///   the `bclr 20,0` at `0x800993A4`; the preceding word is the `blr` at
///   `0x8009939C`.
/// - Data word: `0x803123F0`.
/// - Observed: `li r3,0`; `bclr 20,0`. No register is read.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one immediate load and a return.
pub unsafe fn return_0_800993a0() -> u32 {
    0
}

/// Returns the constant `1`.
///
/// # Original (untabled)
/// - Address: `0x8009A1C0`, extent `0x8009A1C0..0x8009A1C8` (8 bytes), ending at
///   the `bclr 20,0` at `0x8009A1C4`; the preceding word is the `blr` at
///   `0x8009A1BC` (the `8009A1B0` getter returning `6`).
/// - Data word: `0x803123B4`, also `0x80312BAC`.
/// - Observed: `li r3,1`; `bclr 20,0`. No register is read.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - one immediate load and a return.
pub unsafe fn return_1_8009a1c0() -> u32 {
    1
}

/// Tail-dispatches slot `+0x14` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x800B2800`, extent `0x800B2800..0x800B2810` (16 bytes), ending at
///   the `bcctr 20,0` at `0x800B280C`; the preceding word is the `bcctr` ending the
///   `+0xC` sibling at `0x800B27FC`.
/// - Data word: `0x8031537C`, the `+0x14` slot of the table at `0x80315368` (copy at
///   `0x803153AC`).
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x14(r12)`; `mtspr ctr,r12`;
///   `bcctr`. The receiver is `this + 0x18`; `r4` and up pass through untouched.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions; receiver and slot offset explicit.
pub unsafe fn forward_member18_vslot14_800b2800(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(method, member as u32)
}

/// Tail-dispatches slot `+0x1C` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x800B2810`, extent `0x800B2810..0x800B2820` (16 bytes), ending at
///   the `bcctr 20,0` at `0x800B281C`; the preceding word is the `bcctr` at
///   `0x800B280C`.
/// - Data word: `0x80315384`, the `+0x1C` slot of the table at `0x80315368` (copy at
///   `0x803153B4`); the skipped `+0x18` slot holds `0x800B2020`.
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x1C(r12)`; `mtspr ctr,r12`;
///   `bcctr`; only the slot offset differs from `0x800B2800`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_member18_vslot1c_800b2810(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(method, member as u32)
}

/// Tail-dispatches slot `+0x20` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x800B2820`, extent `0x800B2820..0x800B2830` (16 bytes), ending at
///   the `bcctr 20,0` at `0x800B282C`; the preceding word is the `bcctr` at
///   `0x800B281C`.
/// - Data word: `0x80315388`, the `+0x20` slot of the table at `0x80315368` (copy at
///   `0x803153B8`).
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x20(r12)`; `mtspr ctr,r12`;
///   `bcctr`; only the slot offset differs from `0x800B2800`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_member18_vslot20_800b2820(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call1(method, member as u32)
}

/// Tail-dispatches slot `+0x24` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x800B2830`, extent `0x800B2830..0x800B2840` (16 bytes), ending at
///   the `bcctr 20,0` at `0x800B283C`; the preceding word is the `bcctr` at
///   `0x800B282C`.
/// - Data word: `0x8031538C`, the `+0x24` slot of the table at `0x80315368` (copy at
///   `0x803153BC`).
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x24(r12)`; `mtspr ctr,r12`;
///   `bcctr`; only the slot offset differs from `0x800B2800`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_member18_vslot24_800b2830(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(method, member as u32)
}

/// Tail-dispatches slot `+0x28` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x800B2840`, extent `0x800B2840..0x800B2850` (16 bytes), ending at
///   the `bcctr 20,0` at `0x800B284C`; the preceding word is the `bcctr` at
///   `0x800B283C`.
/// - Data word: `0x80315390`, the `+0x28` slot of the table at `0x80315368` (copy at
///   `0x803153C0`).
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x28(r12)`; `mtspr ctr,r12`;
///   `bcctr`; only the slot offset differs from `0x800B2800`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_member18_vslot28_800b2840(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(method, member as u32)
}

/// Tail-dispatches slot `+0x2C` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x800B2850`, extent `0x800B2850..0x800B2860` (16 bytes), ending at
///   the `bcctr 20,0` at `0x800B285C`; the preceding word is the `bcctr` at
///   `0x800B284C`; the next word is the `stwu r1,-16(r1)` prologue of `0x800B2860`.
/// - Data word: `0x80315394`, the `+0x2C` slot of the table at `0x80315368` (copy at
///   `0x803153C4`).
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x2C(r12)`; `mtspr ctr,r12`;
///   `bcctr`; only the slot offset differs from `0x800B2800`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions plus the following prologue word.
pub unsafe fn forward_member18_vslot2c_800b2850(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(method, member as u32)
}
