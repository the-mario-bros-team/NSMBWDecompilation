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
//! destructor already staged here. Other Phase 1.5 lanes append their own
//! starts in the same range. The bodies use `r3` as the object, `r4` as
//! the caller's second word (usually a delete flag) and call their callees at
//! the original addresses, so no signature can drift.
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

use crate::platform;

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
pub unsafe fn fn_800866c0(this: u32, arg4: u32, arg5: u32) -> u32 {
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
pub unsafe fn fn_8008bf50(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
    }
    if deleting > 0 {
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
pub unsafe fn fn_8008bfc0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
    }
    if deleting > 0 {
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
pub unsafe fn fn_8008c030(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
    }
    if deleting > 0 {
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
pub unsafe fn fn_8008c0b0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A340, this.wrapping_add(8), 0xFFFF_FFFF);
        platform::call2(0x8016_A030, this, 0);
    }
    if deleting > 0 {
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
pub unsafe fn fn_8008c130(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
    }
    if deleting > 0 {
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
pub unsafe fn fn_8008fdb0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::write_u32(this as usize, 0x8032_9958);
        platform::call1(0x8016_D4B0, this);
        platform::call2(0x802D_7B20, this, 0);
    }
    if deleting > 0 {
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
pub unsafe fn fn_800903c0(this: u32) {
    let count = platform::read_u32(this as usize + 0x2D0);
    let mut index = 0u32;
    let mut object = this.wrapping_add(0x80);
    while index < count {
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
pub unsafe fn fn_80091170(this: u32) {
    platform::call1(0x8009_1660, this);
    let countdown = platform::read_u16(this as usize + 0x48).wrapping_sub(1);
    platform::write_u16(this as usize + 0x48, countdown);
    if countdown == 0 {
        platform::write_u32(this as usize + 0x50, 1);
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
pub unsafe fn fn_800911d0(this: u32) {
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
pub unsafe fn fn_80091230(this: u32) {
    let singleton = platform::call1(0x8016_A5D0, this);
    if platform::read_u32(this as usize + 0x74) != singleton {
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
///   four bits at `+0x60`; `rlwinm r0,r0,16,31,31` extracts source bit 15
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
pub unsafe fn fn_80091f60(this: u32) {
    let flags = platform::read_u32(this as usize + 0x44);
    platform::write_u32(this as usize + 0x60, flags & 0x0F);
    platform::write_u32(this as usize + 0x64, (flags >> 15) & 1);
    if platform::call1(0x8009_2030, this) != 0 {
        platform::write_u32(this as usize + 0x50, 1);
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
pub unsafe fn fn_80092cb0() {
    let buffer = platform::GuestLocal::at_frame(8, [0u8; 0x2E8]);
    let base = buffer.as_mut_ptr() as usize as u32;
    platform::call1(0x8001_4330, base);
    platform::call2(0x8001_4380, base, 0x1FF);
    platform::call0(0x8016_4F50);
    platform::call1(0x8024_D5E0, 0x7FF);
    let context = platform::read_u32(0x8042_9F7C);
    if platform::read_u8(context as usize + 0x0AFC) == 0 {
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
pub unsafe fn fn_80092e30(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
    }
    if deleting > 0 {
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
pub unsafe fn fn_800948f0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x802D_8950, this, 0);
    }
    if deleting > 0 {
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
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; `stw 0x8031FE14` at `+0`;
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
pub unsafe fn fn_80081e90(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        let base = this as usize;
        platform::write_u32(base, 0x8031_FE14);
        platform::call1(0x8008_2050, this);

        let manager = platform::read_u32(crate::game::stage::G_BG_MANAGER) as usize;
        if manager != 0 {
            if manager != 0 {
                let vtable = platform::read_u32(manager) as usize;
                platform::call2(platform::read_u32(vtable + 0x08) as usize, manager as u32, 1);
            }
        }

        let model = platform::read_u32(base + 0x94) as usize;
        let vtable = platform::read_u32(model) as usize;
        platform::call1(platform::read_u32(vtable + 0x1C) as usize, model as u32);
        platform::write_u32(base + 0x94, 0);
        platform::write_u32(crate::game::stage::G_BG_SCENE, 0);

        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}
