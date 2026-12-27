//! `0x80200000..0x8025FFFF` - Broadcom BTE Bluetooth host stack (staging).
//!
//! # Status: promoted; Phase 1.5 untabled staging appended
//!
//! All 20 functions translated by this lane now live in [`crate::runtime::bt`],
//! organised by Bluetooth layer (HID host, BTM, HCI, L2CAP, RFCOMM, utilities).
//! Those promoted bodies are not copied here: the crate keeps exactly one
//! implementation per original address (`docs/ORGANIZATION.md`).
//!
//! Phase 1.5 untabled `main.dol` starts are the exception documented at the end
//! of this header: they have no `functions.tsv` row, so they cannot be promoted
//! yet and stay in this address range lane as staging bodies.
//!
//! The machine-readable provenance is still
//! `ledger/agents/r80200_80260.csv` (rows now point at `src/runtime/bt.rs`),
//! and the lane status is `docs/COVERAGE_r80200_80260.md`.
//!
//! # What remains in the range
//!
//! 1168 of the 1188 eligible entries (size `>= 16` bytes) are still
//! untranslated. New translations belong in [`crate::runtime::bt`] while they
//! serve the Bluetooth stack; a helper that proves to belong elsewhere should
//! go to that semantic module directly and cite this range in its `# Original`
//! block.
//!
//! Highest-value next targets, from the coverage document:
//!
//! | Address | Size | Why |
//! |---|---:|---|
//! | `0x8020AC78` | 396 | HCI queue function used by all three translated builders; translating it names the `+2/+4` header fields and closes the packet path. |
//! | `0x80200310` | 788 | HID-host slot allocator + connect-complete path; defines the full `0x11C` slot layout. |
//! | `0x80200624` | 196 | Disconnect by `BD_ADDR`; counterpart of `btm_sec_delete_device`. |
//! | `0x8020E55C` | 176 | Worker called by the stored-link-key deletion path. |
//! | `0x80212810` | 144 | L2CAP deregistration worker behind `hidh_conn_dereg`. |
//! | `0x80214B5C` | 188 | Disconnect worker behind `btm_acl_device_down`. |
//! | `0x80218040` | 184 | PSM lookup used by `0x80212810`. |
//! | `0x8021CE04` | 176 | Only caller that appends the `rfc_calc_fcs` checksum byte. |
//! | `0x8023C280` | 908 | Only caller of `nw4r_g3d_detail_res_write_cp_cmd`; would identify the 6-byte record format. |
//! | `0x80251930` | 1308 | Only caller of `nw4r_g3d_g3_d_state_get_light_obj`; would identify the `0x803DFFB4` table. |
//!
//! Functions whose Ghidra body depends on `unaff_r13` stay untranslated until
//! the small-data-area base is recovered; encoding them now would guess an
//! address (see `docs/GLOSSARY.md`).
//!
//! # Phase 1.5 staging (untabled `main.dol` starts)
//!
//! Slice `work/phase15/slices/s14.tsv` adds five verified data-referenced
//! starts below (`0x8022A3C0`, `0x8022AF70`, `0x8022B020`, `0x8022B0A0`,
//! `0x80242E20`). They have no `functions.tsv` row, so they are staged here
//! with `# Original (untabled)` and no ledger row, `generated.rs` adapter or
//! `#[no_mangle]` symbol. Their callbacks and the `RLAN`/`RLPA`/`RLVI`/`RLVC`
//! tags suggest NW4R animation/layout code rather than the Bluetooth stack;
//! they move to [`crate::ui::lyt`] once their subsystem is settled.
//!
//! Slice `work/phase15/slices/s15.tsv` adds fifteen verified starts in
//! `0x80243250..0x8025A150` below (`release_if_nonnull_80243250` ... `send_code6_to_array_8025a150`). They keep
//! their `fn_<address>` names, carry `# Original (untabled)` and get no ledger
//! row, `generated.rs` adapter or `#[no_mangle]` symbol. See
//! `work/phase15/lane-P15.md`.
//!
//! Slice `work/phase15/refslices/r17.tsv` (lane P51) adds two unreferenced
//! `blr` leaves below (`noop_8020b2a0`, `noop_80210228`). Each is exactly four
//! bytes and no data word names it. The r17 `stwu` starts at
//! `0x8021328C..0x8021441C` were skipped: they are the state handlers of
//! `l2c_csm_execute`, an existing 4,916-byte body, reached by the `b` ladder at
//! `0x80213264`; see `work/phase15/lane-P51.md`.
//!
//! Slice `work/phase15/refslices/r19.tsv` (lane P53) adds eleven
//! unreferenced `stwu` bodies below (`set_offset_from_count_8022dea0` .. `free_list_nodes_80237570`). All four
//! `blr` starts in that slice were rejected as interior labels: `0x8022C144`
//! is the default arm of the return-value if-chain, and `0x8022C1E8`,
//! `0x8023341C`, `0x802357E4` are loop-exit epilogues of the preceding body.
//! The remaining thirteen `stwu` starts are larger state/format bodies left for
//! a later pass; see `work/phase15/lane-P53.md`.
//!
//! Slice `work/phase15/refslices/r21.tsv` (lane P55) adds eleven unreferenced
//! `blr` leaves below (`noop_8024b01c` .. `noop_80265464`). Each is exactly four
//! bytes, no data word names it and no direct branch targets it. The rest of
//! that slice was rejected: nine starts are interior return arms of jump-table
//! dispatchers or dead words an unconditional branch jumps over. The two
//! `stwu` starts (`0x8026E2B0`, `0x80271D20`) are above this range and live in
//! `r80260_802ed`; see `work/phase15/lane-P55.md`.
//!
//! # Evidence
//!
//! Ghidra exports for this range live in
//! `work/ghidra/main-gb/export/<addr>_<name>.c`; addresses are virtual
//! addresses of the unrelocated `main.dol` (image base `0x80004000`).

use crate::game::layouts::{TextRect};
use crate::game::layouts::{Obj8022e880Base, Obj8022e880Stream, Obj8022e9d0Base, Obj8022e9d0Stream, Obj8022f1f0Stream, Obj80231220Base, Obj80231220Stream, Obj80231370Base, Obj80231370Stream, Obj80242fc0Table, Obj8024d900Dest, Obj80259560Base, Obj8025a150Array, Obj8025a1e0Array, RecG3dBillboardColLenBase, RecP84CopyStreamCopy, RecP84CopyStreamThis, RecScnMdlSimpleCallbackVtbl, RecWriteTableRowDestination, RecWriteTableRowRow};
use crate::game::layouts::{Obj8021328c, Obj8021328cRcb, Obj8021328cRcbCur, Obj80213520, Obj80213690, Obj802137f8, Obj802137f8Record, Obj80213a3c, Obj80213a3cRecord, Obj80213c14, Obj80213fdc, Obj80213fdcCtx, Obj80214238, Obj8021441c, Obj8021ab38, Obj8021ad4c, Obj8021bde4, Obj80229240, Obj80229300, Obj8022dea0Table, Obj8022ed10Base, Obj8022f1f0, Obj80230840Table, Obj80231490Base, Obj802316b0Base, Obj80231b90, Obj80231b90Edges, Obj80238540, Obj8024d750PointPtr, Obj8024d750Vector, Obj8024ebd0, Obj8024f1a0, Obj8024f1a0Entry, Obj8024f1a0Table, Obj8024f4b0Base, Obj8024f4b0Dest, Obj8024f4b0TableEntry, Obj8024f8c0, Obj8024fbc0, RecG3dBillboardStoreBasis, RecLaneP116AxisMatrix, RecLaneP116AxisMatrixDest};
use crate::game::layouts::{L2capCcb, L2capLcb, Nw4rG3dAnmObj, Nw4rG3dG3dObj, Nw4rG3dResNode, Nw4rG3dScnGroup, Nw4rG3dScnMdlSimple, Nw4rUtCharWriter, Obj802294e0, Obj80229740, Obj80229bf0, Obj8022a280, Obj8022a3c0, Obj8022af70, Obj8022b020, Obj8022b0a0, Obj8022b1a0, Obj8022b1b0, Obj8022b1e0, Obj8022b1f0, Obj8022b200, Obj8022dea0, Obj8022ed10, Obj80230840, Obj80231490, Obj802316b0, Obj80235f50, Obj80236ce0, Obj8023f250, Obj8023f250Record, Obj802426d0, Obj802426d0Node, Obj80242df0, Obj80242e00, Obj80242e10, Obj80242e20, Obj80242eb0, Obj80242eb0Header, Obj80242fc0, Obj8024d750, Obj8024d8b0, Obj8024d900, Obj8024f4b0, Obj80257870, Obj802578b0, Obj80259560, Obj8025a150, Obj8025a1e0, Obj8025a280, Obj8025b3e0, RfcChan, RfcPort};
use crate::platform::{self, read_f32, read_u8, read_u16, read_u32, write_f32, write_u8, write_u16, write_u32, GuestLocal, call0, call1, call2, call3, call4, call5, call6, call7};

// ---------------------------------------------------------------------------
// 0x8022A3C0 - queue one buffer slice through 0x801CAA30
// ---------------------------------------------------------------------------

/// Rounds the requested slice against the object's base/cursor words and
/// submits it to `0x801CAA30`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022A3C0`; reached from the
///   data word at `0x8034CCA0`.
/// - Address: `0x8022A3C0`, extent 128 bytes, ending at the `bclr 20,0` at
///   `0x8022A43C`.
/// - Table: word at `0x8034CCA0` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `base = [this+0x14]`, `cursor = [this+0x18]`; round
///   `cursor + r5 + 31` and `base + 31` down to 32; when the first is above
///   the second replace `r5` with `(base - cursor + 31) & !31`; store `r6` at
///   `+0x0C`, `r7` at `+0x10`, byte `1` at `+0x6C`; call
///   `0x801CAA30(this+0x28, r4, r5, cursor, 0x80239ED0, [this+0x68])`;
///   return `result != 0`.
///
/// # Arguments
/// * `this` - object owning the slice state (r3).
/// * `arg4` - first forwarded word (r4).
/// * `arg5` - requested size before rounding (r5).
/// * `arg6`/`arg7` - stored at `+0x0C`/`+0x10` (r6/r7).
///
/// # Returns
/// `1` when `0x801CAA30` returns non-zero, else `0`.
///
/// # Confidence
/// medium - every mask, offset and store is literal; the `0/-1`-style result is
/// read as the boolean the original's zero test makes it.
pub unsafe fn read_dvd_slice_async_8022a3c0(this: u32, arg4: u32, arg5: u32, arg6: u32, arg7: u32) -> u32 {
    let obj8022a3c0 = Obj8022a3c0::at(this as usize);
    let base = obj8022a3c0.unk_14();
    let cursor = obj8022a3c0.cursor();
    let end_rounded = cursor.wrapping_add(arg5).wrapping_add(31) & !31;
    let base_rounded = base.wrapping_add(31) & !31;
    let size = if end_rounded > base_rounded {
        base.wrapping_sub(cursor).wrapping_add(31) & !31
    } else {
        arg5
    };
    obj8022a3c0.set_unk_c(arg6);
    obj8022a3c0.set_unk_10(arg7);
    obj8022a3c0.set_unk_6c(1);
    let result = platform::call6(
        0x801C_AA30,
        this.wrapping_add(0x28),
        arg4,
        size,
        cursor,
        0x8022_9ED0,
        obj8022a3c0.unk_68(),
    );
    (result != 0) as u32
}

// ---------------------------------------------------------------------------
// 0x8022AF70 - submit a callback into the +0xD8 queue
// ---------------------------------------------------------------------------

/// Resets the `+0xD8` queue, submits `(r4,r5)` through `0x801D8A60` and
/// records the outcome at `+0x16A`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022AF70`; reached from the
///   data words at `0x8034CD28` and `0x8034EF20`.
/// - Address: `0x8022AF70`, extent 164 bytes, ending at the `bclr 20,0` at
///   `0x8022B010`.
/// - Table: words at `0x8034CD28` and `0x8034EF20` (two pointer sites in slice
///   s14), role unknown.
/// - Observed: store `r6` at `+0x0C`, `r7` at `+0x10`, byte `1` at `+0x16A`;
///   `0x801D8BD0(this+0xD8,[this+0x18],0)`; then
///   `0x801D8A60(this+0xD8,r4,r5,0x8023A9C0,this+0x1C)`; `cntlzw`/`rlwinm`
///   turns `result == 0` into `1`; that path calls
///   `0x80229D60(this+0x14,r5)`, the other clears `+0x16A`; returns the flag.
///
/// # Arguments
/// * `this` - object owning the queue (r3).
/// * `arg4`/`arg5` - submitted words (r4/r5).
/// * `arg6`/`arg7` - stored at `+0x0C`/`+0x10` (r6/r7).
///
/// # Returns
/// `1` when `0x801D8A60` returns zero (success), else `0`.
///
/// # Confidence
/// medium - the queue offsets, both calls and the `cntlzw` zero test are
/// literal; failure is inferred from the cleared `+0x16A` flag.
pub unsafe fn read_nand_stream_async_8022af70(this: u32, arg4: u32, arg5: u32, arg6: u32, arg7: u32) -> u32 {
    let obj8022af70 = Obj8022af70::at(this as usize);
    obj8022af70.set_unk_c(arg6);
    obj8022af70.set_unk_10(arg7);
    obj8022af70.set_busy(1);
    platform::call3(
        0x801D_8BD0,
        this.wrapping_add(0xD8),
        obj8022af70.unk_18(),
        0,
    );
    let result = platform::call5(
        0x801D_8A60,
        this.wrapping_add(0xD8),
        arg4,
        arg5,
        0x8022_A9C0,
        this.wrapping_add(0x1C),
    );
    let ok = (result == 0) as u32;
    if ok != 0 {
        platform::call2(0x8022_9D60, this.wrapping_add(0x14), arg5);
    } else {
        obj8022af70.set_busy(0);
    }
    ok
}

// ---------------------------------------------------------------------------
// 0x8022B020 - submit a raw buffer into the +0xD8 queue
// ---------------------------------------------------------------------------

/// Resets the `+0xD8` queue and submits `(r4,r5)` through `0x801D8AE0`,
/// handing a positive result to `0x80229DD0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022B020`; reached from the
///   data word at `0x8034CD2C`.
/// - Address: `0x8022B020`, extent 124 bytes, ending at the `bclr 20,0` at
///   `0x8022B098`.
/// - Table: word at `0x8034CD2C` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `0x801D8BD0(this+0xD8,[this+0x18],0)`; `r31 = result =
///   0x801D8AE0(this+0xD8,r4,r5)`; a signed `bgt` on `r31` calls
///   `0x80229DD0(this+0x14,r31)`; the epilogue returns `r31`.
///
/// # Arguments
/// * `this` - object owning the queue (r3).
/// * `arg4`/`arg5` - submitted words (r4/r5).
///
/// # Returns
/// `0x801D8AE0`'s result (an error code or byte count).
///
/// # Confidence
/// high - the queue offsets, both calls and the signed test are literal.
pub unsafe fn write_nand_stream_8022b020(this: u32, arg4: u32, arg5: u32) -> u32 {
    let obj8022b020 = Obj8022b020::at(this as usize);
    platform::call3(
        0x801D_8BD0,
        this.wrapping_add(0xD8),
        obj8022b020.unk_18(),
        0,
    );
    let result = platform::call3(0x801D_8AE0, this.wrapping_add(0xD8), arg4, arg5);
    if (result as i32) > 0 {
        platform::call2(0x8022_9DD0, this.wrapping_add(0x14), result);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x8022B0A0 - submit a callback through 0x801D8B50
// ---------------------------------------------------------------------------

/// Resets the `+0xD8` queue, submits `(r4,r5)` through `0x801D8B50` and uses
/// the same zero-is-success convention as `0x8022AF70`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022B0A0`; reached from the
///   data word at `0x8034CD30`.
/// - Address: `0x8022B0A0`, extent 168 bytes, ending at the `bclr 20,0` at
///   `0x8022B144`.
/// - Table: word at `0x8034CD30` (single pointer site in slice s14), role
///   unknown.
/// - Observed: store `r6` at `+0x0C`, `r7` at `+0x10`, byte `1` at `+0x16A`;
///   `0x801D8BD0(this+0xD8,[this+0x18],0)`; then
///   `0x801D8B50(this+0xD8,r4,r5,0x8023A9C0,this+0x1C)`; a zero result calls
///   `0x80229DD0(this+0x14,r5)`, the non-zero path clears `+0x16A`; the
///   epilogue returns `result == 0`.
///
/// # Arguments
/// * `this` - object owning the queue (r3).
/// * `arg4`/`arg5` - submitted words (r4/r5).
/// * `arg6`/`arg7` - stored at `+0x0C`/`+0x10` (r6/r7).
///
/// # Returns
/// `1` when `0x801D8B50` returns zero, else `0`.
///
/// # Confidence
/// medium - the queue offsets, both calls and the `cntlzw` test are literal;
/// the two status conventions are inferred from the cleared `+0x16A` flag.
pub unsafe fn write_nand_stream_async_8022b0a0(this: u32, arg4: u32, arg5: u32, arg6: u32, arg7: u32) -> u32 {
    let obj8022b0a0 = Obj8022b0a0::at(this as usize);
    obj8022b0a0.set_unk_c(arg6);
    obj8022b0a0.set_unk_10(arg7);
    obj8022b0a0.set_busy(1);
    platform::call3(
        0x801D_8BD0,
        this.wrapping_add(0xD8),
        obj8022b0a0.unk_18(),
        0,
    );
    let result = platform::call5(
        0x801D_8B50,
        this.wrapping_add(0xD8),
        arg4,
        arg5,
        0x8022_A9C0,
        this.wrapping_add(0x1C),
    );
    if result == 0 {
        platform::call2(0x8022_9DD0, this.wrapping_add(0x14), arg5);
    } else {
        obj8022b0a0.set_busy(0);
    }
    (result == 0) as u32
}

// ---------------------------------------------------------------------------
// 0x80242E20 - advance one float state and change the actor state
// ---------------------------------------------------------------------------

/// Advances `+0x18` by `[+0x1C] * 1.0`, calls the `+0x28` function with three
/// floats and enters state 8.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80242E20`; reached from the
///   data word at `0x8034E1C4`.
/// - Address: `0x80242E20`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x80242EA0`.
/// - Table: word at `0x8034E1C4` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `f0 = 0.0` (`r2-0x4A90`); `f1 = [+0x1C]`; `fcmpu` returns
///   when they are equal; `f3 = [+0x18] + [+0x1C] * 1.0` (`r13-0x5C78`);
///   `r12 = [+0x28]`; `f1 = [+0x20]`, `f2 = [+0x24]`; `bcctr` with `r3 = this`
///   and the three floats; store the returned `f1` at `+0x18`; then call
///   virtual slot `+0x0C` with `r4 = 8`, `r5 = 0`, `r6 = 0`.
///
/// # Arguments
/// * `this` - object whose float state advances (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - both constants, the three float arguments and the state change are
/// literal; the meaning of the `+0x28` callback and of state 8 is inferred.
pub unsafe fn advance_anim_frame_80242e20(this: u32) {
    let obj80242e20 = Obj80242e20::at(this as usize);
    if obj80242e20.unk_1c() == 0.0 {
        return;
    }
    let rate = obj80242e20.unk_1c();
    let sum = obj80242e20.unk_18() + rate * 1.0;
    let method = obj80242e20.unk_28();
    let f1 = obj80242e20.unk_20();
    let f2 = obj80242e20.unk_24();
    let result =
        platform::guest_fn!(method as usize, fn(u32, f32, f32, f32) -> f32)(this, f1, f2, sum);
    obj80242e20.set_unk_18(result);
    let vtable = obj80242e20.unk_0();
    let slot = read_u32(vtable as usize + crate::game::vslot::NW4R_G3D_ANM_OBJ_VIS_RES_G3D_PROC);
    platform::call4(slot as usize, this, 8, 0, 0);
}
//
// # Phase 1.5 staging (untabled `main.dol` starts), continued
//
// The bodies below are pointer-table targets in `0x80242xxx..0x802678xx` with
// no `functions.tsv` row, so they are transcribed here rather than promoted.
// They keep their `fn_<address>` names, carry `# Original (untabled)` and get
// no ledger row, `generated.rs` adapter or `#[no_mangle]` symbol. Lane P15
// wrote the `0x80242xxx..0x8025Axxx` slice (see `work/phase15/lane-P15.md`);
// the `0x8025A1E0..0x80267890` bodies belong to a sibling lane.

// Lane P15 (s15, `0x80242xxx..0x8025Axxx`) note: these definitions were found
// by wave 226 as function starts with no `functions.tsv` row. They never get a
// ledger row; each carries `# Original (untabled)` and stays here until a
// subsystem owner promotes it.

/// Runs the `0x80249A70` destructor when `this` is non-null and returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80243250`.
/// - Address: `0x80243250`, extent `68` bytes, ending at the `bclr 20,0` at
///   `0x80243290`; three zero words follow.
/// - Table: slot `2` of `0x8034E1A8` (word at `0x8034E1B0`), role unknown.
/// - Observed: three redundant `cmpi r3,0` guards fold into one null test, then
///   `li r4,0` / `bl 0x80249A70(this,0)`; `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object destroyed through `0x80249A70`; may be null.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be an object accepted by `0x80249A70`.
///
/// # Confidence
/// high - the null guard, the call pair and the return of `r31` are literal.
pub unsafe fn release_if_nonnull_80243250(this: usize) -> usize {
    if this != 0 {
        platform::call2(0x8024_9A70, this as u32, 0);
    }
    this
}

/// Calls the `+0x14` virtual method and returns the word at `result + 4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802432A0`.
/// - Address: `0x802432A0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x802432CC`.
/// - Table: slot `4` of `0x8034E1EC` (word at `0x8034E1FC`), role unknown.
/// - Observed: `lwz r12,0(r3)` / `lwz r12,0x14(r12)` / `bcctrl 20,0` call the
///   vtable slot, then `addi r3,r3,4` biases the result before the epilogue.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x14` is called.
///
/// # Returns
/// The callee's `r3` plus `4`.
///
/// # Safety
/// `this` must carry a valid vtable, and its `+0x14` entry must return a
/// pointer that is safe to bias by four bytes.
///
/// # Confidence
/// medium - the vtable word, slot, call and bias are literal; the accessor's
/// purpose is inferred from the returned member pointer.
pub unsafe fn call_vslot14_plus4_802432a0(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::NW4R_G3D_ANM_OBJ_VIS_GET_TYPE_OBJ) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Runs the `0x80249A70` destructor when `this` is non-null and returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80243370`.
/// - Address: `0x80243370`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x802433AC`; three zero words follow.
/// - Table: slot `0` of `0x8034E310` (word at `0x8034E310`), role unknown.
/// - Observed: `cmpi r3,0` guards the body, `li r4,0` / `bl 0x80249A70(this,0)`
///   run the destructor, and `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object destroyed through `0x80249A70`; may be null.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be an object accepted by `0x80249A70`.
///
/// # Confidence
/// high - the null guard, the call pair and the return of `r31` are literal.
pub unsafe fn release_if_nonnull_80243370(this: usize) -> usize {
    if this != 0 {
        platform::call2(0x8024_9A70, this as u32, 0);
    }
    this
}

/// Calls the `+0x14` virtual method and returns the word at `result + 4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80244A30`.
/// - Address: `0x80244A30`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x80244A5C`.
/// - Table: slot `4` of `0x8034E2C0` (word at `0x8034E2D0`), role unknown.
/// - Observed: the same `lwz r12,0(r3)` / `0x14(r12)` / `bcctrl` accessor as
///   [`call_vslot14_plus4_802432a0`], with `addi r3,r3,4` after the call.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x14` is called.
///
/// # Returns
/// The callee's `r3` plus `4`.
///
/// # Safety
/// `this` must carry a valid vtable, and its `+0x14` entry must return a
/// pointer that is safe to bias by four bytes.
///
/// # Confidence
/// medium - identical instruction sequence to [`call_vslot14_plus4_802432a0`] at a different
/// table slot.
pub unsafe fn call_vslot14_plus4_80244a30(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::NW4R_G3D_ANM_OBJ_MAT_CLR_NODE_GET_TYPE_OBJ) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Calls the `+0x14` virtual method and returns the word at `result + 4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80244A70`.
/// - Address: `0x80244A70`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x80244A9C`.
/// - Table: slot `2` of `0x8034E310` (word at `0x8034E318`), role unknown.
/// - Observed: the same `lwz r12,0(r3)` / `0x14(r12)` / `bcctrl` accessor as
///   [`call_vslot14_plus4_802432a0`], with `addi r3,r3,4` after the call.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x14` is called.
///
/// # Returns
/// The callee's `r3` plus `4`.
///
/// # Safety
/// `this` must carry a valid vtable, and its `+0x14` entry must return a
/// pointer that is safe to bias by four bytes.
///
/// # Confidence
/// medium - identical instruction sequence to [`call_vslot14_plus4_802432a0`] at a different
/// table slot.
pub unsafe fn call_vslot14_plus4_80244a70(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::NW4R_G3D_ANM_OBJ_MAT_CLR_GET_TYPE_OBJ) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Runs the `0x80249A70` destructor when `this` is non-null and returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80244B40`.
/// - Address: `0x80244B40`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x80244B7C`; three zero words follow.
/// - Table: slot `0` of `0x8034E430` (word at `0x8034E430`), role unknown.
/// - Observed: `cmpi r3,0` guards the body, `li r4,0` / `bl 0x80249A70(this,0)`
///   run the destructor, and `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object destroyed through `0x80249A70`; may be null.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be an object accepted by `0x80249A70`.
///
/// # Confidence
/// high - the null guard, the call pair and the return of `r31` are literal.
pub unsafe fn release_if_nonnull_80244b40(this: usize) -> usize {
    if this != 0 {
        platform::call2(0x8024_9A70, this as u32, 0);
    }
    this
}

/// Calls the `+0x14` virtual method and returns the word at `result + 4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80246030`.
/// - Address: `0x80246030`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x8024605C`.
/// - Table: slot `4` of `0x8034E3E0` (word at `0x8034E3F0`), role unknown.
/// - Observed: the same `lwz r12,0(r3)` / `0x14(r12)` / `bcctrl` accessor as
///   [`call_vslot14_plus4_802432a0`], with `addi r3,r3,4` after the call.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x14` is called.
///
/// # Returns
/// The callee's `r3` plus `4`.
///
/// # Safety
/// `this` must carry a valid vtable, and its `+0x14` entry must return a
/// pointer that is safe to bias by four bytes.
///
/// # Confidence
/// medium - identical instruction sequence to [`call_vslot14_plus4_802432a0`] at a different
/// table slot.
pub unsafe fn call_vslot14_plus4_80246030(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::NW4R_G3D_ANM_OBJ_TEX_PAT_NODE_GET_TYPE_OBJ) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Calls the `+0x14` virtual method and returns the word at `result + 4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80246070`.
/// - Address: `0x80246070`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x8024609C`.
/// - Table: slot `2` of `0x8034E430` (word at `0x8034E438`), role unknown.
/// - Observed: the same `lwz r12,0(r3)` / `0x14(r12)` / `bcctrl` accessor as
///   [`call_vslot14_plus4_802432a0`], with `addi r3,r3,4` after the call.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x14` is called.
///
/// # Returns
/// The callee's `r3` plus `4`.
///
/// # Safety
/// `this` must carry a valid vtable, and its `+0x14` entry must return a
/// pointer that is safe to bias by four bytes.
///
/// # Confidence
/// medium - identical instruction sequence to [`call_vslot14_plus4_802432a0`] at a different
/// table slot.
pub unsafe fn call_vslot14_plus4_80246070(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::NW4R_G3D_ANM_OBJ_TEX_PAT_GET_TYPE_OBJ) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Runs the `0x80249A70` destructor when `this` is non-null and returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80246140`.
/// - Address: `0x80246140`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x8024617C`.
/// - Table: slot `0` of `0x8034E550` (word at `0x8034E550`), role unknown.
/// - Observed: `cmpi r3,0` guards the body, `li r4,0` / `bl 0x80249A70(this,0)`
///   run the destructor, and `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object destroyed through `0x80249A70`; may be null.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be an object accepted by `0x80249A70`.
///
/// # Confidence
/// high - the null guard, the call pair and the return of `r31` are literal.
pub unsafe fn release_if_nonnull_80246140(this: usize) -> usize {
    if this != 0 {
        platform::call2(0x8024_9A70, this as u32, 0);
    }
    this
}

/// Calls the `+0x14` virtual method and returns the word at `result + 4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80247680`.
/// - Address: `0x80247680`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x802476AC`.
/// - Table: slot `4` of `0x8034E500` (word at `0x8034E510`), role unknown.
/// - Observed: the same `lwz r12,0(r3)` / `0x14(r12)` / `bcctrl` accessor as
///   [`call_vslot14_plus4_802432a0`], with `addi r3,r3,4` after the call.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x14` is called.
///
/// # Returns
/// The callee's `r3` plus `4`.
///
/// # Safety
/// `this` must carry a valid vtable, and its `+0x14` entry must return a
/// pointer that is safe to bias by four bytes.
///
/// # Confidence
/// medium - identical instruction sequence to [`call_vslot14_plus4_802432a0`] at a different
/// table slot.
pub unsafe fn call_vslot14_plus4_80247680(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::NW4R_G3D_ANM_OBJ_TEX_SRT_NODE_GET_TYPE_OBJ) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Calls the `+0x14` virtual method and returns the word at `result + 4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802496A0`.
/// - Address: `0x802496A0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x802496CC`.
/// - Table: slot `4` of `0x8034E640` (word at `0x8034E650`), role unknown.
/// - Observed: the same `lwz r12,0(r3)` / `0x14(r12)` / `bcctrl` accessor as
///   [`call_vslot14_plus4_802432a0`], with `addi r3,r3,4` after the call.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x14` is called.
///
/// # Returns
/// The callee's `r3` plus `4`.
///
/// # Safety
/// `this` must carry a valid vtable, and its `+0x14` entry must return a
/// pointer that is safe to bias by four bytes.
///
/// # Confidence
/// medium - identical instruction sequence to [`call_vslot14_plus4_802432a0`] at a different
/// table slot.
pub unsafe fn call_vslot14_plus4_802496a0(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::NW4R_G3D_ANM_OBJ_CHR_NODE_GET_TYPE_OBJ) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Releases `this` through `0x802B9280` when it is non-null and `flag >= 0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8024D1D0`.
/// - Address: `0x8024D1D0`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x8024D20C`; three zero words follow.
/// - Table: slot `1` of `0x8034E710` (word at `0x8034E714`), role unknown.
/// - Observed: `cmpi r3,0` guards on `this`; `cmpi r4,0` plus `bc 4,1` skips
///   the release for a negative `flag`; `bl 0x802B9280` frees it, then
///   `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `flag` - `r4`; negative values suppress the release.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be an allocation owned by `0x802B9280`'s allocator.
///
/// # Confidence
/// high - the two guards, the release call and the return of `r31` are literal.
pub unsafe fn release_if_flagged_8024d1d0(this: usize, flag: i32) -> usize {
    if this != 0 && flag > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Clears three embedded quads and the three byte flags of a container.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8024D8B0`.
/// - Address: `0x8024D8B0`, extent `80` bytes, ending at the `bclr 20,0` at
///   `0x8024D8FC`; two zero words follow.
/// - Table: slot `2` of `0x8034E710` (word at `0x8034E718`), role unknown.
/// - Observed: `addi r3,r3,8` / `bl 0x801C04D0`, then the same quad reset at
///   `+0x38` and `+0x68`; `li r0,0` and three `stb` clear `+6`, `+5` and `+4`.
///
/// # Arguments
/// * `this` - container with quads at `+8`, `+0x38` and `+0x68`.
///
/// # Returns
/// Nothing; `r3` is left as the last quad reset's result.
///
/// # Safety
/// `this` must be a live object with writable quads at the three offsets and
/// writable flag bytes at `+4..+6`.
///
/// # Confidence
/// high - the three resets and the three byte stores are literal; the quads'
/// role as transforms is inferred from `0x801C04D0`.
pub unsafe fn reset_sub_matrices_8024d8b0(this: usize) {
    let obj8024d8b0 = Obj8024d8b0::at(this);
    platform::call1(0x801C_04D0, this.wrapping_add(8) as u32);
    platform::call1(0x801C_04D0, this.wrapping_add(0x38) as u32);
    platform::call1(0x801C_04D0, this.wrapping_add(0x68) as u32);
    obj8024d8b0.set_unk_6(0);
    obj8024d8b0.set_unk_5(0);
    obj8024d8b0.set_unk_4(0);
}

/// Restores the vtable, tears down the `+0xD4` child and destroys `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80258910`.
/// - Address: `0x80258910`, extent `132` bytes, ending at the `bclr 20,0` at
///   `0x80258990`; three zero words follow.
/// - Table: slot `0` of `0x8034E7D0` (word at `0x8034E7D0`), role unknown.
/// - Observed: stores the `0x8034E7F4` vtable at `+0`; `cmpi cr1,5` tests the
///   `+0xD4` child, `lbz +0xD9` must be `1`, and the child's vtable `+8` runs
///   with `r4=1`; finally `0x80249A70(this,0)` and `mr r3,r31`.
///
/// # Arguments
/// * `this` - object whose vtable and `+0xD4` child are released; may be null.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be the object type whose vtable is `0x8034E7F4`,
/// with a valid `+0xD4` child when that word is non-zero.
///
/// # Confidence
/// medium - every store, test and call is literal; the child's type and the
/// `+0xD9` flag's meaning are inferred.
pub unsafe fn teardown_child_then_clear_80258910(this: usize) -> usize {
    let nw4r_g3d_g3d_obj = Nw4rG3dG3dObj::at(this);
    if this != 0 {
        let child = nw4r_g3d_g3d_obj.unk_d4() as usize;
        write_u32(this, 0x8034_E7F4);
        if child != 0 && nw4r_g3d_g3d_obj.unk_d9() == 1 {
            let vtable = read_u32(child) as usize;
            let target = read_u32(vtable + 8) as usize;
            platform::call2(target, child as u32, 1);
        }
        platform::call2(0x8024_9A70, this as u32, 0);
    }
    this
}

/// Invokes virtual slot `+0x0C` on every object in the `+0x04` array.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025A150`.
/// - Address: `0x8025A150`, extent `136` bytes, ending at the `bclr 20,0` at
///   `0x8025A1D4`; two zero words follow.
/// - Table: slot `6` of `0x8034E830` (word at `0x8034E848`), role unknown.
/// - Observed: loops while `i < *(this+0x10)`, loads
///   `*(*(this+4) + i*4)`, and calls its vtable `+0x0C` with `r4=6`, `r5=0`
///   and `r6 = value`; no result is stored.
///
/// # Arguments
/// * `this` - container with an object array at `+0x04` and its count at `+0x10`.
/// * `value` - `r6`, forwarded unchanged to every child.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, its array pointer and every non-null child must be live objects;
/// each child must carry a valid vtable.
///
/// # Confidence
/// medium - the count, array stride, three argument registers and slot are
/// literal; the event code `6` and the `value` meaning are inferred.
pub unsafe fn send_code6_to_array_8025a150(this: usize, value: u32) {
    let obj8025a150 = Obj8025a150::at(this);
    let count = obj8025a150.count();
    let array = obj8025a150.array() as usize;
    let mut index = 0u32;
    while index < count {
        let object = Obj8025a150Array::at(array).unk_0_by_4((index as usize)) as usize;
        let vtable = read_u32(object) as usize;
        let target = read_u32(vtable + crate::game::vslot::NW4R_G3D_SCN_OBJ_G3D_PROC) as usize;
        platform::call4(target, object as u32, 6, 0, value);
        index = index.wrapping_add(1);
    }
}
// ---------------------------------------------------------------------------
// Phase 1.5 lane P16 - slice s16 (0x8025A1E0..0x80267890)
//
// These bodies are pointer-table targets with no functions.tsv row, so they
// are transcribed here rather than promoted. They keep their
// `# Original (untabled)` block, their `fn_<address>` names and no ledger row,
// `generated.rs` adapter or `#[no_mangle]` symbol. Lane P15 owns the
// 0x80242xxx..0x8025Axxx slice above.
// ---------------------------------------------------------------------------

/// Runs the `+0x0C` virtual method of every element in the `+0x08` array with
/// `(7, 0, context)`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025A1E0`.
/// - Address: `0x8025A1E0`, extent `136` bytes, ending at `bclr 20,0` at
///   `0x8025A264`.
/// - Table: slot `7` of `0x8034E830` (word at `0x8034E84C`), role unknown.
/// - Observed: `mr r28,this`; `mr r29,r4`; a comparison of `r30` with
///   `lwz r0,0x14(this)` drives the loop; each iteration loads
///   `lwzx r3,*(this+8),r31`, fetches the element's vtable `+0x0C`, sets
///   `r4=7`, `r5=0`, `r6=r29` and `bcctr 20,0`; `r30 += 1`, `r31 += 4`.
///
/// # Arguments
/// * `this` - object whose `+0x08` array of object pointers and `+0x14` count
///   are walked.
/// * `context` - `r4`, forwarded unchanged in `r6` to every virtual call.
///
/// # Returns
/// `this` when the array is empty, otherwise the last virtual call's `r3`
/// (the body never writes `r3` after the loop).
///
/// # Safety
/// `this + 0x08`/`+0x14` must be readable, the array must hold `count` live
/// object pointers, and every element must carry a vtable at `+0` whose `+0x0C`
/// slot accepts four integer arguments.
///
/// # Confidence
/// medium - the loop bounds, element stride, argument registers and slot are
/// literal; the meaning of `7` and of `r4` is inferred.
pub unsafe fn send_code7_to_array_8025a1e0(this: usize, context: u32) -> u32 {
    let obj8025a1e0 = Obj8025a1e0::at(this);
    let mut last = this as u32;
    let array = obj8025a1e0.array() as usize;
    let count = obj8025a1e0.count();
    let mut offset = 0u32;
    let mut index = 0u32;
    while index != count {
        let element = Obj8025a1e0Array::at(array).unk_0_by_1(offset as usize) as usize;
        let vtable = read_u32(element) as usize;
        let target = read_u32(vtable + crate::game::vslot::NW4R_G3D_SCN_OBJ_G3D_PROC) as usize;
        last = platform::call4(target, element as u32, 7, 0, context);
        index = index.wrapping_add(1);
        offset = offset.wrapping_add(4);
    }
    last
}

/// Calls the `+0x14` virtual method of `this` and returns its result plus four.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025C3E0`.
/// - Address: `0x8025C3E0`, extent `48` bytes, ending at `bclr 20,0` at
///   `0x8025C40C`.
/// - Table: slot `4` of `0x8034E8B0` (word at `0x8034E8C0`), role unknown.
/// - Observed: `lwz r12,0(r3)`/`lwz r12,0x14(r12)`/`mtspr ctr`/`bcctr 20,0`;
///   the epilogue then does `addi r3,r3,4` before restoring `lr` and `r1`.
///
/// # Arguments
/// * `this` - receiver of the virtual call.
///
/// # Returns
/// The virtual method's `r3`, plus four.
///
/// # Safety
/// `this` must carry a valid vtable at `+0` whose `+0x14` slot takes `this`.
///
/// # Confidence
/// medium - the vtable slot and the `+4` adjustment are literal; what the
/// method returns and why four is added are inferred.
pub unsafe fn call_vslot14_plus4_8025c3e0(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::NW4R_G3D_SCN_MDL_SIMPLE_GET_TYPE_OBJ) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Calls the `+0x14` virtual method of `this` and returns its result plus four.
///
/// Byte-identical to [`call_vslot14_plus4_8025c3e0`]; installed in a different vtable run.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025F230`.
/// - Address: `0x8025F230`, extent `48` bytes, ending at `bclr 20,0` at
///   `0x8025F25C`.
/// - Table: slot `4` of `0x8034E988` (word at `0x8034E998`), role unknown.
/// - Observed: `lwz r12,0(r3)`/`lwz r12,0x14(r12)`/`mtspr ctr`/`bcctr 20,0`;
///   the epilogue does `addi r3,r3,4`.
///
/// # Arguments
/// * `this` - receiver of the virtual call.
///
/// # Returns
/// The virtual method's `r3`, plus four.
///
/// # Safety
/// Same as [`call_vslot14_plus4_8025c3e0`].
///
/// # Confidence
/// medium - the body is literal and identical to the sibling install; the
/// class behind the table is unidentified.
pub unsafe fn call_vslot14_plus4_8025f230(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::NW4R_G3D_SCN_PROC_GET_TYPE_OBJ) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Destroys the object through `0x802571F0(this, 0)` and returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025F270`.
/// - Address: `0x8025F270`, extent `64` bytes, ending at `bclr 20,0` at
///   `0x8025F2AC`.
/// - Table: slot `2` of `0x8034E988` (word at `0x8034E990`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0` then two identical `beq` skips (the second
///   is redundant); when non-null, `li r4,0` and `bl 0x802571F0`; the epilogue
///   returns `mr r3,r31` (the saved `this`).
///
/// # Arguments
/// * `this` - object being destroyed; may be null.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be the object `0x802571F0` expects.
///
/// # Confidence
/// medium - the guard, call target and return are literal; the destructor's
/// class is unidentified.
pub unsafe fn clear_if_nonnull_8025f270(this: usize) -> u32 {
    if this != 0 {
        platform::call2(0x8025_71F0, this as u32, 0);
    }
    this as u32
}

/// Copies one ten-byte row of the `0x80309028` table, selected by `111 * f1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80267800`.
/// - Address: `0x80267800`, extent `136` bytes, ending at `bclr 20,0` at
///   `0x80267884`.
/// - Table: slot `1` of `0x8034EA60` (word at `0x8034EA64`), role unknown.
/// - Observed: an int-to-double `0x4330`/`xoris` pair forms `111.0`;
///   `fsubs`/`fmuls f0,111.0,f1`/`fctiwz` convert, `cmpi r3,111` keeps the
///   value only when `<= 111`, `srawi`/`andc` clamp it to `>= 0`, `mulli` by
///   ten indexes the table, and five `lhz`/`sth` pairs copy ten bytes to `r5`.
///
/// # Arguments
/// * `scale` - `f1`, multiplied by the fixed constant `111`.
/// * `destination` - `r5`, five halfwords written at `+0..+8`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `destination` must be writable for ten bytes; the constant table at
/// `0x80309028` must be mapped.
///
/// # Confidence
/// medium - the conversion, clamp, stride and table base are literal; the
/// table's meaning (a row of five `u16`) is inferred from the copy shape.
pub unsafe fn copy_table_80309028_row_80267800(scale: f32, _r3: u32, _r4: u32, destination: usize) {
    write_table_row(0x802F_9028, 111, scale, destination);
}

/// Copies one ten-byte row of the `0x80309488` table, selected by `96 * f1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80267890`.
/// - Address: `0x80267890`, extent `136` bytes, ending at `bclr 20,0` at
///   `0x80267914`.
/// - Table: slot `1` of `0x8034EA50` (word at `0x8034EA54`), role unknown.
/// - Observed: the same `0x4330`/`xoris`/`fctiwz` sequence as
///   [`copy_table_80309028_row_80267800`], with `96.0` and `96` as the bound and the table based at
///   `0x80309488`; five `lhz`/`sth` pairs copy ten bytes to `r5`.
///
/// # Arguments
/// * `scale` - `f1`, multiplied by the fixed constant `96`.
/// * `destination` - `r5`, five halfwords written at `+0..+8`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same as [`copy_table_80309028_row_80267800`].
///
/// # Confidence
/// medium - the body is literal and matches the `111` sibling apart from the
/// constant and table; the table's meaning is inferred.
pub unsafe fn copy_scaled_table_row_96_80267890(_this: u32, _unused: u32, destination: usize, scale: f32) {
    write_table_row(0x802F_9488, 96, scale, destination);
}

/// Converts `bound * scale` to a clamped row index and copies the row.
///
/// Shared by [`copy_table_80309028_row_80267800`] and [`copy_scaled_table_row_96_80267890`]; mirrors the shipped
/// `fctiwz` (out-of-range and NaN give `0x80000000`), the signed `<= bound`
/// test and the `srawi`/`andc` clamp to zero.
///
/// # Safety
/// `base + index * 10` must be readable and `destination` writable.
unsafe fn write_table_row(base: usize, bound: i32, scale: f32, destination: usize) {
    let product = bound as f32 * scale;
    let truncated = if product.is_nan()
        || product >= 2_147_483_648.0
        || product < -2_147_483_648.0
    {
        i32::MIN
    } else {
        product as i32
    };
    let index = if truncated <= bound {
        truncated.max(0)
    } else {
        bound
    } as usize;
    let row = base + index * 10;
    for lane in 0..5 {
        RecWriteTableRowDestination::at(destination).set_unk_0_by_2(lane, RecWriteTableRowRow::at(row).unk_0_by_2(lane));
    }
}

// ===========================================================================
// Lane P34 (leaf slice `l11`) - 1 four-byte leaf in
// `0x80229D40..0x80229D40`
// ===========================================================================
//
// One pointer-table target whose whole body is one `blr`
// (`0x4E800020`). Each start was re-read from `work/dol/main.elf`: the word
// after it is zero, so the extent is exactly four bytes, and the preceding
// word is `blr`, a branch or zero. No argument was invented.
// ---------------------------------------------------------------------------
// 0x80229D40 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80229D40`.
/// - Address: `0x80229D40`, extent `4` bytes, the single word `blr` at
///   `0x80229D40`; the preceding word is zero and the following word is zero.
/// - Table: pointer words at `0x8034CD58`, `0x8034EC78` and `0x8034EF50` in slice `l11`, role unknown.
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
/// and the neighbouring words are a terminator or zero.
pub unsafe fn noop_80229d40() {}

// ===========================================================================
// Lane P51 (refslices/r17) - 2 unreferenced `blr` leaves in
// `0x8020B2A0..0x80210228`
// ===========================================================================
//
// Two 4-byte leaves found by `scan-text.mjs` in executable `.text` that no
// data word in `main.dol` names. Each start was re-read from
// `work/dol/main.elf`: the body is exactly one `blr` (`0x4E800020`), the
// preceding word is a tail branch, and the next function starts immediately
// after. No argument was invented.

// ---------------------------------------------------------------------------
// 0x8020B2A0 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8020B2A0`.
/// - Address: `0x8020B2A0`, extent `4` bytes, the single word `blr` at
///   `0x8020B2A0`; the preceding word is the `b 0x802038C8` at `0x8020B29C`,
///   and the next body starts with `stwu r1,-0x20(r1)` at `0x8020B2A4`.
/// - Table: no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r17.tsv`), role unknown.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data, and
/// the neighbours are a tail branch and the next body.
pub unsafe fn noop_8020b2a0() {}

// ---------------------------------------------------------------------------
// 0x80210228 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80210228`.
/// - Address: `0x80210228`, extent `4` bytes, the single word `blr` at
///   `0x80210228`; the preceding word is the `b 0x8021254C` at `0x80210224`,
///   and the next body starts with `stwu r1,-0x30(r1)` at `0x8021022C`.
/// - Table: no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r17.tsv`), role unknown.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data, and
/// the neighbours are a tail branch and the next body.
pub unsafe fn noop_80210228() {}

// ---------------------------------------------------------------------------
// Lane P52 (refslices/r18, `0x8021AB38..0x80229BF0`)
//
// Of the 28 prologue-shaped starts that no data word names, 26 are interior
// code of two already-tabled RFCOMM dispatchers: the seven mux-state handlers
// (`0x8021AB38..0x8021B3DC`) lie inside `0x8021AAF4` (2652 bytes,
// `runtime::bt::rfc_mx_sm_execute`) and are reached only by the `b` chain at
// `0x8021AB18..0x8021AB30` from its jump table `0x8035BD98`; the six port-state
// handlers (`0x8021B7C8..0x8021BFD0`) lie inside `0x8021B738` (2476 bytes,
// `runtime::bt::rfc_port_sm_execute`) and are reached only by `0x8021B7AC..0x8021B7C0`.
// The thirteen `blr` candidates are return blocks, jump-table arms or dead
// fall-through words of neighbouring functions. Only the two standalone
// palette-cursor bodies below are real starts; they are byte-identical twins.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 0x80229740 - advance a palette cursor to the next whole row (float offset)
// ---------------------------------------------------------------------------

/// Snaps a palette object's `+0x2C` cursor to the next whole row.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80229740`.
/// - Address: `0x80229740`, extent `196` bytes, ending at the `bclr 20,0` at
///   `0x80229800`; three zero words follow and the next body starts at
///   `0x80229810`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r18.tsv`), and no direct `b`/`bl` in the image targets it.
/// - Observed: `object = [r4]`, `count = [object+0x58]`; when `count > 0` take
///   the step from `[object+0x44]`, or from `0x8022D440(object)` when byte
///   `+0x43` is zero; `unit = count * step`; store
///   `offset + unit * (trunc(([object+0x2C] - offset) / unit) + 1)` at `+0x2C`,
///   where `offset` is the single at `[r4+8]`. The `xoris`/`0x4330` pairs are
///   the integer-to-single conversions (bias at `r2-0x4C60`) and `fctiwz` the
///   truncation.
///
/// # Arguments
/// * `_unused` - `r3`, never read.
/// * `context` - `r4`; `context[0]` is the object and `context+8` the row
///   offset.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every guard, offset and conversion is literal; the field roles are
/// the ones `runtime::bt::nw4r_ut_tag_processor_base_char_process`/`nw4r_ut_tag_processor_base_wchar_t_process` already established for the
/// same palette object, and this body is their standalone kind-`9` arm.
pub unsafe fn advance_char_offset_80229740(_unused: u32, context: usize) {
    let context_view = Obj80229740::at(context);
    let object = context_view.unk_0() as usize;
    let object_view = Nw4rUtCharWriter::at(object);
    let count = object_view.unk_58() as i32;
    if count > 0 {
        let step = if object_view.unk_43() == 0 {
            platform::guest_fn!(0x8022_D440, fn(u32) -> f32)(object as u32)
        } else {
            object_view.unk_44()
        };
        let unit = count as f32 * step;
        let offset = context_view.unk_8();
        let current = object_view.unk_2c();
        let steps = (current - offset) / unit;
        let next = (crate::rel_fill::fctiwz(steps) as i32).wrapping_add(1) as f32;
        object_view.set_unk_2c(offset + unit * next);
    }
}

// ---------------------------------------------------------------------------
// 0x80229BF0 - same palette-cursor body as 0x80229740
// ---------------------------------------------------------------------------

/// Snaps a palette object's `+0x2C` cursor to the next whole row.
///
/// Byte-for-byte twin of [`advance_char_offset_80229740`] (same instructions, same
/// `0x8022D440` callee); it is a second object family's entry point.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80229BF0`.
/// - Address: `0x80229BF0`, extent `196` bytes, ending at the `bclr 20,0` at
///   `0x80229CB0`; three zero words follow and the next code starts at
///   `0x80229CC0`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r18.tsv`), and no direct `b`/`bl` in the image targets it.
/// - Observed: identical to `0x80229740`: `object = [r4]`, `count =
///   [object+0x58]`, step from `[object+0x44]` or `0x8022D440(object)` when
///   byte `+0x43` is zero, then the same `unit`/`fctiwz`/`+1` row snap into
///   `+0x2C` using the single offset at `[r4+8]`.
///
/// # Arguments
/// * `_unused` - `r3`, never read.
/// * `context` - `r4`; `context[0]` is the object and `context+8` the row
///   offset.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the body is the same word-for-word sequence as `0x80229740`, which
/// was verified against its own listing.
pub unsafe fn advance_char_offset_80229bf0(_unused: u32, context: usize) {
    let context_view = Obj80229bf0::at(context);
    let object = context_view.unk_0() as usize;
    let object_view = Nw4rUtCharWriter::at(object);
    let count = object_view.unk_58() as i32;
    if count > 0 {
        let step = if object_view.unk_43() == 0 {
            platform::guest_fn!(0x8022_D440, fn(u32) -> f32)(object as u32)
        } else {
            object_view.unk_44()
        };
        let unit = count as f32 * step;
        let offset = context_view.unk_8();
        let current = object_view.unk_2c();
        let steps = (current - offset) / unit;
        let next = (crate::rel_fill::fctiwz(steps) as i32).wrapping_add(1) as f32;
        object_view.set_unk_2c(offset + unit * next);
    }
}

// ===========================================================================
// Lane P53 (refslices/r19) - 11 unreferenced bodies in `0x8022DEA0..0x80237570`
// ===========================================================================
//
// Every start below was re-read from `work/dol/main.elf`. None of them is named
// by a data word in `main.dol` and no `b`/`bl`/`bc` in the executable segments
// targets them (`refslices/r19.tsv`, `unreferenced`), so they are transcribed
// with their own extent and no ledger row. They fall in the console/BREs text
// band (`resource::bres`), which is where the equivalent bodies already live;
// they stay in this address lane until that subsystem is promoted.

/// `r2 - 0x4C34` - the small-data seed word shared by the text-stream bodies.
const P53_SDA2_TEXT_ZERO: usize = 0x8043_3080 - 0x4C34;
/// `r2 - 0x4C18` - the small-data word copied into a script record's `+0x14`.
const P53_SDA2_RECORD_WORD: usize = 0x8043_3080 - 0x4C18;
/// `r13 - 0x49F0` - heap that owns the console script records (queue A).
const P53_SCRIPT_HEAP_A: usize = 0x8042_F680 - 0x49F0;
/// `r13 - 0x49EC` - first record allocated on queue A.
const P53_SCRIPT_RECORD_A: usize = 0x8042_F680 - 0x49EC;
/// `r13 - 0x49E8` - second script heap (queue B).
const P53_SCRIPT_HEAP_B: usize = 0x8042_F680 - 0x49E8;
/// `r13 - 0x49E4` - first record allocated on queue B.
const P53_SCRIPT_RECORD_B: usize = 0x8042_F680 - 0x49E4;
/// `0x801D4380` - create a heap from `(size, size2, 0)`.
const P53_HEAP_CREATE: usize = 0x801D_4380;
/// `0x801D4460` - allocate `(size, alignment)` on a heap.
const P53_HEAP_ALLOC: usize = 0x801D_4460;
/// `0x801D49A0` - clear a heap's lock word.
const P53_HEAP_SET_LOCK: usize = 0x801D_49A0;
/// `0x801D4710` - free one block on a heap.
const P53_HEAP_FREE: usize = 0x801D_4710;
/// `0x80228DD0` - initialise an intrusive list with a capacity.
const P53_LIST_INIT: usize = 0x8022_8DD0;
/// `0x80228F80` - unlink one node from an intrusive list.
const P53_LIST_REMOVE: usize = 0x8022_8F80;
/// `0x80228FF0` - walk an intrusive list (`(list, node)` returns the next).
const P53_LIST_NEXT: usize = 0x8022_8FF0;
/// `0x8022F960` - measure an unrotated run into a four-float box.
const P53_TEXT_MEASURE: usize = 0x8022_F960;
/// `0x8022F350` - measure a rotated run into a four-float box.
const P53_TEXT_ROTATED_MEASURE: usize = 0x8022_F350;
/// `0x8022C980` - dispose a text-stream object (count `0` frees nothing).
const P53_RES_OBJECT_DISPOSE: usize = 0x8022_C980;

// ---------------------------------------------------------------------------
// 0x8022DEA0 - rebase the origin from a source's unsigned count
// ---------------------------------------------------------------------------

/// Publishes `value - count * scale` into a stream's `+0x54` field.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022DEA0`.
/// - Address: `0x8022DEA0`, extent `144` bytes, ending at the `bclr 20,0` at
///   `0x8022DF2C`; the previous body ends at the `blr` at `0x8022DE94`, two
///   zero words separate them, and `0x8022DF30` starts the next body.
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it (`unreferenced`, `refslices/r19.tsv`), role unknown.
/// - Observed: `f31` keeps the incoming `f1`; `r0 = [this+0x48]`; when it is
///   zero the count is `0`, otherwise the receiver is called through its
///   `+0x34` virtual slot; `xoris r3,r3,0x8000` + `lis 0x4330` + the
///   `r2-0x4C30` `lfd` convert that unsigned word to a single; the product
///   with `[this+0x28]` is subtracted from `f31` and stored at `+0x54`.
///
/// # Arguments
/// * `this` - stream object; a source pointer at `+0x48`, a float scale at
///   `+0x28`, the published float at `+0x54`.
/// * `value` - `f1`, the value the subtraction starts from.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every guard, conversion, multiply and store is literal; only the
/// semantic role of the `+0x34` slot's word (an unsigned count) is inferred
/// from the conversion idiom.
pub unsafe fn set_offset_from_count_8022dea0(this: usize, value: f32) {
    let obj8022dea0 = Obj8022dea0::at(this);
    let source = obj8022dea0.source() as usize;
    let count = if source == 0 {
        0
    } else {
        let table = read_u32(source) as usize;
        let table_view = Obj8022dea0Table::at(table);
        let method = table_view.unk_34() as usize;
        platform::call1(method, source as u32)
    };
    let step = obj8022dea0.step();
    obj8022dea0.set_unk_54(value - count as i32 as f32 * step);
}

// ---------------------------------------------------------------------------
// 0x8022E880 - measure a run's height through 0x8022F960
// ---------------------------------------------------------------------------

/// Measures the vertical extent of a character run in a copied stream.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022E880`.
/// - Address: `0x8022E880`, extent `324` bytes, ending at the `bclr 20,0` at
///   `0x8022E9C0`; the next three words are zero and the next body starts at
///   `0x8022E9D0`.
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it (`unreferenced`, `refslices/r19.tsv`), role unknown.
/// - Observed: `FUN_802DCD48` saves `r14..r31`; `f4 = [r2-0x4C34]` seeds the
///   four-float box and `[r3+0..0x60]` is copied into the local record; then
///   `bl 0x8022F960(copy, box, start, count)`, `bl 0x8022C980(copy, 0)`,
///   `f1 = box[3] - box[1]` and the `FUN_802DCD94` epilogue.
///
/// # Arguments
/// * `stream` - live 0x64-byte text-stream object (`r3`).
/// * `start` - first character index (`r4`).
/// * `count` - number of characters (`r5`).
///
/// # Returns
/// `box[3] - box[1]`, the run's height, in `f1`.
///
/// # Confidence
/// medium - the copy, the seed, the two calls and the subtraction are literal;
/// the argument order follows the identical `0x802310D0` body.
pub unsafe fn measure_text_height_8022e880(stream: usize, start: u32, count: u32) -> f32 {
    let seed = read_f32(P53_SDA2_TEXT_ZERO);
    let mut rect = crate::platform::GuestLocal::new([seed; 4]);
    let mut snapshot = crate::platform::GuestLocal::new([0_u32; 0x19]);
    let base = snapshot.as_mut_ptr() as usize;
    for offset in 0..0x64 {
        Obj8022e880Base::at(base).set_unk_0_by_1(offset, Obj8022e880Stream::at(stream).unk_0_by_1(offset));
    }
    let rect_ptr = rect.as_mut_ptr() as usize;
    platform::call4(
        P53_TEXT_MEASURE,
        base as u32,
        rect_ptr as u32,
        start,
        count,
    );
    platform::call2(P53_RES_OBJECT_DISPOSE, base as u32, 0);
    rect[3] - rect[1]
}

// ---------------------------------------------------------------------------
// 0x8022E9D0 - measure a run into the caller's box
// ---------------------------------------------------------------------------

/// Measures a character run into a caller-supplied four-float box.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022E9D0`.
/// - Address: `0x8022E9D0`, extent `280` bytes, ending at the `bclr 20,0` at
///   `0x8022EAE4`; two zero words follow and the next body starts at
///   `0x8022EAF0`.
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it (`unreferenced`, `refslices/r19.tsv`), role unknown.
/// - Observed: the same 0x64-byte copy as [`measure_text_height_8022e880`], but `r4`/`r5`/`r6`
///   are passed through untouched to `0x8022F960(copy, r4, r5, r6)` and the
///   body returns nothing after disposing the copy.
///
/// # Arguments
/// * `stream` - live 0x64-byte text-stream object (`r3`).
/// * `rect` - caller's writable four-float box (`r4`, forwarded).
/// * `start`, `count` - forwarded run bounds (`r5`, `r6`).
///
/// # Returns
/// Nothing; the box is written by the measure callee.
///
/// # Confidence
/// medium - the copy, the pass-through argument registers and both calls are
/// literal; the meaning of `r4..r6` follows the twin above.
pub unsafe fn measure_text_rect_8022e9d0(stream: usize, rect: usize, start: u32, count: u32) {
    let mut snapshot = crate::platform::GuestLocal::new([0_u32; 0x19]);
    let base = snapshot.as_mut_ptr() as usize;
    for offset in 0..0x64 {
        Obj8022e9d0Base::at(base).set_unk_0_by_1(offset, Obj8022e9d0Stream::at(stream).unk_0_by_1(offset));
    }
    platform::call4(
        P53_TEXT_MEASURE,
        base as u32,
        rect as u32,
        start,
        count,
    );
    platform::call2(P53_RES_OBJECT_DISPOSE, base as u32, 0);
}

// ---------------------------------------------------------------------------
// 0x8022F1F0 - measure a rotated run's width
// ---------------------------------------------------------------------------

/// Measures the horizontal extent of a rotated character run.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022F1F0`.
/// - Address: `0x8022F1F0`, extent `340` bytes, ending at the `bclr 20,0` at
///   `0x8022F340`; the next three words are zero and the next body starts at
///   `0x8022F350`.
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it (`unreferenced`, `refslices/r19.tsv`), role unknown.
/// - Observed: seeds a four-float box and a one-word cursor with the
///   `r2-0x4C34` seed, copies `[r3+0..0x60]` into the local record, clears the
///   copy's `+0x2C`/`+0x30` pen words, calls `0x8022F350(copy, box, &cursor,
///   count)`, disposes the copy and returns `box[2] - box[0]`.
///
/// # Arguments
/// * `stream` - live 0x64-byte text-stream object (`r3`).
/// * `start` - first character index (`r4`).
/// * `count` - number of characters (`r5`).
///
/// # Returns
/// `box[2] - box[0]`, the run's width.
///
/// # Confidence
/// medium - the seeding, pen clear, call and subtraction are literal; the
/// callee's rotated-measure role follows the existing `0x80230280` body.
pub unsafe fn measure_text_line_width_8022f1f0(stream: usize, start: u32, count: u32) -> f32 {
    let seed = read_f32(P53_SDA2_TEXT_ZERO);
    let mut rect = crate::platform::GuestLocal::new([seed; 4]);
    let mut cursor = crate::platform::GuestLocal::new([start]);
    let mut snapshot = crate::platform::GuestLocal::new([0_u32; 0x19]);
    let base = snapshot.as_mut_ptr() as usize;
    let base_view = Obj8022f1f0::at(base);
    for offset in 0..0x64 {
        Obj8022f1f0::at(base).set_unk_0_by_1(offset, Obj8022f1f0Stream::at(stream).unk_0_by_1(offset));
    }
    base_view.set_unk_2c(seed);
    base_view.set_unk_30(seed);
    let rect_ptr = rect.as_mut_ptr() as usize;
    let cursor_ptr = cursor.as_mut_ptr() as usize;
    platform::call4(
        P53_TEXT_ROTATED_MEASURE,
        base as u32,
        rect_ptr as u32,
        cursor_ptr as u32,
        count,
    );
    platform::call2(P53_RES_OBJECT_DISPOSE, base as u32, 0);
    rect[2] - rect[0]
}

// ---------------------------------------------------------------------------
// 0x80230840 - second family, same body as 0x8022DEA0
// ---------------------------------------------------------------------------

/// Publishes `value - count * scale` into a second stream family's `+0x54`.
///
/// The instruction sequence is word-for-word [`set_offset_from_count_8022dea0`]; only the object
/// family differs (it is a second entry point on the same code shape).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80230840`.
/// - Address: `0x80230840`, extent `144` bytes, ending at the `bclr 20,0` at
///   `0x802308CC`; the previous body ends with a `blr` and two zero words, and
///   the next body starts at `0x802308D0` (the ledgered `0x802308D0`).
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it (`unreferenced`, `refslices/r19.tsv`), role unknown.
/// - Observed: identical to `0x8022DEA0` - the `+0x48` guard, the `+0x34`
///   virtual call, the `xoris 0x8000` unsigned conversion, the `+0x28`
///   multiply and the `+0x54` store.
///
/// # Arguments
/// * `this` - stream object (`r3`), same field layout as [`set_offset_from_count_8022dea0`].
/// * `value` - `f1`, the starting value.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every instruction matches [`set_offset_from_count_8022dea0`], which was read from the
/// same listing.
pub unsafe fn set_offset_from_count_80230840(this: usize, value: f32) {
    let obj80230840 = Obj80230840::at(this);
    let source = obj80230840.source() as usize;
    let count = if source == 0 {
        0
    } else {
        let table = read_u32(source) as usize;
        let table_view = Obj80230840Table::at(table);
        let method = table_view.unk_34() as usize;
        platform::call1(method, source as u32)
    };
    let step = obj80230840.step();
    obj80230840.set_unk_54(value - count as i32 as f32 * step);
}

// ---------------------------------------------------------------------------
// 0x80231220 - measure a run's height through 0x802322C0
// ---------------------------------------------------------------------------

/// Measures the vertical extent through the stream executor.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80231220`.
/// - Address: `0x80231220`, extent `324` bytes, ending at the `bclr 20,0` at
///   `0x80231360`; three zero words follow and the next body starts at
///   `0x80231370`.
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it (`unreferenced`, `refslices/r19.tsv`), role unknown.
/// - Observed: the same shape as `0x8022E880`, but the measure goes through
///   `0x802322C0(copy, box, start, count)` instead of `0x8022F960`, and the
///   result is again `box[3] - box[1]`.
///
/// # Arguments
/// * `stream` - live 0x64-byte text-stream object (`r3`).
/// * `start` - first character index (`r4`).
/// * `count` - number of characters (`r5`).
///
/// # Returns
/// `box[3] - box[1]`, the run's height.
///
/// # Confidence
/// medium - the copy, seed, call and subtraction are literal; the executor
/// role is the documented `0x802310D0`/`0x80230280` one.
pub unsafe fn measure_text_height_80231220(stream: usize, start: u32, count: u32) -> f32 {
    let seed = read_f32(P53_SDA2_TEXT_ZERO);
    let mut rect = crate::platform::GuestLocal::new([seed; 4]);
    let mut snapshot = crate::platform::GuestLocal::new([0_u32; 0x19]);
    let base = snapshot.as_mut_ptr() as usize;
    for offset in 0..0x64 {
        Obj80231220Base::at(base).set_unk_0_by_1(offset, Obj80231220Stream::at(stream).unk_0_by_1(offset));
    }
    let rect_ptr = rect.as_mut_ptr() as usize;
    // `bl 0x802322C0`: a guest call, as in the original.
    platform::call4(0x8023_22C0, base as u32, rect_ptr as u32, start, count);
    platform::call2(P53_RES_OBJECT_DISPOSE, base as u32, 0);
    rect[3] - rect[1]
}

// ---------------------------------------------------------------------------
// 0x80231370 - run the executor on a private stream copy
// ---------------------------------------------------------------------------

/// Runs the text executor against a private copy of a stream.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80231370`.
/// - Address: `0x80231370`, extent `280` bytes, ending at the `bclr 20,0` at
///   `0x80231484`; two zero words follow and the next body starts at
///   `0x80231490`.
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it (`unreferenced`, `refslices/r19.tsv`), role unknown.
/// - Observed: copies `[r3+0..0x60]` into the local record and calls
///   `0x802322C0(copy, r4, r5, r6)` with the incoming argument registers
///   unchanged, then disposes the copy; no value is returned.
///
/// # Arguments
/// * `stream` - live 0x64-byte text-stream object (`r3`).
/// * `rect` - caller's box (`r4`, forwarded).
/// * `start`, `count` - forwarded run bounds (`r5`, `r6`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the copy, the pass-through registers and the dispose are literal;
/// the argument roles follow [`measure_text_height_80231220`].
pub unsafe fn measure_text_rect_80231370(stream: usize, rect: usize, start: u32, count: u32) {
    let mut snapshot = crate::platform::GuestLocal::new([0_u32; 0x19]);
    let base = snapshot.as_mut_ptr() as usize;
    for offset in 0..0x64 {
        Obj80231370Base::at(base).set_unk_0_by_1(offset, Obj80231370Stream::at(stream).unk_0_by_1(offset));
    }
    // `bl 0x802322C0`: a guest call, as in the original.
    platform::call4(0x8023_22C0, base as u32, rect as u32, start, count);
    platform::call2(P53_RES_OBJECT_DISPOSE, base as u32, 0);
}

// ---------------------------------------------------------------------------
// 0x80235F50 - create script queue A with an anonymous first record
// ---------------------------------------------------------------------------

/// Creates the queue-A script heap and its first record.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80235F50`.
/// - Address: `0x80235F50`, extent `144` bytes, ending at the `bclr 20,0` at
///   `0x80235FDC`; the next body starts at `0x80235FE0` (the ledgered
///   `0x80235FE0`).
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it (`unreferenced`, `refslices/r19.tsv`), role unknown.
/// - Observed: `0x801D4380(size, size2, 0)` creates the heap, its lock word is
///   cleared, a 0x1C-byte record is allocated with 4-byte alignment, and the
///   record becomes `{0, list at +0x04 (capacity 16), [source] at +0x10,
///   small-data float at +0x14, byte 1 at +0x18}`; the heap and record go to
///   `r13-0x49F0`/`r13-0x49EC`.
///
/// # Arguments
/// * `size`, `size2` - the two heap sizes.
/// * `source` - readable pointer; its first word is copied to record `+0x10`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every call, store and SDA slot is literal; the two size roles and
/// the small-data float's meaning are not named by the binary.
pub unsafe fn create_console_heap_record_80235f50(size: u32, size2: u32, source: usize) {
    let heap = platform::call3(P53_HEAP_CREATE, size, size2, 0);
    write_u32(P53_SCRIPT_HEAP_A, heap);
    platform::call2(P53_HEAP_SET_LOCK, heap, 0);
    let record = platform::call3(P53_HEAP_ALLOC, read_u32(P53_SCRIPT_HEAP_A), 0x1C, 4) as usize;
    let record_view = Obj80235f50::at(record);
    if record != 0 {
        // `lwz r5,0(r30)` comes before the `+0x00` store.
        let first = read_u32(source);
        record_view.set_unk_0(0);
        record_view.set_unk_10(first);
        record_view.set_unk_14(read_f32(P53_SDA2_RECORD_WORD));
        record_view.set_unk_18(1);
        platform::call2(P53_LIST_INIT, (record + 4) as u32, 0x10);
    }
    write_u32(P53_SCRIPT_RECORD_A, record as u32);
}

// ---------------------------------------------------------------------------
// 0x802367E0 - release every queue-A script record
// ---------------------------------------------------------------------------

/// Unlinks and frees every record of a queue-A list, then re-initialises it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802367E0`.
/// - Address: `0x802367E0`, extent `152` bytes, ending at the `bclr 20,0` at
///   `0x80236874`; two zero words follow and the next body starts at
///   `0x80236880`. (The ledgered `0x80236880` is the queue-A executor.)
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it (`unreferenced`, `refslices/r19.tsv`), role unknown.
/// - Observed: when the queue-A heap word is non-zero, walk `this+4` with
///   `0x80228FF0`, unlink each node with `0x80228F80`, free it with
///   `0x801D4710` on that heap, and afterwards re-initialise `this+4` with
///   `0x80228DD0(.., 16)`.
///
/// # Arguments
/// * `this` - record whose intrusive list head sits at `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the guard, the two list calls, the free and the re-init are literal.
pub unsafe fn free_list_nodes_802367e0(this: usize) {
    let list = (this + 4) as u32;
    if read_u32(P53_SCRIPT_HEAP_A) != 0 {
        let mut node = platform::call2(P53_LIST_NEXT, list, 0) as usize;
        while node != 0 {
            let next = platform::call2(P53_LIST_NEXT, list, node as u32) as usize;
            platform::call2(P53_LIST_REMOVE, list, node as u32);
            platform::call2(P53_HEAP_FREE, read_u32(P53_SCRIPT_HEAP_A), node as u32);
            node = next;
        }
    }
    platform::call2(P53_LIST_INIT, list, 0x10);
}

// ---------------------------------------------------------------------------
// 0x80236CE0 - create script queue B with an anonymous first record
// ---------------------------------------------------------------------------

/// Creates the queue-B script heap and its first record.
///
/// The queue-B twin of [`create_console_heap_record_80235f50`]: same stores, with the heap at
/// `r13-0x49E8` and the record at `r13-0x49E4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80236CE0`.
/// - Address: `0x80236CE0`, extent `144` bytes, ending at the `bclr 20,0` at
///   `0x80236D6C`; the next body starts immediately at `0x80236D70` (the
///   ledgered `0x80236D70`).
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it (`unreferenced`, `refslices/r19.tsv`), role unknown.
/// - Observed: identical to `0x80235F50` except the two global slots.
///
/// # Arguments
/// * `size`, `size2` - the two heap sizes.
/// * `source` - readable pointer; its first word is copied to record `+0x10`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the instruction sequence is the queue-A twin; the SDA slots are
/// read from the listing.
pub unsafe fn create_console_heap_record_80236ce0(size: u32, size2: u32, source: usize) {
    let heap = platform::call3(P53_HEAP_CREATE, size, size2, 0);
    write_u32(P53_SCRIPT_HEAP_B, heap);
    platform::call2(P53_HEAP_SET_LOCK, heap, 0);
    let record = platform::call3(P53_HEAP_ALLOC, read_u32(P53_SCRIPT_HEAP_B), 0x1C, 4) as usize;
    let record_view = Obj80236ce0::at(record);
    if record != 0 {
        // `lwz r5,0(r30)` comes before the `+0x00` store.
        let first = read_u32(source);
        record_view.set_unk_0(0);
        record_view.set_unk_10(first);
        record_view.set_unk_14(read_f32(P53_SDA2_RECORD_WORD));
        record_view.set_unk_18(1);
        platform::call2(P53_LIST_INIT, (record + 4) as u32, 0x10);
    }
    write_u32(P53_SCRIPT_RECORD_B, record as u32);
}

// ---------------------------------------------------------------------------
// 0x80237570 - release every queue-B script record
// ---------------------------------------------------------------------------

/// Unlinks and frees every record of a queue-B list, then re-initialises it.
///
/// The queue-B twin of [`free_list_nodes_802367e0`]: same walk, with the free going to
/// `r13-0x49E8`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80237570`.
/// - Address: `0x80237570`, extent `152` bytes, ending at the `bclr 20,0` at
///   `0x80237604`; two zero words follow and the next body starts at
///   `0x80237610`.
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it (`unreferenced`, `refslices/r19.tsv`), role unknown.
/// - Observed: the same guard/list walk/free/re-init as `0x802367E0`, with the
///   heap word at `r13-0x49E8`.
///
/// # Arguments
/// * `this` - record whose intrusive list head sits at `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the body is the queue-B twin of the queue-A release.
pub unsafe fn free_list_nodes_80237570(this: usize) {
    let list = (this + 4) as u32;
    if read_u32(P53_SCRIPT_HEAP_B) != 0 {
        let mut node = platform::call2(P53_LIST_NEXT, list, 0) as usize;
        while node != 0 {
            let next = platform::call2(P53_LIST_NEXT, list, node as u32) as usize;
            platform::call2(P53_LIST_REMOVE, list, node as u32);
            platform::call2(P53_HEAP_FREE, read_u32(P53_SCRIPT_HEAP_B), node as u32);
            node = next;
        }
    }
    platform::call2(P53_LIST_INIT, list, 0x10);
}

// ===========================================================================
// Lane P52: the thirteen state handlers tail-called by the two RFCOMM
// dispatchers. Each has its own prologue and is reached only by a `b` from the
// dispatcher (or a data word pointing at that `b`), so it never appears in
// `functions.tsv`; the dispatcher bodies in `runtime::bt` implement the same
// states inline. These staging bodies keep the register-level split.
// ===========================================================================

// ---------------------------------------------------------------------------
// 0x8021AB38 - mux state 0, idle
// ---------------------------------------------------------------------------

/// Handles one event in RFCOMM mux state `0` (idle).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021AB38`.
/// - Address: `0x8021AB38`, extent `532` bytes, ending at the `bclr 20,0` at
///   `0x8021AD48`.
/// - Table: slot `0` of `0x8034BD98` (the word at `0x8034BD98` is
///   `0x8021AB18`, a `b` to this body); no data word names `0x8021AB38`.
/// - Observed: trace log when `+0x414(0x803D5428) >= 4`; event `6` sets MTU
///   `0x29A`, calls `0x802128A0(3,chan+0x62)`, stores the CID at `+0x68` and
///   either reports failure or calls `0x8021AAD8(chan,cid)` and enters state
///   `1`; event `10` sends the `0x3C`-byte config block through `0x80212C64`;
///   events `3`/`4` close through `0x8021CF64`; `7`/`9`/`0x0B`/`0x0C` log the
///   error state; other events log the ignored state.
///
/// # Arguments
/// * `chan` - multiplexer block (r3).
/// * `event` - mux event id (r4).
/// * `frame` - event payload or 0 (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every guard, state byte and callee is literal; the field meanings
/// follow `runtime::bt::rfc_mx_sm_execute`, which implements the same state inline.
pub unsafe fn dispatch_chan_event_8021ab38(chan: usize, event: u32, frame: usize) {
    let chan_view = RfcChan::at(chan);
    let trace = read_u8(0x803D_583C);
    if trace >= 4 {
        platform::call3(0x801F_9D30, 0x0009_0003, 0x8034_BDB4, event);
    }
    match event {
        1 | 2 => {}
        3 => {
            platform::call3(0x8021_CF64, chan as u32, 0, 1);
        }
        4 => {
            platform::call3(0x8021_CF64, chan as u32, 0, 0);
        }
        6 => {
            chan_view.set_mtu(0x029A);
            let new_cid =
                (platform::call2(0x8021_28A0, 3, (chan + 0x62) as u32) & 0xFFFF) as u16;
            chan_view.set_cid(new_cid);
            if new_cid == 0 {
                platform::call2(0x8021_87EC, chan as u32, 1);
            } else {
                platform::call2(0x8021_AAD8, chan as u32, new_cid as u32);
                chan_view.set_state(1);
            }
        }
        7 | 9 | 0x0B | 0x0C => {
            if trace >= 1 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0000,
                    0x8034_BDD4,
                    chan_view.state() as u32,
                    event,
                );
            }
        }
        10 => {
            let role = read_u8(frame) as u32;
            let cid = chan_view.cid() as u32;
            if chan_view.unk_6d() != 0 {
                platform::call5(0x8021_2AD4, (chan + 0x62) as u32, role, cid, 1, 0);
            } else {
                platform::call2(0x8021_E6B0, chan as u32, 0x78);
                platform::call5(0x8021_2AD4, (chan + 0x62) as u32, role, cid, 0, 0);
                if trace >= 4 {
                    platform::call2(0x801F_9D10, 0x0009_0003, 0x8034_BDF0);
                }
                let mut config = crate::platform::GuestLocal::new([0u8; 0x3C]);
                let base = config.as_mut_ptr() as usize;
                let base_view = Obj8021ab38::at(base);
                base_view.set_unk_2(1);
                base_view.set_unk_4(0x069B);
                base_view.set_unk_20(0);
                base_view.set_unk_e(0);
                platform::call2(0x8021_2C64, cid, base as u32);
                chan_view.set_state(2);
            }
        }
        _ => {
            if trace >= 4 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0003,
                    0x8034_BE08,
                    event,
                    chan_view.state() as u32,
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8021AD4C - mux state 1, wait for connection confirm
// ---------------------------------------------------------------------------

/// Handles one event in RFCOMM mux state `1` (wait-conn-cnf).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021AD4C`.
/// - Address: `0x8021AD4C`, extent `444` bytes, ending at the `bclr 20,0` at
///   `0x8021AF04`.
/// - Table: slot `1` of `0x8034BD98` (word `0x8021AB1C`, a `b` to this body).
/// - Observed: trace log when `>= 4`; event `9` with a zero frame status
///   enters state `2` and sends the config block through `0x80212C64`, a
///   non-zero status clears the state and calls `0x802187EC(chan,status)`;
///   event `5` clears state, calls `0x80212DEC(cid)` and `0x802194F4(chan)`;
///   event `0x0E` clears state and calls `0x802194F4(chan)`; event `6` logs the
///   error state; everything else logs the ignored state.
///
/// # Arguments
/// * `chan` - multiplexer block (r3).
/// * `event` - mux event id (r4).
/// * `frame` - event payload (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the compare tree, both state writes and every callee are literal;
/// the config block is the same `0x3C`-byte block as state 0.
pub unsafe fn dispatch_chan_event_8021ad4c(chan: usize, event: u32, frame: usize) {
    let chan_view = RfcChan::at(chan);
    let trace = read_u8(0x803D_583C);
    if trace >= 4 {
        platform::call3(0x801F_9D30, 0x0009_0003, 0x8034_BE64, event);
    }
    match event {
        9 => {
            let status = read_u16(frame);
            if status != 0 {
                chan_view.set_state(0);
                platform::call2(0x8021_87EC, chan as u32, status as u32);
            } else {
                chan_view.set_state(2);
                if trace >= 4 {
                    platform::call2(0x801F_9D10, 0x0009_0003, 0x8034_BDF0);
                }
                let mut config = crate::platform::GuestLocal::new([0u8; 0x3C]);
                let base = config.as_mut_ptr() as usize;
                let base_view = Obj8021ad4c::at(base);
                base_view.set_unk_2(1);
                base_view.set_unk_4(0x069B);
                base_view.set_unk_20(0);
                base_view.set_unk_e(0);
                platform::call2(0x8021_2C64, chan_view.cid() as u32, base as u32);
            }
        }
        6 => {
            if trace >= 1 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0000,
                    0x8034_BDD4,
                    chan_view.state() as u32,
                    event,
                );
            }
        }
        5 => {
            chan_view.set_state(0);
            platform::call1(0x8021_2DEC, chan_view.cid() as u32);
            platform::call1(0x8021_94F4, chan as u32);
        }
        0x0E => {
            chan_view.set_state(0);
            platform::call1(0x8021_94F4, chan as u32);
        }
        _ => {
            if trace >= 4 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0003,
                    0x8034_BE08,
                    event,
                    chan_view.state() as u32,
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8021AF08 - mux state 2, configure
// ---------------------------------------------------------------------------

/// Handles one event in RFCOMM mux state `2` (configure).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021AF08`.
/// - Address: `0x8021AF08`, extent `296` bytes, ending at the `bclr 20,0` at
///   `0x8021B02C`.
/// - Table: slot `2` of `0x8034BD98` (word `0x8021AB20`, a `b` to this body).
/// - Observed: trace log when `>= 4`; event `0x0B` forwards to `0x8021B554`,
///   `0x0C` to `0x8021B648`; event `0x0E` clears state and calls
///   `0x802194F4(chan)`; events `6`/`9` log the error state; all others log the
///   ignored state.
///
/// # Arguments
/// * `chan` - multiplexer block (r3).
/// * `event` - mux event id (r4).
/// * `frame` - event payload (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the jump-table bounds, the two forwarded calls and both logs are
/// literal.
pub unsafe fn dispatch_chan_event_8021af08(chan: usize, event: u32, frame: usize) {
    let chan_view = RfcChan::at(chan);
    let trace = read_u8(0x803D_583C);
    if trace >= 4 {
        platform::call3(0x801F_9D30, 0x0009_0003, 0x8034_BE8C, event);
    }
    match event {
        6 | 9 => {
            if trace >= 1 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0000,
                    0x8034_BDD4,
                    chan_view.state() as u32,
                    event,
                );
            }
        }
        0x0B => {
            platform::call2(0x8021_B554, chan as u32, frame as u32);
        }
        0x0C => {
            platform::call2(0x8021_B648, chan as u32, frame as u32);
        }
        0x0E => {
            chan_view.set_state(0);
            platform::call1(0x8021_94F4, chan as u32);
        }
        _ => {
            if trace >= 4 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0003,
                    0x8034_BE08,
                    event,
                    chan_view.state() as u32,
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8021B030 - mux state 3, SABME wait
// ---------------------------------------------------------------------------

/// Handles one event in RFCOMM mux state `3` (SABME wait).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021B030`.
/// - Address: `0x8021B030`, extent `372` bytes, ending at the `bclr 20,0` at
///   `0x8021B1A0`.
/// - Table: slot `3` of `0x8034BD98` (word `0x8021AB24`, a `b` to this body).
/// - Observed: trace log when `>= 4`; event `1` stops the timer, enters state
///   `5`, sets `+0x71` and reports `0`; events `2`/`5` clear state, release the
///   CID through `0x80212DEC` and report `1`; `0x0B`/`0x0C` forward to
///   `0x8021B554`/`0x8021B648`; `0x0E` clears state and calls `0x802194F4`;
///   `6`/`9` log the error state; others log the ignored state.
///
/// # Arguments
/// * `chan` - multiplexer block (r3).
/// * `event` - mux event id (r4).
/// * `frame` - event payload (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every event id, state byte and callee is literal.
pub unsafe fn dispatch_chan_event_8021b030(chan: usize, event: u32, frame: usize) {
    let chan_view = RfcChan::at(chan);
    let trace = read_u8(0x803D_583C);
    if trace >= 4 {
        platform::call3(0x801F_9D30, 0x0009_0003, 0x8034_BED4, event);
    }
    match event {
        1 => {
            platform::call1(0x8021_E724, chan as u32);
            chan_view.set_state(5);
            chan_view.set_unk_71(1);
            platform::call2(0x8021_87EC, chan as u32, 0);
        }
        2 | 5 => {
            if event == 2 {
                platform::call1(0x8021_E724, chan as u32);
            }
            chan_view.set_state(0);
            platform::call1(0x8021_2DEC, chan_view.cid() as u32);
            platform::call2(0x8021_87EC, chan as u32, 1);
        }
        6 | 9 => {
            if trace >= 1 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0000,
                    0x8034_BDD4,
                    chan_view.state() as u32,
                    event,
                );
            }
        }
        0x0B => {
            platform::call2(0x8021_B554, chan as u32, frame as u32);
        }
        0x0C => {
            platform::call2(0x8021_B648, chan as u32, frame as u32);
        }
        0x0E => {
            chan_view.set_state(0);
            platform::call1(0x8021_94F4, chan as u32);
        }
        _ => {
            if trace >= 4 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0003,
                    0x8034_BE08,
                    event,
                    chan_view.state() as u32,
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8021B1A4 - mux state 4, wait for SABME
// ---------------------------------------------------------------------------

/// Handles one event in RFCOMM mux state `4` (wait-sabme).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021B1A4`.
/// - Address: `0x8021B1A4`, extent `288` bytes, ending at the `bclr 20,0` at
///   `0x8021B2C0`.
/// - Table: slot `4` of `0x8034BD98` (word `0x8021AB28`, a `b` to this body).
/// - Observed: trace log when `>= 4`; event `7` with a zero first frame
///   halfword opens the DLC through `0x8021CEB4`, enters state `5` and sets
///   `+0x71`, otherwise closes through `0x8021CF64(chan,0,1)`; event `0`
///   calls `0x8021894C(chan)`; event `0x0E` clears state and calls
///   `0x802194F4(chan)`; everything else logs the ignored state.
///
/// # Arguments
/// * `chan` - multiplexer block (r3).
/// * `event` - mux event id (r4).
/// * `frame` - event payload (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the compare tree and all four paths are literal.
pub unsafe fn dispatch_chan_event_8021b1a4(chan: usize, event: u32, frame: usize) {
    let chan_view = RfcChan::at(chan);
    let trace = read_u8(0x803D_583C);
    if trace >= 4 {
        platform::call3(0x801F_9D30, 0x0009_0003, 0x8034_BF34, event);
    }
    match event {
        7 => {
            if read_u16(frame) == 0 {
                platform::call2(0x8021_CEB4, chan as u32, 0);
                chan_view.set_state(5);
                chan_view.set_unk_71(1);
            } else {
                platform::call3(0x8021_CF64, chan as u32, 0, 1);
            }
        }
        0 => {
            platform::call1(0x8021_894C, chan as u32);
        }
        0x0E => {
            chan_view.set_state(0);
            platform::call1(0x8021_94F4, chan as u32);
        }
        _ => {
            if trace >= 4 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0003,
                    0x8034_BE08,
                    event,
                    chan_view.state() as u32,
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8021B2C4 - mux state 5, connected
// ---------------------------------------------------------------------------

/// Handles one event in RFCOMM mux state `5` (connected).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021B2C4`.
/// - Address: `0x8021B2C4`, extent `280` bytes, ending at the `bclr 20,0` at
///   `0x8021B3D8`.
/// - Table: slot `5` of `0x8034BD98` (word `0x8021AB2C`, a `b` to this body).
/// - Observed: trace log when `>= 4`; event `3` closes the DLC through
///   `0x8021CEB4`, releases the CID when `+0x6D` is set, then calls
///   `0x802194F4`; events `5`/`8` arm the `3`-tick timer through
///   `0x8021E6B0`, enter state `6` and call `0x8021D028(chan,0)`; `0x0E`
///   clears state and calls `0x802194F4`; other events log the ignored state.
///
/// # Arguments
/// * `chan` - multiplexer block (r3).
/// * `event` - mux event id (r4).
/// * `frame` - event payload (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the jump-table bounds and all three paths are literal.
pub unsafe fn dispatch_chan_event_8021b2c4(chan: usize, event: u32, frame: usize) {
    let chan_view = RfcChan::at(chan);
    let trace = read_u8(0x803D_583C);
    if trace >= 4 {
        platform::call3(0x801F_9D30, 0x0009_0003, 0x8034_BF58, event);
    }
    match event {
        3 => {
            platform::call2(0x8021_CEB4, chan as u32, 0);
            if chan_view.unk_6d() != 0 {
                platform::call1(0x8021_2DEC, chan_view.cid() as u32);
            }
            platform::call1(0x8021_94F4, chan as u32);
        }
        5 | 8 => {
            platform::call2(0x8021_E6B0, chan as u32, 3);
            chan_view.set_state(6);
            platform::call2(0x8021_D028, chan as u32, 0);
        }
        0x0E => {
            chan_view.set_state(0);
            platform::call1(0x8021_94F4, chan as u32);
        }
        _ => {
            if trace >= 4 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0003,
                    0x8034_BE08,
                    event,
                    chan_view.state() as u32,
                );
            }
        }
    }
    let _ = frame;
}

// ---------------------------------------------------------------------------
// 0x8021B3DC - mux state 6, disconnect wait
// ---------------------------------------------------------------------------

/// Handles one event in RFCOMM mux state `6` (disconnect wait).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021B3DC`.
/// - Address: `0x8021B3DC`, extent `376` bytes, ending at the `bclr 20,0` at
///   `0x8021B550`.
/// - Table: slot `6` of `0x8034BD98` (word `0x8021AB30`, a `b` to this body).
/// - Observed: trace log when `>= 4`; events `1`/`2`/`5` release the CID and
///   either restart the port through `0x8021E628` or, when `+0x70` is set,
///   allocate a new CID with `0x802128A0(3,chan+0x62)`, report failure or
///   reseat the DLC, clear `+0x70`/`+0x6E`/`+0x6F` and enter state `1`; event
///   `3` closes through `0x8021CEB4`; event `4` frees the packet and calls
///   `0x8021CF64(chan,0,0)`; event `6` sets `+0x70`; event `8` is empty;
///   `0x0E` clears state and calls `0x802194F4`; others log the ignored state.
///
/// # Arguments
/// * `chan` - multiplexer block (r3).
/// * `event` - mux event id (r4).
/// * `frame` - event payload (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - all paths are literal; the `+0x70` reseat branch follows the
/// already-translated `runtime::bt::rfc_mx_sm_execute` state 6.
pub unsafe fn dispatch_chan_event_8021b3dc(chan: usize, event: u32, frame: usize) {
    let chan_view = RfcChan::at(chan);
    let trace = read_u8(0x803D_583C);
    if trace >= 4 {
        platform::call3(0x801F_9D30, 0x0009_0003, 0x8034_BFAC, event);
    }
    match event {
        1 | 2 | 5 => {
            platform::call1(0x8021_2DEC, chan_view.cid() as u32);
            if chan_view.unk_70() == 0 {
                platform::call1(0x8021_E628, chan as u32);
            } else {
                let new_cid =
                    (platform::call2(0x8021_28A0, 3, (chan + 0x62) as u32) & 0xFFFF) as u16;
                chan_view.set_cid(new_cid);
                if new_cid == 0 {
                    platform::call2(0x8021_87EC, chan as u32, 1);
                } else {
                    platform::call2(0x8021_AAD8, chan as u32, new_cid as u32);
                    chan_view.set_unk_70(0);
                    chan_view.set_unk_6e(0);
                    chan_view.set_unk_6f(0);
                    chan_view.set_state(1);
                }
            }
        }
        3 => {
            platform::call2(0x8021_CEB4, chan as u32, 0);
        }
        4 => {
            platform::call1(0x801F_7240, frame as u32);
            platform::call3(0x8021_CF64, chan as u32, 0, 0);
        }
        6 => chan_view.set_unk_70(1),
        8 => {}
        0x0E => {
            chan_view.set_state(0);
            platform::call1(0x8021_94F4, chan as u32);
        }
        _ => {
            if trace >= 4 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0003,
                    0x8034_BE08,
                    event,
                    chan_view.state() as u32,
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8021B7C8 - port state 0, closed
// ---------------------------------------------------------------------------

/// Handles one event for an RFCOMM port in state `0` (closed).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021B7C8`.
/// - Address: `0x8021B7C8`, extent `372` bytes, ending at the `bclr 20,0` at
///   `0x8021B938`.
/// - Table: reached by the `b 0x8021B7C8` at `0x8021B7AC` (state-0 arm of
///   `0x8021B738`); its own event arms are the jump table at `0x8034C0A8`.
/// - Observed: events `0`/`9` open the DLC with originator `0`/`1` and enter
///   state `3`/`2` through `0x802085C0(chan+0x62,3,orig,3,dlci>>1,0x8022E954,
///   port)`; event `4`/`0x0E` free the packet; `3` closes through
///   `0x8021CF64(chan,dlci,0)`; `2` calls `0x8021E9A8(port)`; `5` calls
///   `0x80219594(chan)` and logs the error state; `1`/`0x0D` return; other
///   events log the ignored state.
///
/// # Arguments
/// * `port` - RFCOMM DLC/port block (r3).
/// * `event` - port event id (r4).
/// * `packet` - event payload or 0 (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the open path and every event arm are literal; field roles follow
/// `runtime::bt::rfc_port_sm_execute` state 0.
pub unsafe fn dispatch_port_event_8021b7c8(port: usize, event: u32, packet: u32) {
    let port_view = RfcPort::at(port);
    let trace = read_u8(0x803D_583C);
    let open = |originator: u32, state: u32| {
        let dlci = port_view.dlci() as u32;
        port_view.set_state(state as u8);
        let chan = port_view.chan();
        platform::call7(
            0x8020_85C0,
            chan.wrapping_add(0x62),
            3,
            originator,
            3,
            dlci >> 1,
            0x8021_E954,
            port as u32,
        );
    };
    match event {
        0 => open(0, 3),
        9 => open(1, 2),
        1 => {}
        2 => {
            platform::call1(0x8021_E9A8, port as u32);
        }
        3 => {
            let chan = port_view.chan();
            platform::call3(
                0x8021_CF64,
                chan,
                port_view.dlci() as u32,
                0,
            );
        }
        4 => {
            platform::call1(0x801F_7240, packet);
            let chan = port_view.chan();
            platform::call3(0x8021_CF64, chan, port_view.dlci() as u32, 0);
        }
        5 => {
            let chan = port_view.chan();
            platform::call1(0x8021_9594, chan);
            if trace >= 1 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0000,
                    0x8034_C064,
                    port_view.state() as u32,
                    event,
                );
            }
        }
        0x0D => {}
        0x0E => {
            platform::call1(0x801F_7240, packet);
            if trace >= 2 {
                platform::call3(0x801F_9D30, 0x0009_0001, 0x8034_C084, event);
            }
        }
        _ => {
            if trace >= 2 {
                platform::call3(0x801F_9D30, 0x0009_0001, 0x8034_C084, event);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8021B93C - port state 1, wait for SABME confirmation
// ---------------------------------------------------------------------------

/// Handles one event for an RFCOMM port in state `1` (orig-wait-sec).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021B93C`.
/// - Address: `0x8021B93C`, extent `412` bytes, ending at the `bclr 20,0` at
///   `0x8021BAD4`.
/// - Table: reached by `b 0x8021B93C` at `0x8021B7B0`; event arms are the
///   table at `0x8034C110`.
/// - Observed: event `1` stops the timer and enters state `4` after sending
///   through `0x80218DDC`; `2`/`3` send/retry and call `0x8021E9A8`; `0`/`3`
///   also call `0x8021CEB4`; `4` frees the packet; `0x0C` stops the timer,
///   releases the DLC, clears `+0x69` and enters state `5`; `9`/`0x0B` log the
///   error state; `0x0E` frees the packet and logs the ignored state.
///
/// # Arguments
/// * `port` - RFCOMM DLC/port block (r3).
/// * `event` - port event id (r4).
/// * `packet` - event payload or 0 (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the table bounds, every callee and all state writes are literal.
pub unsafe fn dispatch_port_event_8021b93c(port: usize, event: u32, packet: u32) {
    let port_view = RfcPort::at(port);
    // Each arm loads `[port+0x6C]`, `[port+0x0D]` and `[chan+0x6A]` itself,
    // after any earlier call. Through the jump table `r6` holds the arm's
    // address, which the variadic trace calls see.
    let chan = || port_view.chan();
    let dlci = || port_view.dlci() as u32;
    let mtu = |chan: u32| read_u16(chan.wrapping_add(0x6A) as usize) as u32;
    let trace = || read_u8(0x803D_583C);
    match event {
        0 => {
            platform::call2(0x8021_CEB4, chan(), dlci());
        }
        1 => {
            platform::call1(0x8021_E7FC, port as u32);
            port_view.set_state(4);
            let chan = chan();
            platform::call4(0x8021_8DDC, chan, dlci(), mtu(chan), 0);
        }
        2 => {
            let chan = chan();
            platform::call4(0x8021_8DDC, chan, dlci(), mtu(chan), 1);
            platform::call1(0x8021_E9A8, port as u32);
        }
        3 => {
            platform::call2(0x8021_CEB4, chan(), dlci());
            let chan = chan();
            platform::call4(0x8021_8DDC, chan, dlci(), mtu(chan), 1);
            platform::call1(0x8021_E9A8, port as u32);
        }
        4 => {
            platform::call1(0x801F_7240, packet);
        }
        5 => {
            let chan = chan();
            port_view.set_state(0);
            platform::call4(0x8021_8DDC, chan, dlci(), mtu(chan), 1);
        }
        9 | 0x0B => {
            if trace() >= 1 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0000,
                    0x8034_C064,
                    port_view.state() as u32,
                    event,
                );
            }
        }
        0x0C => {
            platform::call2(0x8021_E77C, port as u32, 3);
            platform::call2(0x8021_D028, chan(), dlci());
            port_view.set_unk_69(0);
            port_view.set_state(5);
        }
        0x0D => {
            platform::call1(0x8021_E9A8, port as u32);
        }
        0x0E => {
            platform::call1(0x801F_7240, packet);
            if trace() >= 2 {
                platform::call4(0x801F_9D30, 0x0009_0001, 0x8034_C0E4, event, 0x8021_B9D8);
            }
        }
        6 | 7 | 8 | 0x0A => {
            if trace() >= 2 {
                platform::call4(0x801F_9D30, 0x0009_0001, 0x8034_C0E4, event, 0x8021_BA94);
            }
        }
        _ => {
            // `bgt` straight to the trace: `r6` is still the caller's.
            if trace() >= 2 {
                platform::call3(0x801F_9D30, 0x0009_0001, 0x8034_C0E4, event);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8021BAD8 - port state 3, terminate wait
// ---------------------------------------------------------------------------

/// Handles one event for an RFCOMM port in state `3` (term-wait-sec).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021BAD8`.
/// - Address: `0x8021BAD8`, extent `444` bytes, ending at the `bclr 20,0` at
///   `0x8021BC90`.
/// - Table: reached by `b 0x8021BAD8` at `0x8021B7B8`; event arms are the
///   table at `0x8034C1A8`.
/// - Observed: event `3` clears the address block, state and DLC through
///   `0x802089E4`/`0x8021CEB4`/`0x8021948C`; `4` frees the packet; `0x0B`
///   either closes (`frame[0]` non-zero) or reopens to state `4`; `0x0F`
///   either sends through `0x80218C9C` or closes and calls `0x80219A54(port,
///   0x0F)`; `0x0C` logs the error state; `0x0D` calls `0x8021E9A8`; `0x0E`
///   logs and frees; others log the ignored state.
///
/// # Arguments
/// * `port` - RFCOMM DLC/port block (r3).
/// * `event` - port event id (r4).
/// * `packet` - event payload or 0 (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - all arms and bounds are literal; the `0x0B`/`0x0F` frame tests are
/// the ones `runtime::bt::rfc_port_sm_execute` state 3 already documents.
pub unsafe fn dispatch_port_event_8021bad8(port: usize, event: u32, packet: u32) {
    let port_view = RfcPort::at(port);
    // Each arm loads `[port+0x6C]`, `[port+0x0D]` and `[chan+0x6A]` itself,
    // after any earlier call. `r7` is the string base `0x8034C050` and,
    // through the jump table, `r6` the arm's address; the variadic trace
    // calls see both.
    const STRINGS: u32 = 0x8034_C050;
    let chan = || port_view.chan();
    let dlci = || port_view.dlci() as u32;
    let trace = || read_u8(0x803D_583C);
    match event {
        0 => {}
        3 => {
            platform::call1(0x8020_89E4, chan().wrapping_add(0x62));
            port_view.set_state(0);
            platform::call2(0x8021_CEB4, chan(), dlci());
            platform::call2(0x8021_948C, chan(), dlci());
        }
        4 => {
            platform::call1(0x801F_7240, packet);
        }
        9 | 0x0C => {
            if trace() >= 1 {
                platform::call5(
                    0x801F_9D50,
                    0x0009_0000,
                    STRINGS + 0x14,
                    port_view.state() as u32,
                    event,
                    STRINGS,
                );
            }
        }
        0x0B => {
            if read_u8(packet as usize) == 0 {
                platform::call2(0x8021_CEB4, chan(), dlci());
                port_view.set_state(4);
            } else {
                let chan = chan();
                if chan != 0 {
                    platform::call3(0x8021_CF64, chan, dlci(), 1);
                }
            }
        }
        0x0D => {
            platform::call1(0x8020_89E4, chan().wrapping_add(0x62));
            platform::call1(0x8021_E9A8, port as u32);
        }
        0x0E => {
            if trace() >= 1 {
                platform::call5(0x801F_9D10, 0x0009_0001, STRINGS + 0xFC, packet, 0x8021_BBA8, STRINGS);
            }
            platform::call1(0x801F_7240, packet);
        }
        0x0F => {
            if read_u8(packet as usize) == 0 {
                let chan = chan();
                let mtu = read_u16(chan.wrapping_add(0x6A) as usize) as u32;
                platform::call3(0x8021_8C9C, chan, dlci(), mtu);
            } else {
                let chan = chan();
                if chan != 0 {
                    platform::call3(0x8021_CF64, chan, dlci(), 1);
                    platform::call2(0x8021_9A54, port as u32, 0x0F);
                }
            }
        }
        1 | 2 | 5..=8 | 0x0A => {
            if trace() >= 2 {
                platform::call5(0x801F_9D30, 0x0009_0001, STRINGS + 0x128, event, 0x8021_BC54, STRINGS);
            }
        }
        _ => {
            // `bgt` straight to the trace: `r6` is still the caller's.
            if trace() >= 2 {
                platform::call3(0x801F_9D30, 0x0009_0001, STRINGS + 0x128, event);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8021BC94 - port state 2, SABME wait for UA
// ---------------------------------------------------------------------------

/// Handles one event for an RFCOMM port in state `2` (sabme-wait-ua).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021BC94`.
/// - Address: `0x8021BC94`, extent `336` bytes, ending at the `bclr 20,0` at
///   `0x8021BDE0`.
/// - Table: reached by `b 0x8021BC94` at `0x8021B7B4`; event arms are the
///   table at `0x8034C248`.
/// - Observed: `0`/`9` log the error state; `4` frees the packet; `0x0C`
///   releases the address block through `0x802089E4` then calls
///   `0x8021E9A8`; `0x0E` logs and frees; `0x0F` with a zero first packet byte
///   closes the DLC and enters state `1`, otherwise sends `0x70` through
///   `0x80218DDC`; other events log the ignored state.
///
/// # Arguments
/// * `port` - RFCOMM DLC/port block (r3).
/// * `event` - port event id (r4).
/// * `packet` - event payload or 0 (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both `0x0F` branches, the state write and the callees are literal.
pub unsafe fn dispatch_port_event_8021bc94(port: usize, event: u32, packet: u32) {
    let port_view = RfcPort::at(port);
    let trace = read_u8(0x803D_583C);
    let dlci = port_view.dlci() as u32;
    let chan = port_view.chan();
    match event {
        0 | 9 => {
            if trace >= 1 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0000,
                    0x8034_C064,
                    port_view.state() as u32,
                    event,
                );
            }
        }
        4 => {
            platform::call1(0x801F_7240, packet);
        }
        0x0C => {
            platform::call1(0x8020_89E4, chan.wrapping_add(0x62));
            platform::call1(0x8021_E9A8, port as u32);
        }
        0x0E => {
            if trace >= 1 {
                platform::call2(0x801F_9D10, 0x0009_0001, 0x8034_C1E8);
            }
            platform::call1(0x801F_7240, packet);
        }
        0x0F => {
            if read_u8(packet as usize) == 0 {
                platform::call2(0x8021_CE04, chan, dlci);
                platform::call2(0x8021_E77C, port as u32, 0x3C);
                port_view.set_state(1);
            } else {
                platform::call4(0x8021_8DDC, chan, dlci, 0, 0x70);
                platform::call1(0x8021_E9A8, port as u32);
            }
        }
        _ => {
            if trace >= 2 {
                platform::call3(0x801F_9D30, 0x0009_0001, 0x8034_C218, event);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8021BDE4 - port state 4, opened
// ---------------------------------------------------------------------------

/// Handles one event for an RFCOMM port in state `4` (opened).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021BDE4`.
/// - Address: `0x8021BDE4`, extent `492` bytes, ending at the `bclr 20,0` at
///   `0x8021BFCC`.
/// - Table: reached by `b 0x8021BDE4` at `0x8021B7BC`; event arms are the
///   table at `0x8034C2AC`.
/// - Observed: `0`/`3` close through `0x8021CEB4` (`3` also calls
///   `0x8021948C` after clearing state); `2` calls `0x8021948C` then
///   `0x8021E9A8`; `4` sends the packet through `0x8021962C`; `5` calls
///   `0x80219594` and logs the error state; `0x0C` stops the timer, releases
///   the DLC, clears `+0x69` and enters state `5`; `0x0D` calls `0x8021E9A8`;
///   `0x0E` updates the credit grant in the packet and calls `0x8021D0D8`
///   plus `0x8021EB8C`; other events log the ignored state.
///
/// # Arguments
/// * `port` - RFCOMM DLC/port block (r3).
/// * `event` - port event id (r4).
/// * `packet` - event payload or 0 (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - all arms are literal; the credit arithmetic is the same
/// `+0x9A`/`+0x9C` pair documented for `runtime::bt::rfc_port_sm_execute` state 4.
pub unsafe fn dispatch_port_event_8021bde4(port: usize, event: u32, packet: u32) {
    let packet_view = Obj8021bde4::at(packet as usize);
    let port_view = RfcPort::at(port);
    let trace = read_u8(0x803D_583C);
    let dlci = port_view.dlci() as u32;
    let chan = port_view.chan();
    match event {
        0 => {
            platform::call2(0x8021_CEB4, chan, dlci);
        }
        1 => {}
        2 => {
            platform::call2(0x8021_948C, chan, dlci);
            platform::call1(0x8021_E9A8, port as u32);
        }
        3 => {
            port_view.set_state(0);
            platform::call2(0x8021_CEB4, chan, dlci);
            platform::call2(0x8021_948C, chan, dlci);
        }
        4 => {
            platform::call3(0x8021_962C, chan, dlci, packet);
        }
        5 => {
            platform::call1(0x8021_9594, chan);
            if trace >= 1 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0000,
                    0x8034_C064,
                    port_view.state() as u32,
                    event,
                );
            }
        }
        9 => {
            if trace >= 1 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0000,
                    0x8034_C064,
                    port_view.state() as u32,
                    event,
                );
            }
        }
        0x0C => {
            platform::call2(0x8021_E77C, port as u32, 3);
            platform::call2(0x8021_D028, chan, dlci);
            port_view.set_unk_69(0);
            port_view.set_state(5);
        }
        0x0D => {
            platform::call1(0x8021_E9A8, port as u32);
        }
        0x0E => {
            let mut grant = 0u16;
            if read_u8(chan.wrapping_add(0x72) as usize) == 2
                && (packet_view.unk_2() as u32) < port_view.unk_14() as u32
                && port_view.unk_3d() == 0
            {
                let lo = port_view.unk_9a();
                let hi = port_view.unk_9c();
                if (hi as u32) > (lo as u32) {
                    grant = hi.wrapping_sub(lo) & 0xFF;
                    port_view.set_unk_9a(hi);
                }
            }
            packet_view.set_unk_6(grant);
            platform::call3(0x8021_D0D8, chan, dlci, packet);
            platform::call1(0x8021_EB8C, port as u32);
        }
        _ => {
            if trace >= 2 {
                platform::call3(0x801F_9D30, 0x0009_0001, 0x8034_C288, event);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8021BFD0 - port state 5, disconnect wait for UA
// ---------------------------------------------------------------------------

/// Handles one event for an RFCOMM port in state `5` (disc-wait-ua).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021BFD0`.
/// - Address: `0x8021BFD0`, extent `284` bytes, ending at the `bclr 20,0` at
///   `0x8021C0E8`.
/// - Table: reached by `b 0x8021BFD0` at `0x8021B7C0`; event arms are the
///   table at `0x8034C314`.
/// - Observed: `0`/`3` close through `0x8021CF64(chan,dlci,1)`; `1` sets
///   `+0x74` and calls `0x8021E9A8`; `2`/`5`/`0x0D` call `0x8021E9A8`;
///   `4` frees the packet and closes with `0`; `9`/`0x0B` log the error state;
///   `0x0E` frees the packet without a trace line; other events log the
///   ignored state.
///
/// # Arguments
/// * `port` - RFCOMM DLC/port block (r3).
/// * `event` - port event id (r4).
/// * `packet` - event payload or 0 (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the table bounds, the `+0x74` store and every callee are literal.
pub unsafe fn dispatch_port_event_8021bfd0(port: usize, event: u32, packet: u32) {
    let port_view = RfcPort::at(port);
    let trace = read_u8(0x803D_583C);
    let dlci = port_view.dlci() as u32;
    let chan = port_view.chan();
    match event {
        0 | 3 => {
            platform::call3(0x8021_CF64, chan, dlci, 1);
        }
        1 => {
            let chan2 = port_view.chan();
            write_u8(chan2.wrapping_add(0x74) as usize, 1);
            platform::call1(0x8021_E9A8, port as u32);
        }
        2 | 5 | 0x0D => {
            platform::call1(0x8021_E9A8, port as u32);
        }
        4 => {
            platform::call1(0x801F_7240, packet);
            platform::call3(0x8021_CF64, chan, dlci, 0);
        }
        9 | 0x0B => {
            if trace >= 1 {
                platform::call4(
                    0x801F_9D50,
                    0x0009_0000,
                    0x8034_C064,
                    port_view.state() as u32,
                    event,
                );
            }
        }
        0x0E => {
            platform::call1(0x801F_7240, packet);
        }
        _ => {
            if trace >= 2 {
                platform::call3(0x801F_9D30, 0x0009_0001, 0x8034_C2E8, event);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Lane P54 - work/phase15/refslices/r20.tsv (unreferenced `.text` starts)
// ---------------------------------------------------------------------------
//
// These starts are in executable `.text` and no data word points at them
// (`scan-text.mjs`). They keep their `fn_<address>` names, carry
// `# Original (untabled)` and get no ledger row, `generated.rs` adapter or
// `#[no_mangle]` symbol. The `blr` entries are the empty leaf stubs between a
// `b` tail call and the next real body; the other entries are ordinary
// prologues. `work/phase15/lane-P54.md` records the skipped starts.

/// Builds and submits a quad from four integer extents, then closes the pen.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802377A0`.
/// - Address: `0x802377A0`, extent `188` bytes, ending at the `bclr 20,0` at
///   `0x8023785C`; three zero words follow.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: four floats come from the integer arguments with the
///   `xoris`/`0x4330000080000000` signed-int idiom (`f3 = r4`, `f4 = r4+r6`,
///   `f1 = r5`, `f2 = r5+r7`); `bl 0x801C1350(r1+0x38, f1..f6)` builds the
///   quad, `bl 0x801C9840(r1+0x38,1)` submits it, `bl 0x801C04D0(r1+8)` and
///   `bl 0x801C9940(r1+8,0)` reset/load a second matrix, and
///   `bl 0x801C9A60(0)` / `bl 0x80237610(this)` close the pen path. The frame
///   is `0x90` with the LR at `0x94`.
///
/// # Arguments
/// * `this` - object whose pen path is closed (r3).
/// * `arg4` - left/lower integer extent (r4).
/// * `arg5` - top/upper integer extent (r5).
/// * `arg6` - width added to `arg4` (r6).
/// * `arg7` - height added to `arg5` (r7).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `0x801C1350`/`0x801C9840` must accept a `0x30`-byte quad; the two stack
/// blocks are guest-local and must outlive the calls.
///
/// # Confidence
/// medium - every float source, offset and call is literal; the four integers'
/// role as a rectangle is inferred from `0x801C1350`'s six-extent quad.
pub unsafe fn build_rect_then_call_802377a0(this: u32, arg4: i32, arg5: i32, arg6: i32, arg7: i32) {
    let f3 = arg4 as f32;
    let f4 = arg4.wrapping_add(arg6) as f32;
    let f1 = arg5 as f32;
    let f2 = arg5.wrapping_add(arg7) as f32;
    let quad = crate::platform::GuestLocal::at_frame(0x38, [0u8; 0x30]);
    let matrix = crate::platform::GuestLocal::at_frame(0x08, [0u8; 0x30]);
    let build = platform::guest_fn!(0x801C_1350, fn(u32, f32, f32, f32, f32, f32, f32));
    // observed: `lfs f5,-0x4C14(r2)` / `lfs f6,-0x4C08(r2)`, the near and far planes.
    let near = platform::read_f32(0x8042_E46C);
    let far = platform::read_f32(0x8042_E478);
    build(quad.as_ptr() as u32, f1, f2, f3, f4, near, far);
    platform::call2(0x801C_9840, quad.as_ptr() as u32, 1);
    platform::call1(0x801C_04D0, matrix.as_mut_ptr() as u32);
    platform::call2(0x801C_9940, matrix.as_ptr() as u32, 0);
    platform::call1(0x801C_9A60, 0);
    platform::call1(0x8023_7610, this);
}

/// Prints a three-float vector, optionally with a name and a newline.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80238540`.
/// - Address: `0x80238540`, extent `136` bytes, ending at the `bclr 20,0` at
///   `0x802385C8`.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: `r5 != 0` selects the `"%s"` format at `0x804299E8` and passes
///   `r5`; otherwise it prints `"VEC3"` at `0x804299F0`. Both go through
///   `0x8015F730`. Then `<%f, %f, %f>` at `0x8034DF50` is printed with
///   `f1..f3` from `this+0/+4/+8`, and `r4 != 0` prints `"\n"` at
///   `0x804299EC`.
///
/// # Arguments
/// * `this` - vector whose three floats are printed (r3).
/// * `arg4` - non-zero prints the trailing newline (r4).
/// * `arg5` - optional name for the `"%s"` line (r5).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this .. this + 0x0C` must be readable; `arg5`, when non-zero, must point at
/// a NUL-terminated string.
///
/// # Confidence
/// high - every format address, branch and float load is literal.
pub unsafe fn print_vector_80238540(this: u32, arg4: u32, arg5: u32) {
    let obj80238540 = Obj80238540::at(this as usize);
    if arg5 != 0 {
        platform::call2(0x8015_F730, 0x8042_99E8, arg5);
    } else {
        platform::call1(0x8015_F730, 0x8042_99F0);
    }
    let f1 = obj80238540.unk_0();
    let f2 = obj80238540.unk_4();
    let f3 = obj80238540.unk_8();
    let print = platform::guest_fn!(0x8015_F730, fn(u32, f32, f32, f32));
    print(0x8034_DF50, f1, f2, f3);
    if arg4 != 0 {
        platform::call1(0x8015_F730, 0x8042_99EC);
    }
}

/// Runs `0x802418F0`, then the `0x802381A0` update when bit `0x08` is clear.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802419A0`.
/// - Address: `0x802419A0`, extent `80` bytes, ending at the `bclr 20,0` at
///   `0x802419F0`; three zero words follow.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: `bl 0x802418F0(this)`; `rlwinm. r0,[this],0,28,28` extracts bit
///   `0x08`; when the masked word is zero the body calls
///   `0x802381A0(r4, r4, this+4)` with `r4` copied into `r3` and `r4`.
///
/// # Arguments
/// * `this` - object whose flag word at `+0x00` is tested (r3).
/// * `arg4` - value passed twice and as the destination for `0x802381A0` (r4).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be readable at `+0x00..+0x04`; `0x802381A0` must accept `arg4`
/// as an object and `this+4` as its source.
///
/// # Confidence
/// high - the helper, the `0x08` mask and the three argument registers are
/// literal; the meaning of the flag is inferred.
pub unsafe fn get_anm_result_scaled_mtx_802419a0(this: u32, arg4: u32) {
    platform::call2(0x8024_18F0, this, arg4);
    if read_u32(this as usize) & 8 == 0 {
        platform::call3(0x8023_81A0, arg4, arg4, this.wrapping_add(4));
    }
}

/// Selects a 16-byte record through the `+0x10` offset word and tests one bit
/// of its table.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8023F250`.
/// - Address: `0x8023F250`, extent `284` bytes, ending at the `bclr 20,0` at
///   `0x8023F36C`.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: `r0 = [[this]+0x10]` is added to `[this]` when non-zero; then
///   `record = r0 + [[r0 + ((r4+1)<<4) + 0x14]]` when that offset is non-zero,
///   else `0`. Bit `0x02` of `[record+4]` selects either the literal `bit 0`
///   return or a table lookup: `f1` is clamped between the `u16` at
///   `[base+0x20]` and `0.0`, `floor` (`0x802E8084`) runs, and the `fctiwz`
///   result picks a bit from
///   `[record + 8 + ((i.rotate_left(29)) & 0x3FFFFFF8)]` with
///   `0x80000000 >> (i & 0x1F)`.
///
/// # Arguments
/// * `this` - object whose first word is the record table base (r3).
/// * `arg4` - record index; the body reads entry `arg4 + 1` (r4).
/// * `f1` - value clamped and quantised for the bit index.
///
/// # Returns
/// `1`/`0` from the selected bit (or bit 0 of the flags word).
///
/// # Safety
/// `this`, its table base and the selected `0x10`-stride record must be
/// readable through the indexed word.
///
/// # Confidence
/// medium - every mask, clamp branch and table offset is literal; the meaning
/// of the record and of the quantised float is inferred.
pub unsafe fn test_indexed_bit_8023f250(this: u32, arg4: u32, f1: f32) -> u32 {
    let base = read_u32(this as usize);
    let base_view = Obj8023f250::at(base as usize);
    let offset = base_view.unk_10();
    let table = if offset != 0 {
        base.wrapping_add(offset)
    } else {
        0
    };
    let record = if table != 0 {
        let offset = read_u32((table.wrapping_add((arg4.wrapping_add(1)) << 4) + 0x14) as usize);
        if offset != 0 {
            table.wrapping_add(offset)
        } else {
            0
        }
    } else {
        0
    };
    let record_view = Obj8023f250Record::at(record as usize);
    let flags = record_view.unk_4();
    if flags & 2 != 0 {
        return flags & 1;
    }
    // `f1 <= 0.0` takes the constant `0.0` at `r2-0x4B10` (so `-0.0` and
    // negatives become `+0.0`).
    let clamped = if f1 <= 0.0 {
        0.0
    } else {
        let limit = base_view.unk_20() as f32;
        if limit <= f1 {
            limit
        } else {
            f1
        }
    };
    let floor = platform::guest_fn!(0x802E_8084, fn(f64) -> f64);
    let index = crate::rel_fill::fctiwz(floor(clamped as f64) as f32) as i32;
    let offset = (index as u32).rotate_left(29) & 0x1FFF_FFFC;
    let bits = read_u32(record.wrapping_add(offset).wrapping_add(8) as usize);
    let mask = 0x8000_0000u32 >> ((index as u32) & 0x1F);
    ((bits & mask) != 0) as u32
}

/// Tests whether every entry of a `0x8035E140` container matches a key.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802426D0`.
/// - Address: `0x802426D0`, extent `360` bytes, ending at the `bclr 20,0` at
///   `0x80242838`.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: looks `[this] + [[this]+0x10]` up in the `0x8035E140`
///   container with `0x80239CC0(&key, &container)` and takes its count from
///   `[node+4]`; for each `i < count` it looks the same key up again, walks to
///   `[node + ((i+1)<<4) + 0x14]`, and calls
///   `0x80241C70(&element, &[arg4])`. The return value is `1` only when every
///   call returned non-zero. `bl 0x802DCD6C` is the `_savegpr_25` prologue and
///   `bl 0x802DCDB8` the matching restore; both are elided.
///
/// # Arguments
/// * `this` - object whose `+0x10` offset locates the key (r3).
/// * `arg4` - pointer to the key word handed to `0x80241C70` (r4).
///
/// # Returns
/// `1` when every entry matched, else `0`.
///
/// # Safety
/// `this` and `arg4` must be readable; the container and its 16-byte records
/// must be the `0x8035E140` list.
///
/// # Confidence
/// medium - both container calls, the record stride and the call shape are
/// literal; the meaning of the match is inferred from the boolean result.
pub unsafe fn validate_element_pairs_802426d0(this: u32, arg4: u32) -> u32 {
    let base = read_u32(this as usize);
    let offset = Obj802426d0::at(base as usize).unk_10();
    let key = if offset != 0 {
        base.wrapping_add(offset)
    } else {
        0
    };
    let mut value = crate::platform::GuestLocal::at_frame(0x10, key);
    let mut container = crate::platform::GuestLocal::at_frame(0x14, 0x8034_E140u32);
    let node = platform::call2(
        0x8023_9CC0,
        value.as_mut_ptr() as u32,
        container.as_mut_ptr() as u32,
    );
    let count = if node != 0 {
        Obj802426d0Node::at(node as usize).unk_4()
    } else {
        0
    };
    let mut ok = 1u32;
    let mut i = 0u32;
    while i < count {
        let base = read_u32(this as usize);
        let offset = Obj802426d0::at(base as usize).unk_10();
        let key = if offset != 0 {
            base.wrapping_add(offset)
        } else {
            0
        };
        let mut table = crate::platform::GuestLocal::at_frame(0x08, 0x8034_E140u32);
        let mut value = crate::platform::GuestLocal::at_frame(0x0C, key);
        let node = platform::call2(
            0x8023_9CC0,
            value.as_mut_ptr() as u32,
            table.as_mut_ptr() as u32,
        );
        let element = if node != 0 {
            let offset = read_u32((node + ((i.wrapping_add(1)) << 4) + 0x14) as usize);
            if offset != 0 {
                node.wrapping_add(offset)
            } else {
                0
            }
        } else {
            0
        };
        let mut pair = crate::platform::GuestLocal::at_frame(0x18, read_u32(arg4 as usize));
        let mut item = crate::platform::GuestLocal::at_frame(0x1C, element);
        let result = platform::call2(
            0x8024_1C70,
            item.as_mut_ptr() as u32,
            pair.as_mut_ptr() as u32,
        );
        ok = ((result != 0) && (ok != 0)) as u32;
        i = i.wrapping_add(1);
    }
    ok
}

/// Empty leaf: a lone `blr` after the `b 0x801C4780` tail.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8023E6F0`.
/// - Address: `0x8023E6F0`, extent `4` bytes, ending at the `bclr 20,0` at
///   `0x8023E6F0`; three zero words follow.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: the word before is `b 0x801C4780` at `0x8023E6EC`; the next
///   body starts at `0x8023E700`.
///
/// # Returns
/// Nothing - the empty leaf returns immediately.
///
/// # Confidence
/// high - the body is the single `blr`; no argument is invented.
pub unsafe fn noop_8023e6f0() {}

/// Empty leaf: a lone `blr` after the `b 0x801C4780` tail.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8023E7D0`.
/// - Address: `0x8023E7D0`, extent `4` bytes, ending at the `bclr 20,0` at
///   `0x8023E7D0`; three zero words follow.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: the word before is `b 0x801C4780` at `0x8023E7CC`; the next
///   body starts at `0x8023E7E0`.
///
/// # Returns
/// Nothing - the empty leaf returns immediately.
///
/// # Confidence
/// high - the body is the single `blr`; no argument is invented.
pub unsafe fn noop_8023e7d0() {}

/// Empty leaf: a lone `blr` after the `b 0x801C4780` tail.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8023E8BC`.
/// - Address: `0x8023E8BC`, extent `4` bytes, ending at the `bclr 20,0` at
///   `0x8023E8BC`; the next leaf body starts at `0x8023E8C0`.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: the word before is `b 0x801C4780` at `0x8023E8B8`.
///
/// # Returns
/// Nothing - the empty leaf returns immediately.
///
/// # Confidence
/// high - the body is the single `blr`; no argument is invented.
pub unsafe fn noop_8023e8bc() {}

/// Empty leaf: a lone `blr` after the `b 0x801C4780` tail.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8023EA10`.
/// - Address: `0x8023EA10`, extent `4` bytes, ending at the `bclr 20,0` at
///   `0x8023EA10`; three zero words follow.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: the word before is `b 0x801C4780` at `0x8023EA0C`; the next
///   body starts at `0x8023EA20`.
///
/// # Returns
/// Nothing - the empty leaf returns immediately.
///
/// # Confidence
/// high - the body is the single `blr`; no argument is invented.
pub unsafe fn noop_8023ea10() {}

/// Empty leaf: a lone `blr` after the `b 0x8023F250` tail.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80242FF0`.
/// - Address: `0x80242FF0`, extent `4` bytes, ending at the `bclr 20,0` at
///   `0x80242FF0`; three zero words follow.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: the word before is `b 0x8023F250` at `0x80242FEC`; the next
///   body starts with `stwu` at `0x80243000`.
///
/// # Returns
/// Nothing - the empty leaf returns immediately.
///
/// # Confidence
/// high - the body is the single `blr`; no argument is invented.
pub unsafe fn noop_80242ff0() {}

// ===========================================================================
// Lane P55 (refslices/r21) - 11 unreferenced `blr` leaves in
// `0x8024B01C..0x80265464`
// ===========================================================================
//
// `scan-text.mjs` found these prologue-shaped starts in executable `.text`
// that no data word in `main.dol` names. Each was re-read from
// `work/dol/main.elf`: the body is exactly one `blr` (`0x4E800020`), the
// preceding word is an unconditional tail branch, and the following words are
// a body boundary (zero padding and/or the next `stwu`/leaf). The bytes after
// the `blr` are not reachable from it.

// ---------------------------------------------------------------------------
// 0x8024B01C - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8024B01C`.
/// - Address: `0x8024B01C`, extent `4` bytes, the single word `blr` at
///   `0x8024B01C`; the preceding word is the `b 0x801C04D0` at `0x8024B018`,
///   and the next body starts with `stwu r1,-0x10(r1)` at `0x8024B020`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r21.tsv`), and no direct `b`/`bl`/`bc` in the image
///   targets it.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data and
/// by direct branches, and the neighbours are a tail branch and a body start.
pub unsafe fn noop_8024b01c() {}

// ---------------------------------------------------------------------------
// 0x8024C0D4 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8024C0D4`.
/// - Address: `0x8024C0D4`, extent `4` bytes, the single word `blr` at
///   `0x8024C0D4`; the preceding word is the `b 0x8023D5B0` at `0x8024C0D0`,
///   and two zero words follow, then `stwu r1,-0xB0(r1)` at `0x8024C0E0`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r21.tsv`), and no direct `b`/`bl`/`bc` in the image
///   targets it.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data and
/// by direct branches, and the neighbours are a tail branch and a body start.
pub unsafe fn noop_8024c0d4() {}

// ---------------------------------------------------------------------------
// 0x802544C0 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802544C0`.
/// - Address: `0x802544C0`, extent `4` bytes, the single word `blr` at
///   `0x802544C0`; the preceding word is the `b 0x801C9C60` at `0x802544BC`,
///   and three zero words follow, then the next body starts `lwz r4,0x0(r3)` at `0x802544D0`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r21.tsv`), and no direct `b`/`bl`/`bc` in the image
///   targets it.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data and
/// by direct branches, and the neighbours are a tail branch and a body start.
pub unsafe fn noop_802544c0() {}

// ---------------------------------------------------------------------------
// 0x802544E8 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802544E8`.
/// - Address: `0x802544E8`, extent `4` bytes, the single word `blr` at
///   `0x802544E8`; the preceding word is the `b 0x801C9D20` at `0x802544E4`,
///   and one zero word follows, then `stwu r1,-0xA0(r1)` at `0x802544F0`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r21.tsv`), and no direct `b`/`bl`/`bc` in the image
///   targets it.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data and
/// by direct branches, and the neighbours are a tail branch and a body start.
pub unsafe fn noop_802544e8() {}

// ---------------------------------------------------------------------------
// 0x8025EB14 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025EB14`.
/// - Address: `0x8025EB14`, extent `4` bytes, the single word `blr` at
///   `0x8025EB14`; the preceding word is the `b 0x8025BD70` at `0x8025EB10`,
///   and two zero words follow, then the next body starts `cmpwi r4,5` at `0x8025EB20`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r21.tsv`), and no direct `b`/`bl`/`bc` in the image
///   targets it.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data and
/// by direct branches, and the neighbours are a tail branch and a body start.
pub unsafe fn noop_8025eb14() {}

// ---------------------------------------------------------------------------
// 0x8025EB34 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025EB34`.
/// - Address: `0x8025EB34`, extent `4` bytes, the single word `blr` at
///   `0x8025EB34`; the preceding word is the `b 0x8025BDD0` at `0x8025EB30`,
///   and two zero words follow, then `stwu r1,-0x10(r1)` at `0x8025EB40`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r21.tsv`), and no direct `b`/`bl`/`bc` in the image
///   targets it.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data and
/// by direct branches, and the neighbours are a tail branch and a body start.
pub unsafe fn noop_8025eb34() {}

// ---------------------------------------------------------------------------
// 0x8025F3AC - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025F3AC`.
/// - Address: `0x8025F3AC`, extent `4` bytes, the single word `blr` at
///   `0x8025F3AC`; the preceding word is the `b 0x801C8B50` at `0x8025F3A8`,
///   and the next body starts with `stwu r1,-0x20(r1)` at `0x8025F3B0`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r21.tsv`), and no direct `b`/`bl`/`bc` in the image
///   targets it.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data and
/// by direct branches, and the neighbours are a tail branch and a body start.
pub unsafe fn noop_8025f3ac() {}

// ---------------------------------------------------------------------------
// 0x8025F6A8 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025F6A8`.
/// - Address: `0x8025F6A8`, extent `4` bytes, the single word `blr` at
///   `0x8025F6A8`; the preceding word is the `b 0x801C66F0` at `0x8025F6A4`,
///   and one zero word follows, then the next body starts `cmpwi r4,0` at `0x8025F6B0`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r21.tsv`), and no direct `b`/`bl`/`bc` in the image
///   targets it.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data and
/// by direct branches, and the neighbours are a tail branch and a body start.
pub unsafe fn noop_8025f6a8() {}

// ---------------------------------------------------------------------------
// 0x8025F6C8 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025F6C8`.
/// - Address: `0x8025F6C8`, extent `4` bytes, the single word `blr` at
///   `0x8025F6C8`; the preceding word is the `b 0x801C6730` at `0x8025F6C4`,
///   and one zero word follows, then `stwu r1,-0x150(r1)` at `0x8025F6D0`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r21.tsv`), and no direct `b`/`bl`/`bc` in the image
///   targets it.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data and
/// by direct branches, and the neighbours are a tail branch and a body start.
pub unsafe fn noop_8025f6c8() {}

// ---------------------------------------------------------------------------
// 0x802627D0 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802627D0`.
/// - Address: `0x802627D0`, extent `4` bytes, the single word `blr` at
///   `0x802627D0`; the preceding word is the `b 0x801A0510` at `0x802627CC`,
///   and three zero words follow, then `stwu r1,-0x10(r1)` at `0x802627E0`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r21.tsv`), and no direct `b`/`bl`/`bc` in the image
///   targets it.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data and
/// by direct branches, and the neighbours are a tail branch and a body start.
pub unsafe fn noop_802627d0() {}

// ---------------------------------------------------------------------------
// 0x80265464 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80265464`.
/// - Address: `0x80265464`, extent `4` bytes, the single word `blr` at
///   `0x80265464`; the preceding word is the `b 0x801D4D60` at `0x80265460`,
///   and two zero words follow, then `stwu r1,-0x10(r1)` at `0x80265470`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r21.tsv`), and no direct `b`/`bl`/`bc` in the image
///   targets it.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data and
/// by direct branches, and the neighbours are a tail branch and a body start.
pub unsafe fn noop_80265464() {}

// ---------------------------------------------------------------------------
// 0x80242EB0 - publish each track record's +0x0C value into the +0x14 table
// ---------------------------------------------------------------------------

/// Walks the `+0x2C` record block, resolves each `0x10`-byte entry's `+0x24`
/// sub-record, asks `0x8023B250` for it and stores `value << 1` in the
/// `+0x14` table; then notifies `0x80249C60`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80242EB0`.
/// - Address: `0x80242EB0`, extent `260` bytes, ending at the `bclr 20,0` at
///   `0x80242FB0`; the preceding two words are zero.
/// - Table: slot `10` of the run at `0x8034E1A8` (word at `0x8034E1D0`), role
///   unknown.
/// - Observed: `r5 = [this+0x2C]`, `r31 = lhz [r5+0x22]`; for `r29 < r31`:
///   `r0 = [ [this+0x2C]+0x10 ]` and, when non-zero, `r0 += [this+0x2C]`;
///   `r3 = (r29<<4 & 0x0FFFF0) + r0`, `r3 = [r3+0x24]`, `r5 = r0 + r3`;
///   `r0 = [r5]`, `r5 = r5 + r0 - 4`, `r0` stored at `r1+8`;
///   `0x8023B250(arg4, r1+8, r5)`; when non-zero, `r4 = [this+0x14]`,
///   `r0 = [r3+0x0C] << 1`, `sthx r29,r4,r0` and the returned flag becomes
///   `1`; finally `0x80249C60(this, 4, 1)` and the flag is returned.
///
/// # Arguments
/// * `this` - object with the record block at `+0x2C` and the index table at
///   `+0x14` (r3).
/// * `arg4` - key forwarded to `0x8023B250` (r4).
///
/// # Returns
/// `1` when at least one record was published, otherwise `0`.
///
/// # Confidence
/// medium - every offset, call and store is literal; the `+0x2C` record layout
/// and the two-pointer chain are unnamed, and the original assumes the
/// `+0x10`/`+0x24` intermediates are non-null.
pub unsafe fn build_index_map_80242eb0(this: u32, arg4: u32) -> u32 {
    let base = this as usize;
    let base_view = Obj80242eb0::at(base);
    let header = base_view.unk_2c();
    let header_view = Obj80242eb0Header::at(header as usize);
    let count = header_view.unk_22() as u32;
    let mut found = 0u32;
    let mut index = 0u32;
    if count != 0 {
        loop {
            let record = base_view.unk_2c() as usize;
            let record_view = Obj80242eb0Header::at(record);
            let offset = record_view.unk_10();
            let table = if offset != 0 { record.wrapping_add(offset as usize) } else { 0 };
            let mut entry = 0usize;
            if table != 0 {
                let sub = read_u32(table + ((index << 4) & 0x000F_FFF0) as usize + 0x24);
                if sub != 0 {
                    entry = table + sub as usize;
                }
            }
            let query = if entry != 0 {
                (entry + read_u32(entry) as usize).wrapping_sub(4) as u32
            } else {
                0
            };
            let mut slot = GuestLocal::at_frame(8, query);
            let object = platform::call3(
                0x8023_B250,
                arg4,
                slot.as_ptr() as u32,
                query,
            );
            let object_view = Nw4rG3dResNode::at(object as usize);
            if object != 0 {
                let value = object_view.unk_c();
                let target = base_view.unk_14() as usize;
                write_u16(target + (value << 1) as usize, index as u16);
                found = 1;
            }
            index = index.wrapping_add(1);
            if index & 0xFFFF >= count {
                break;
            }
        }
    }
    platform::call3(0x8024_9C60, this, 4, 1);
    found
}

// ---------------------------------------------------------------------------
// 0x802476C0 - run virtual slot +0x14 and return its result plus 4
// ---------------------------------------------------------------------------

/// Calls the object's virtual slot `+0x14` and returns the result advanced by
/// four bytes.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802476C0`.
/// - Address: `0x802476C0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x802476EC`; the preceding two words are zero.
/// - Table: slot `2` of the run at `0x8034E550` (word at `0x8034E558`), role
///   unknown.
/// - Observed: `lwz r12,0(r3)` / `lwz r12,0x14(r12)` / `bcctr`;
///   `addi r3,r3,4`; epilogue and `bclr 20,0`.
///
/// # Arguments
/// * `this` - object whose virtual slot `+0x14` is called (r3).
///
/// # Returns
/// The slot's `r3` value plus `4`.
///
/// # Confidence
/// high - the virtual slot, the `+4` and the return are literal.
pub unsafe fn call_vslot14_plus4_802476c0(this: u32) -> u32 {
    let vtable = read_u32(this as usize);
    let method = read_u32(vtable as usize + crate::game::vslot::NW4R_G3D_ANM_OBJ_TEX_SRT_GET_TYPE_OBJ);
    platform::call1(method as usize, this).wrapping_add(4)
}

// ---------------------------------------------------------------------------
// 0x80247790 - null-guarded teardown of a record, returns the receiver
// ---------------------------------------------------------------------------

/// Runs the `0x80249A70(this, 0)` teardown when `this` is non-null and returns
/// `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80247790`.
/// - Address: `0x80247790`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x802477CC`; the preceding two words are zero.
/// - Table: slot `0` of the run at `0x8034E6A0` (word at `0x8034E6A0`), role
///   unknown.
/// - Observed: `cmpi r3,0` guards the body; the same null test is emitted a
///   second time; `li r4,0` / `bl 0x80249A70`; `mr r3,r31` returns the saved
///   receiver.
///
/// # Arguments
/// * `this` - record to tear down (r3); may be null.
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the null guards, the teardown call and the return are literal.
pub unsafe fn release_if_nonnull_80247790(this: u32) -> u32 {
    if this != 0 {
        platform::call2(0x8024_9A70, this, 0);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x802496E0 - run virtual slot +0x14 and return its result plus 4
// ---------------------------------------------------------------------------

/// Calls the object's virtual slot `+0x14` and returns the result advanced by
/// four bytes.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802496E0`.
/// - Address: `0x802496E0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x8024970C`; the preceding two words are zero.
/// - Table: slot `2` of the run at `0x8034E6A0` (word at `0x8034E6A8`), role
///   unknown.
/// - Observed: `lwz r12,0(r3)` / `lwz r12,0x14(r12)` / `bcctr`;
///   `addi r3,r3,4`; epilogue and `bclr 20,0`.
///
/// # Arguments
/// * `this` - object whose virtual slot `+0x14` is called (r3).
///
/// # Returns
/// The slot's `r3` value plus `4`.
///
/// # Confidence
/// high - the virtual slot, the `+4` and the return are literal.
pub unsafe fn call_vslot14_plus4_802496e0(this: u32) -> u32 {
    let vtable = read_u32(this as usize);
    let method = read_u32(vtable as usize + crate::game::vslot::NW4R_G3D_ANM_OBJ_CHR_GET_TYPE_OBJ);
    platform::call1(method as usize, this).wrapping_add(4)
}

// ---------------------------------------------------------------------------
// 0x80249BA0 - run virtual slot +0x14 and return its result plus 4
// ---------------------------------------------------------------------------

/// Calls the object's virtual slot `+0x14` and returns the result advanced by
/// four bytes.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80249BA0`.
/// - Address: `0x80249BA0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x80249BCC`; the preceding two words are zero.
/// - Table: slot `2` of the run at `0x8034E6F8` (word at `0x8034E700`), role
///   unknown.
/// - Observed: `lwz r12,0(r3)` / `lwz r12,0x14(r12)` / `bcctr`;
///   `addi r3,r3,4`; epilogue and `bclr 20,0`.
///
/// # Arguments
/// * `this` - object whose virtual slot `+0x14` is called (r3).
///
/// # Returns
/// The slot's `r3` value plus `4`.
///
/// # Confidence
/// high - the virtual slot, the `+4` and the return are literal.
pub unsafe fn call_vslot14_plus4_80249ba0(this: u32) -> u32 {
    let vtable = read_u32(this as usize);
    let method = read_u32(vtable as usize + crate::game::vslot::NW4R_G3D_G3D_OBJ_GET_TYPE_OBJ);
    platform::call1(method as usize, this).wrapping_add(4)
}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P67 - slice u2/u08 (0x8024D750..0x8027CE00)
// ---------------------------------------------------------------------------
//
// Two starts of this slice fall in this range (`0x802589A0`, `0x80259560`).
// They have no `functions.tsv` row, so they stay staged here with
// `# Original (untabled)` and no ledger row, `generated.rs` adapter or
// `#[no_mangle]` symbol. The rest of the slice is in `r80260_802ed.rs`; the
// full report is `work/phase15/lane-P67.md`.
// ---------------------------------------------------------------------------

/// State word read by [`register_entry_in_lists_80259560`] (`r13 - 0x49B0`, SDA1 `0x8042F680`).
const P67_SDA_VALIDATE: usize = crate::boot::entry::SDA1_BASE - 0x49B0;

// ---------------------------------------------------------------------------
// 0x802589A0 - run virtual slot +0x14 and return its result plus 4
// ---------------------------------------------------------------------------

/// Calls the object's virtual slot `+0x14` and returns the result advanced by
/// four bytes.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802589A0`.
/// - Address: `0x802589A0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x802589CC`; the preceding word is zero and the next body starts at
///   `0x802589D0` (`li r3,0x80308F98`).
/// - Table: slot `2` of the run at `0x8034E804` (word at `0x8034E80C`), an
///   OS-layer vtable whose slot `0` (`0x8034E804`) is the base destructor
///   `0x802571F0`.
/// - Observed: `lwz r12,0(r3)` / `lwz r12,0x14(r12)` / `bcctr 20,0`;
///   `addi r3,r3,4`; epilogue and `bclr 20,0`.
///
/// # Arguments
/// * `this` - object whose virtual slot `+0x14` is called (r3).
///
/// # Returns
/// The slot's `r3` value plus `4`.
///
/// # Confidence
/// high - the virtual slot, the `+4` and the epilogue are literal; it is the
/// same shape as the staged `0x802496E0`/`0x80249BA0`.
pub unsafe fn call_vslot14_plus4_802589a0(this: u32) -> u32 {
    let vtable = read_u32(this as usize);
    let method = read_u32(vtable as usize + crate::game::vslot::NW4R_G3D_SCN_OBJ_GET_TYPE_OBJ);
    platform::call1(method as usize, this).wrapping_add(4)
}

// ---------------------------------------------------------------------------
// 0x80259560 - validate an entry and push it into the two +0x04/+0x08 lists
// ---------------------------------------------------------------------------

/// Registers one entry in the two word lists at `+0x04`/`+0x08`, after
/// optionally validating it against the sound/sequence manager.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80259560`.
/// - Address: `0x80259560`, extent `288` bytes, ending at the `bclr 20,0` at
///   `0x8025967C`; the next body starts at `0x80259680`.
/// - Table: slot `1` of the run at `0x8034E830` (word at `0x8034E834`), role
///   unknown.
/// - Observed: `lwz r0,-0x49B0(r13)` (`0x8042ACD0`) gates the validation:
///   virtual slot `+0x24` of `r4` with `(r4=9, r5=&r1+8)`; when the reply word
///   is non-zero, `0x802577D0(r4, 1, &r1+0x10)` fills six words and
///   `0x80239780(manager, &r1+0x10)` maps `0` to the return value `2` and `1`
///   to flag `1`. When `r5 != 0`, `r4` is stored at
///   `[this+0x04][[this+0x10]]` and `+0x10` is bumped, unless that index
///   already reached `[this+0x0C]`; `r6 != 0` does the same with `+0x08` and
///   `+0x14`, then the flag is returned.
///
/// # Arguments
/// * `this` - object owning the two lists (r3).
/// * `entry` - entry registered and validated (r4).
/// * `flag5`/`flag6` - when non-zero, push into the first/second list (r5/r6).
///
/// # Returns
/// `0` normally, `1` when the validation replied `1`, `2` when it replied `0`.
///
/// # Safety
/// `this` must be writable at `+0x04`..`+0x14`; a non-zero `flag5`/`flag6`
/// must name a list whose base and capacity words are live, and `entry` must
/// carry the vtable whose `+0x24` slot is called.
///
/// # Confidence
/// medium - every offset, call and comparison is literal; the manager meaning
/// and the two lists are inferred from the accesses.
pub unsafe fn register_entry_in_lists_80259560(this: u32, entry: u32, flag5: u32, flag6: u32) -> u32 {
    let obj80259560 = Obj80259560::at(this as usize);
    let mut result = 0u32;
    if read_u32(P67_SDA_VALIDATE) != 0 {
        let reply = crate::platform::GuestLocal::at_frame_unwritten(0x08, 0u32);
        let vtable = read_u32(entry as usize);
        let method = read_u32(vtable as usize + crate::game::vslot::NW4R_G3D_SCN_OBJ_GET_SCN_OBJ_OPTION);
        platform::call3(method as usize, entry, 9, reply.as_ptr() as u32);
        if read_u32(reply.as_ptr() as usize) != 0 {
            let record = crate::platform::GuestLocal::at_frame(0x10, [0u32; 6]);
            platform::call3(0x8025_77D0, entry, 1, record.as_ptr() as u32);
            let status = platform::call2(
                0x8023_9780,
                read_u32(P67_SDA_VALIDATE),
                record.as_ptr() as u32,
            );
            if status == 0 {
                return 2;
            }
            if status == 1 {
                result = 1;
            }
        }
    }
    if flag5 != 0 {
        let count = obj80259560.unk_10();
        let capacity = obj80259560.unk_c();
        if count >= capacity {
            return result;
        }
        let base = obj80259560.unk_4();
        Obj80259560Base::at(base as usize).set_unk_0_by_4((count as usize), entry);
        obj80259560.set_unk_10(count + 1);
    }
    if flag6 != 0 {
        let count = obj80259560.unk_14();
        let capacity = obj80259560.unk_c();
        if count >= capacity {
            return result;
        }
        let base = obj80259560.unk_8();
        Obj80259560Base::at(base as usize).set_unk_0_by_4((count as usize), entry);
        obj80259560.set_unk_14(count + 1);
    }
    result
}

// ===========================================================================
// Lane P83 (unreferenced `.text` slice `v13`) - one empty leaf and eight
// L2CAP state-machine steps in `0x80213288..0x80214574`
// ===========================================================================
//
// The eight stwu bodies are dispatch steps of the Bluetooth host stack's
// L2CAP layer: each logs `"L2CAP - st: ... evt: %d"` from the strings at
// `0x8034A950..0x8034B0F0` and then switches on `event - 3` through a jump
// table in the same literal pool. `this+0x30` points at a callback block
// whose `+0x08`, `+0x10`, `+0x14`, `+0x18`, `+0x1C`, `+0x20` and `+0x24`
// words are the L2CAP indication/confirmation callbacks; `this+0x14` is the
// 16-bit CID and `this+0x04` the state word. `0x803D4C40` is the debug level
// that gates the two report helpers `0x801F9D30`/`0x801F9D50`. Extents are
// from recursive descent on `work/dol/main.elf` (tables read from the image).
// ---------------------------------------------------------------------------
// 0x80213288 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80213288`.
/// - Address: `0x80213288`, extent `4` bytes, the single word `blr` at
///   `0x80213288`; the preceding words are two tail branches
///   (`b 0x80214238`, `b 0x8021441C`) and the next body starts at
///   `0x8021328C`.
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`.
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
/// high - the 4-byte body is exactly one `blr`, preceded by unconditional
/// tail branches and followed by a new function prologue.
pub unsafe fn noop_80213288() {}

// ---------------------------------------------------------------------------
// 0x80213520 - L2CAP ORIG_W4_SEC_COMP event step
// ---------------------------------------------------------------------------

/// Dispatches one `ORIG_W4_SEC_COMP` L2CAP event and runs the result callback.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80213520`.
/// - Address: `0x80213520`, extent `364` bytes, ending at the `bclr 20,0` at
///   `0x8021368C`.
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`. Its own dispatch table is `0x8034AAB4`
///   (27 words, indexes `event-3`).
/// - Observed: logs `"L2CAP - st: ORIG_W4_SEC_COMP evt: %d"` when
///   `0x803D4C40 >= 4`, then switches: event 3 logs
///   `"L2CAP - Calling Disconnect_Ind_Cb(), CID"` and tail-calls callback
///   `[+0x30]+0x18`; event 7 stores state 3, calls `0x801FA320(this+24,3,60)`
///   and `0x80216D94`; event 8 logs `"ConnectCfm_Cb"` and tail-calls
///   `[+0x30]+0x08`; events 19 and 29 call `0x801F7240(arg)`; event 26 calls
///   `0x802089E4([this+0x10]+42)` and `0x80217DE4(this)`; all other events
///   return.
///
/// # Arguments
/// * `this` - L2CAP control block; `+0x14` is the CID, `+0x30` the callbacks.
/// * `event` - event code; the table index is `event - 3`.
/// * `arg` - event payload forwarded to `0x801F7240`.
///
/// # Returns
/// Nothing; like the original, the callback's `r3` is not consumed here.
///
/// # Safety
/// `this` must carry a valid `+0x30` callback block when an arm calls through
/// it.
///
/// # Confidence
/// medium - every branch, table entry, store and call is literal; the L2CAP
/// state names come from the format strings, the callback roles are inferred
/// from their slots.
pub unsafe fn dispatch_ccb_event_80213520(this: usize, event: u32, arg: u32) {
    let l2cap_ccb = L2capCcb::at(this);
    let id = l2cap_ccb.local_cid() as u32;
    if read_u8(0x803D_4C40) >= 4 {
        platform::call3(0x801F_9D30, 0x80003, 0x8034_AA8C, event);
    }
    match event.wrapping_sub(3) {
        0 => {
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(0x801F_9D30, 0x80002, 0x8034_A990, id);
            }
            platform::call1(0x8021_7DE4, this as u32);
            let cb = l2cap_ccb.callbacks() as usize;
            platform::call2(Obj80213520::at(cb).unk_18() as usize, id, 0);
        }
        4 => {
            l2cap_ccb.set_state(3);
            platform::call3(0x801F_A320, this as u32 + 0x18, 3, 60);
            platform::call1(0x8021_6D94, this as u32);
            l2cap_ccb.set_unk_37(0);
        }
        5 => {
            if read_u8(0x803D_4C40) >= 3 {
                platform::call4(0x801F_9D50, 0x80002, 0x8034_A9D4, id, 5);
            }
            platform::call1(0x8021_7DE4, this as u32);
            let cb = l2cap_ccb.callbacks() as usize;
            platform::call2(Obj80213520::at(cb).unk_8() as usize, id, 5);
        }
        16 | 26 => {
            platform::call1(0x801F_7240, arg);
        }
        23 => {
            let stream = l2cap_ccb.unk_10().wrapping_add(42);
            platform::call1(0x8020_89E4, stream);
            platform::call1(0x8021_7DE4, this as u32);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x80213690 - L2CAP TERM_W4_SEC_COMP event step
// ---------------------------------------------------------------------------

/// Dispatches one `TERM_W4_SEC_COMP` L2CAP event.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80213690`.
/// - Address: `0x80213690`, extent `356` bytes, ending at the `bclr 20,0` at
///   `0x802137F4`.
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`. Its own dispatch table is `0x8034AB78`
///   (27 words, indexes `event-3`).
/// - Observed: logs `"L2CAP - st: TERM_W4_SEC_COMP evt: %d"` when the level
///   is at least 4; event 3 calls `0x802089E4([+0x10]+42)` and `0x80217DE4`;
///   event 7 stores state 4, calls `0x801FA320(this+24,3,60)`, logs
///   `"Calling Connect_Ind_Cb(), CID"` and tail-calls `[+0x30]+0x04` with
///   `(this+0x10)+42`, the CID, `[ctx+2]` and `this+0x36`; event 8 calls
///   `0x80216E58(this,3,0)` and `0x80217DE4`; event 17 calls `0x80217868`,
///   `0x802089E4` and `0x80217DE4`; events 19/29 call `0x801F7240(arg)`;
///   event 26 calls `0x80217DE4(this)`.
///
/// # Arguments
/// * `this` - L2CAP control block; `+0x14` CID, `+0x30` callbacks.
/// * `event` - event code; table index `event - 3`.
/// * `arg` - payload forwarded to `0x801F7240`.
///
/// # Returns
/// Nothing; callback results are not consumed.
///
/// # Safety
/// `this` must carry a valid `+0x30` callback block when an arm uses it.
///
/// # Confidence
/// medium - branches, table words and calls are literal; callback roles are
/// inferred from the slot order and format strings.
pub unsafe fn dispatch_ccb_event_80213690(this: usize, event: u32, arg: u32) {
    let l2cap_ccb = L2capCcb::at(this);
    if read_u8(0x803D_4C40) >= 4 {
        platform::call3(0x801F_9D30, 0x80003, 0x8034_AB20, event);
    }
    let id = l2cap_ccb.local_cid() as u32;
    match event.wrapping_sub(3) {
        0 => {
            platform::call1(0x8020_89E4, l2cap_ccb.unk_10().wrapping_add(42));
            platform::call1(0x8021_7DE4, this as u32);
        }
        4 => {
            l2cap_ccb.set_state(4);
            platform::call3(0x801F_A320, this as u32 + 0x18, 3, 60);
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(0x801F_9D30, 0x80002, 0x8034_AB48, id);
            }
            let cb = l2cap_ccb.callbacks() as usize;
            let cb_view = Obj80213690::at(cb);
            platform::call4(
                cb_view.unk_4() as usize,
                l2cap_ccb.unk_10().wrapping_add(42),
                id,
                cb_view.unk_2() as u32,
                l2cap_ccb.unk_36() as u32,
            );
        }
        5 => {
            platform::call3(0x8021_6E58, this as u32, 3, 0);
            platform::call1(0x8021_7DE4, this as u32);
        }
        14 => {
            platform::call4(
                0x8021_7868,
                l2cap_ccb.unk_10(),
                l2cap_ccb.unk_36() as u32,
                id,
                l2cap_ccb.unk_16() as u32,
            );
            platform::call1(0x8020_89E4, l2cap_ccb.unk_10().wrapping_add(42));
            platform::call1(0x8021_7DE4, this as u32);
        }
        16 | 26 => {
            platform::call1(0x801F_7240, arg);
        }
        23 => {
            platform::call1(0x8021_7DE4, this as u32);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x802137F8 - L2CAP W4_L2CAP_CON_RSP event step
// ---------------------------------------------------------------------------

/// Dispatches one `W4_L2CAP_CON_RSP` L2CAP event.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802137F8`.
/// - Address: `0x802137F8`, extent `576` bytes, ending at the `bclr 20,0` at
///   `0x80213A38`.
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`. Its own dispatch table is `0x8034ACE0`
///   (28 words, indexes `event-3`).
/// - Observed: logs `"L2CAP - st: W4_L2CAP_CON_RSP evt: %d"` at level 4;
///   event 3 clears `+0x04`, logs the disconnect indication and tail-calls
///   `[+0x30]+0x18`; event 11 copies `arg+0x0E` to `this+0x16`, stores state
///   5, calls `0x801FA320` and `[+0x30]+0x08(id,0,ctx)`; event 12 calls
///   `0x801FA320(this+24,3,120)` then `[+0x30]+0x0C`; event 13 logs
///   `Connect_Cfm_Cb` and tail-calls `[+0x30]+0x08`; event 30 logs and calls
///   `[+0x30]+0x08(id,0xEEEE)`; event 26 calls `0x80217DE4(this)`; events
///   19/29 call `0x801F7240(arg)`.
///
/// # Arguments
/// * `this` - L2CAP control block; `+0x14` CID, `+0x30` callbacks.
/// * `event` - event code; table index `event - 3`.
/// * `arg` - connection response record (`+0x0E`/`+0x0A` halfwords).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// A non-null `arg` must point at the response record the original reads, and
/// `this+0x30` must hold live callbacks.
///
/// # Confidence
/// medium - all instructions and table entries are literal; the record and
/// callback roles are inferred from the L2CAP format strings.
pub unsafe fn dispatch_ccb_event_802137f8(this: usize, event: u32, arg: u32) {
    let l2cap_ccb = L2capCcb::at(this);
    // Entry loads: `r7 = [this+0x30]`, `r28 = [r7+0x18]`, `r27 = [r7+0x08]`,
    // `r30 = (u16)[this+0x14]`; `r6` keeps `0x803D0000` (the `lis` of the
    // trace-level address), which the variadic trace calls see.
    const R6: u32 = 0x803D_0000;
    let cb_entry = l2cap_ccb.callbacks();
    let closed_cb = Obj802137f8::at(cb_entry as usize).unk_18();
    let cfm_cb = Obj802137f8::at(cb_entry as usize).unk_8();
    let id = l2cap_ccb.local_cid() as u32;
    if read_u8(0x803D_4C40) >= 4 {
        platform::call5(0x801F_9D30, 0x80003, 0x8034_ABE4, event, R6, cb_entry);
    }
    match event.wrapping_sub(3) {
        0 => {
            l2cap_ccb.set_state(0);
            if read_u8(0x803D_4C40) >= 3 {
                platform::call5(0x801F_9D30, 0x80002, 0x8034_A990, l2cap_ccb.local_cid() as u32, R6, cb_entry);
            }
            platform::call1(0x8021_7DE4, this as u32);
            platform::call2(closed_cb as usize, id, 0);
        }
        8 => {
            let record = arg as usize;
            l2cap_ccb.set_unk_16(Obj802137f8Record::at(record).unk_e());
            l2cap_ccb.set_state(5);
            platform::call3(0x801F_A320, this as u32 + 0x18, 3, 30);
            if read_u8(0x803D_4C40) >= 3 {
                platform::call5(0x801F_9D30, 0x80002, 0x8034_AC0C, l2cap_ccb.local_cid() as u32, R6, cb_entry);
            }
            let cb = l2cap_ccb.callbacks() as usize;
            platform::call3(Obj802137f8::at(cb).unk_8() as usize, l2cap_ccb.local_cid() as u32, 0, cb as u32);
        }
        9 => {
            platform::call3(0x801F_A320, this as u32 + 0x18, 3, 120);
            let cb = l2cap_ccb.callbacks() as usize;
            if Obj802137f8::at(cb).unk_c() == 0 {
                return;
            }
            if read_u8(0x803D_4C40) >= 3 {
                // `r5` still holds the `120` passed to `0x801FA320`.
                platform::call5(0x801F_9D10, 0x80002, 0x8034_AC44, 120, R6, cb_entry);
            }
            let cb = l2cap_ccb.callbacks() as usize;
            platform::call2(Obj802137f8::at(cb).unk_c() as usize, 0, cb as u32);
        }
        10 => {
            let record = arg as usize;
            if read_u8(0x803D_4C40) >= 3 {
                platform::call5(
                    0x801F_9D50,
                    0x80002,
                    0x8034_AC68,
                    l2cap_ccb.local_cid() as u32,
                    Obj802137f8Record::at(record).unk_a() as u32,
                    cb_entry,
                );
            }
            platform::call1(0x8021_7DE4, this as u32);
            platform::call2(cfm_cb as usize, id, Obj802137f8Record::at(record).unk_a() as u32);
        }
        27 => {
            if read_u8(0x803D_4C40) >= 3 {
                platform::call5(0x801F_9D30, 0x80002, 0x8034_ACA8, l2cap_ccb.local_cid() as u32, R6, cb_entry);
            }
            platform::call1(0x8021_7DE4, this as u32);
            platform::call2(cfm_cb as usize, id, 0xEEEE);
        }
        23 => {
            platform::call1(0x8021_7DE4, this as u32);
        }
        16 | 26 => {
            platform::call1(0x801F_7240, arg);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x80213A3C - L2CAP W4_L2CA_CON_RSP event step
// ---------------------------------------------------------------------------

/// Dispatches one `W4_L2CA_CON_RSP` L2CAP event.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80213A3C`.
/// - Address: `0x80213A3C`, extent `468` bytes, ending at the `bclr 20,0` at
///   `0x80213C10`.
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`. Its own dispatch table is `0x8034AD74`
///   (28 words, indexes `event-3`).
/// - Observed: logs `"L2CAP - st: W4_L2CA_CON_RSP evt: %d"` at level 4;
///   event 3 logs `Disconnect_Ind_Cb` and tail-calls `[+0x30]+0x18`;
///   event 21 checks `arg` and `arg+0x0A` and either calls
///   `0x80216E58(this,0x0A,0x0C)` and `0x801FA320(this+24,3,120)` or
///   `0x80216E58(this,0,0)`, stores state 5 and calls
///   `0x801FA320(this+24,3,30)`; event 22 calls `0x80216E58(this,0x0A,0x0C)`
///   and `0x80217DE4`; event 26 calls `0x80217794`, stores state 7 and calls
///   `0x801FA320`; event 30 calls `0x80216E58(this,2,0)`, logs and tail-calls
///   `[+0x30]+0x18`; events 19/29 call `0x801F7240(arg)`.
///
/// # Arguments
/// * `this` - L2CAP control block; `+0x14` CID, `+0x30` callbacks.
/// * `event` - event code; table index `event - 3`.
/// * `arg` - connect response record (`+0x0A`/`+0x0C` halfwords).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// A non-null `arg` must point at the record the original reads.
///
/// # Confidence
/// medium - instructions and table entries are literal; identifiers are read
/// from the L2CAP strings.
pub unsafe fn dispatch_ccb_event_80213a3c(this: usize, event: u32, arg: u32) {
    let l2cap_ccb = L2capCcb::at(this);
    if read_u8(0x803D_4C40) >= 4 {
        platform::call3(0x801F_9D30, 0x80003, 0x8034_AD50, event);
    }
    let id = l2cap_ccb.local_cid() as u32;
    match event.wrapping_sub(3) {
        0 => {
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(0x801F_9D30, 0x80002, 0x8034_A990, id);
            }
            platform::call1(0x8021_7DE4, this as u32);
            let cb = l2cap_ccb.callbacks() as usize;
            platform::call2(Obj80213a3c::at(cb).unk_18() as usize, id, 0);
        }
        18 => {
            let record = arg as usize;
            if record != 0 && Obj80213a3cRecord::at(record).unk_a() != 0 {
                platform::call3(
                    0x8021_6E58,
                    this as u32,
                    Obj80213a3cRecord::at(record).unk_a() as u32,
                    Obj80213a3cRecord::at(record).unk_c() as u32,
                );
                platform::call3(0x801F_A320, this as u32 + 0x18, 3, 120);
            } else {
                platform::call3(0x8021_6E58, this as u32, 0, 0);
                l2cap_ccb.set_state(5);
                platform::call3(0x801F_A320, this as u32 + 0x18, 3, 30);
            }
        }
        19 => {
            let record = arg as usize;
            platform::call3(
                0x8021_6E58,
                this as u32,
                Obj80213a3cRecord::at(record).unk_a() as u32,
                Obj80213a3cRecord::at(record).unk_c() as u32,
            );
            platform::call1(0x8021_7DE4, this as u32);
        }
        23 => {
            platform::call1(0x8021_7794, this as u32);
            l2cap_ccb.set_state(7);
            platform::call3(0x801F_A320, this as u32 + 0x18, 3, 30);
        }
        27 => {
            platform::call3(0x8021_6E58, this as u32, 2, 0);
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(0x801F_9D30, 0x80002, 0x8034_A990, id);
            }
            platform::call1(0x8021_7DE4, this as u32);
            let cb = l2cap_ccb.callbacks() as usize;
            platform::call2(Obj80213a3c::at(cb).unk_18() as usize, id, 0);
        }
        16 | 26 => {
            platform::call1(0x801F_7240, arg);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x80213C14 - L2CAP CONFIG event step
// ---------------------------------------------------------------------------

/// Dispatches one `CONFIG` L2CAP event.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80213C14`.
/// - Address: `0x80213C14`, extent `964` bytes, ending at the `bclr 20,0` at
///   `0x80213FD8`.
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`. Its own dispatch table is `0x8034AF08`
///   (28 words, indexes `event-3`).
/// - Observed: logs `"L2CAP - st: CONFIG evt: %d"` at level 4;
///   event 3 logs the disconnect indication and tail-calls `[+0x30]+0x18`;
///   event 14 calls `0x802180F8(this,arg)`, keeps the result's low byte and
///   either calls `0x802172E8` (zero) or `[+0x30]+0x10` (non-zero); event 15
///   calls `0x80218240`, ORs bit 1 into `this+0x34`, and when bit 0 was
///   already set stores state 6, calls `0x801FA390` and `0x80214578`, then
///   tail-calls `[+0x30]+0x14`; event 16 calls `0x801FA390` and
///   `[+0x30]+0x14`; event 17 stores state 8 and calls `[+0x30]+0x18(id,1)`;
///   event 19 calls `[+0x30]+0x24`; events 23/25 call `0x80218280` or
///   `0x80216FF0` and `0x801FA320`; event 24 calls `0x80218390`, ORs bit 0,
///   and when bit 1 was set stores state 6 and calls `0x801FA390`/
///   `0x80214578`, then `0x802172E8`; event 26 calls `0x80217794`, stores
///   state 7 and calls `0x801FA320`; event 29 checks `+0x34 & 2` and calls
///   `0x801F7670(this+0x70,arg)` or `0x801F7240(arg)`; event 30 calls
///   `0x80217794`, logs and tail-calls `[+0x30]+0x18`.
///
/// # Arguments
/// * `this` - L2CAP control block; `+0x14` CID, `+0x34` flags,
///   `+0x30` callbacks.
/// * `event` - event code; table index `event - 3`.
/// * `arg` - command payload forwarded to the callbacks.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this+0x30` must hold live callbacks; `this+0x70` must be the buffer used
/// by event 29.
///
/// # Confidence
/// medium - every arm was decoded from the listing and the jump table read
/// from the image; identifier strings fix the subsystem and state name.
pub unsafe fn dispatch_ccb_event_80213c14(this: usize, event: u32, arg: u32) {
    let l2cap_ccb = L2capCcb::at(this);
    if read_u8(0x803D_4C40) >= 4 {
        platform::call3(0x801F_9D30, 0x80003, 0x8034_ADE4, event);
    }
    let id = l2cap_ccb.local_cid() as u32;
    match event.wrapping_sub(3) {
        0 => {
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(0x801F_9D30, 0x80002, 0x8034_A990, id);
            }
            platform::call1(0x8021_7DE4, this as u32);
            let cb = l2cap_ccb.callbacks() as usize;
            platform::call2(Obj80213c14::at(cb).unk_18() as usize, id, 0);
        }
        11 => {
            let flag = platform::call2(0x8021_80F8, this as u32, arg) & 0xFF;
            if flag == 0 {
                platform::call2(0x8021_72E8, this as u32, arg);
            } else {
                if read_u8(0x803D_4C40) >= 3 {
                    platform::call3(0x801F_9D30, 0x80002, 0x8034_AE00, id);
                }
                let cb = l2cap_ccb.callbacks() as usize;
                platform::call3(Obj80213c14::at(cb).unk_10() as usize, id, arg, cb as u32);
            }
        }
        12 => {
            platform::call2(0x8021_8240, this as u32, arg);
            let flags = l2cap_ccb.unk_34() | 0x02;
            l2cap_ccb.set_unk_34(flags);
            if flags & 0x01 != 0 {
                l2cap_ccb.set_state(6);
                platform::call1(0x801F_A390, this as u32 + 0x18);
                platform::call2(0x8021_4578, this as u32, 0);
            }
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(0x801F_9D30, 0x80002, 0x8034_AE30, id);
            }
            let cb = l2cap_ccb.callbacks() as usize;
            platform::call3(Obj80213c14::at(cb).unk_14() as usize, id, arg, cb as u32);
        }
        13 => {
            platform::call1(0x801F_A390, this as u32 + 0x18);
            if read_u8(0x803D_4C40) >= 3 {
                platform::call4(
                    0x801F_9D50,
                    0x80002,
                    0x8034_AE60,
                    id,
                    read_u16(arg as usize) as u32,
                );
            }
            let cb = l2cap_ccb.callbacks() as usize;
            platform::call3(Obj80213c14::at(cb).unk_14() as usize, id, arg, cb as u32);
        }
        14 => {
            platform::call3(0x801F_A320, this as u32 + 0x18, 3, 30);
            l2cap_ccb.set_state(8);
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(0x801F_9D30, 0x80002, 0x8034_AE9C, id);
            }
            let cb = l2cap_ccb.callbacks() as usize;
            platform::call3(Obj80213c14::at(cb).unk_18() as usize, id, 1, cb as u32);
        }
        16 => {
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(0x801F_9D30, 0x80002, 0x8034_AEDC, id);
            }
            let cb = l2cap_ccb.callbacks() as usize;
            platform::call3(Obj80213c14::at(cb).unk_24() as usize, id, arg, cb as u32);
        }
        20 => {
            platform::call2(0x8021_8280, this as u32, arg);
            platform::call2(0x8021_6FF0, this as u32, arg);
            platform::call3(0x801F_A320, this as u32 + 0x18, 3, 30);
        }
        21 => {
            platform::call2(0x8021_8390, this as u32, arg);
            let flags = l2cap_ccb.unk_34() | 0x01;
            l2cap_ccb.set_unk_34(flags);
            if flags & 0x02 != 0 {
                l2cap_ccb.set_state(6);
                platform::call1(0x801F_A390, this as u32 + 0x18);
                platform::call2(0x8021_4578, this as u32, 0);
            }
            platform::call2(0x8021_72E8, this as u32, arg);
        }
        22 => {
            platform::call2(0x8021_72E8, this as u32, arg);
            platform::call3(0x801F_A320, this as u32 + 0x18, 3, 30);
        }
        23 => {
            platform::call1(0x8021_7794, this as u32);
            l2cap_ccb.set_state(7);
            platform::call3(0x801F_A320, this as u32 + 0x18, 3, 30);
        }
        26 => {
            if l2cap_ccb.unk_34() & 0x02 != 0 {
                platform::call2(0x801F_7670, this as u32 + 0x70, arg);
            } else {
                platform::call1(0x801F_7240, arg);
            }
        }
        27 => {
            platform::call1(0x8021_7794, this as u32);
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(0x801F_9D30, 0x80002, 0x8034_A990, id);
            }
            platform::call1(0x8021_7DE4, this as u32);
            let cb = l2cap_ccb.callbacks() as usize;
            platform::call2(Obj80213c14::at(cb).unk_18() as usize, id, 0);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x80213FDC - L2CAP OPEN event step (second control block)
// ---------------------------------------------------------------------------

/// Dispatches one `OPEN` event and can restore a saved state.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80213FDC`.
/// - Address: `0x80213FDC`, extent `600` bytes, ending at the `bclr 20,0` at
///   `0x80214234`.
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`. Its own dispatch table is `0x8034AF94`
///   (27 words, indexes `event-3`).
/// - Observed: logs `"L2CAP - st: OPEN evt: %d"` at level 4;
///   event 3 tail-calls `[+0x30]+0x18`; event 6 calls `[+0x30]+0x20` only
///   when that word is non-zero, with `[this+0x10]+42`; event 14 saves
///   `+0x04`/`+0x34`, stores state 5 and clears `+0x34`, calls
///   `0x801FA320`, then either tail-calls `[+0x30]+0x10` or restores both
///   fields, calls `0x801FA390` and `0x802172E8`; event 17 stores state 8 and
///   calls `[+0x30]+0x18(id,1)`; event 19 calls `[+0x30]+0x24`; event 23
///   calls `0x80218280`, `0x80216FF0`, stores state 5, clears `+0x34` and
///   calls `0x801FA320`; event 26 calls `0x80217794`, stores state 7 and
///   calls `0x801FA320`; event 29 stores the CID into `arg+0` and calls
///   `0x80214578`.
///
/// # Arguments
/// * `this` - L2CAP control block; `+0x14` CID, `+0x30` callbacks.
/// * `event` - event code; table index `event - 3`.
/// * `arg` - event payload or the word written by event 29.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this+0x30` must hold live callbacks and event 29's `arg` must be
/// writable.
///
/// # Confidence
/// medium - all arms and the saved/restored fields are literal; the state
/// name comes from the format string.
pub unsafe fn dispatch_ccb_event_80213fdc(this: usize, event: u32, arg: u32) {
    let l2cap_ccb = L2capCcb::at(this);
    if read_u8(0x803D_4C40) >= 4 {
        platform::call3(0x801F_9D30, 0x80003, 0x8034_AF78, event);
    }
    let id = l2cap_ccb.local_cid() as u32;
    match event.wrapping_sub(3) {
        0 => {
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(0x801F_9D30, 0x80002, 0x8034_A990, id);
            }
            platform::call1(0x8021_7DE4, this as u32);
            let cb = l2cap_ccb.callbacks() as usize;
            let cb_view = Obj80213fdc::at(cb);
            platform::call2(cb_view.unk_18() as usize, id, 0);
        }
        3 => {
            let ctx = l2cap_ccb.callbacks() as usize;
            let target = Obj80213fdcCtx::at(ctx).unk_20() as usize;
            if target != 0 {
                platform::call1(target, l2cap_ccb.unk_10().wrapping_add(42));
            }
        }
        11 => {
            let saved_state = l2cap_ccb.state();
            let saved_flags = l2cap_ccb.unk_34();
            l2cap_ccb.set_state(5);
            l2cap_ccb.set_unk_34(0);
            platform::call3(0x801F_A320, this as u32 + 0x18, 3, 30);
            let flag = platform::call2(0x8021_80F8, this as u32, arg) & 0xFF;
            if flag != 0 {
                let ctx = l2cap_ccb.callbacks() as usize;
                platform::call3(Obj80213fdcCtx::at(ctx).unk_10() as usize, id, arg, ctx as u32);
            } else {
                platform::call1(0x801F_A390, this as u32 + 0x18);
                l2cap_ccb.set_state(saved_state);
                l2cap_ccb.set_unk_34(saved_flags);
                platform::call2(0x8021_72E8, this as u32, arg);
            }
        }
        14 => {
            l2cap_ccb.set_state(8);
            platform::call3(0x801F_A320, this as u32 + 0x18, 3, 30);
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(0x801F_9D30, 0x80002, 0x8034_AE9C, id);
            }
            let ctx = l2cap_ccb.callbacks() as usize;
            platform::call3(Obj80213fdcCtx::at(ctx).unk_18() as usize, id, 1, ctx as u32);
        }
        16 => {
            let ctx = l2cap_ccb.callbacks() as usize;
            platform::call3(Obj80213fdcCtx::at(ctx).unk_24() as usize, id, arg, ctx as u32);
        }
        20 => {
            platform::call2(0x8021_8280, this as u32, arg);
            platform::call2(0x8021_6FF0, this as u32, arg);
            l2cap_ccb.set_state(5);
            l2cap_ccb.set_unk_34(0);
            platform::call3(0x801F_A320, this as u32 + 0x18, 3, 30);
        }
        23 => {
            platform::call1(0x8021_7794, this as u32);
            l2cap_ccb.set_state(7);
            platform::call3(0x801F_A320, this as u32 + 0x18, 3, 30);
        }
        26 => {
            write_u16(arg as usize, id as u16);
            platform::call2(0x8021_4578, this as u32, arg);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x80214238 - L2CAP W4_L2CAP_DISC_RSP event step
// ---------------------------------------------------------------------------

/// Dispatches one `W4_L2CAP_DISC_RSP` L2CAP event.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80214238`.
/// - Address: `0x80214238`, extent `480` bytes, ending at the `bclr 20,0` at
///   `0x80214418`.
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`. Its own dispatch table is `0x8034B058`
///   (28 words, indexes `event-3`).
/// - Observed: logs `"L2CAP - st: W4_L2CA_DISC_RSP evt: %d"` at level 4;
///   event 3 tail-calls `[+0x30]+0x18`; event 17 calls `0x80217868`, then
///   `0x80217DE4`, and when `[+0x30]+0x1C` is non-zero tail-calls it; event
///   18 calls `0x80217DE4` and tail-calls `[+0x30]+0x1C`; event 30 calls
///   `0x80217DE4` and tail-calls `[+0x30]+0x1C(id,0xEEEE)`; events 19/29 call
///   `0x801F7240(arg)`.
///
/// # Arguments
/// * `this` - L2CAP control block; `+0x14` CID, `+0x30` callbacks.
/// * `event` - event code; table index `event - 3`.
/// * `arg` - payload forwarded to `0x801F7240`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this+0x30` must hold live callbacks when an arm uses them.
///
/// # Confidence
/// medium - the arms, saved callback and literal `0xEEEE` argument are
/// literal; the state name comes from the format string.
pub unsafe fn dispatch_ccb_event_80214238(this: usize, event: u32, arg: u32) {
    let l2cap_ccb = L2capCcb::at(this);
    if read_u8(0x803D_4C40) >= 4 {
        platform::call3(0x801F_9D30, 0x80003, 0x8034_B000, event);
    }
    let id = l2cap_ccb.local_cid() as u32;
    let cb = l2cap_ccb.callbacks() as usize;
    let cb_view = Obj80214238::at(cb);
    let disc_cb = cb_view.unk_1c() as usize;
    match event.wrapping_sub(3) {
        0 => {
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(0x801F_9D30, 0x80002, 0x8034_A990, id);
            }
            platform::call1(0x8021_7DE4, this as u32);
            platform::call2(cb_view.unk_18() as usize, id, 0);
        }
        15 => {
            platform::call1(0x8021_7DE4, this as u32);
            if disc_cb != 0 {
                if read_u8(0x803D_4C40) >= 3 {
                    platform::call3(0x801F_9D30, 0x80002, 0x8034_B028, id);
                }
                platform::call2(disc_cb, id, 0);
            }
        }
        14 => {
            platform::call4(
                0x8021_7868,
                l2cap_ccb.unk_10(),
                l2cap_ccb.unk_36() as u32,
                id,
                l2cap_ccb.unk_16() as u32,
            );
            platform::call1(0x8021_7DE4, this as u32);
            if disc_cb != 0 {
                if read_u8(0x803D_4C40) >= 3 {
                    platform::call3(0x801F_9D30, 0x80002, 0x8034_B028, id);
                }
                platform::call2(disc_cb, id, 0);
            }
        }
        27 => {
            platform::call1(0x8021_7DE4, this as u32);
            if disc_cb != 0 {
                if read_u8(0x803D_4C40) >= 3 {
                    platform::call3(0x801F_9D30, 0x80002, 0x8034_B028, id);
                }
                platform::call2(disc_cb, id, 0xEEEE);
            }
        }
        16 | 26 => {
            platform::call1(0x801F_7240, arg);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x8021441C - L2CAP W4_L2CA_DISC_RSP sibling step
// ---------------------------------------------------------------------------

/// Dispatches one event of the second `W4_L2CA_DISC_RSP` control block.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021441C`.
/// - Address: `0x8021441C`, extent `344` bytes, ending at the `bclr 20,0` at
///   `0x80214574`.
/// - Table: none - no data word names the address; found by
///   `work/phase15/scan-text.mjs`. Its own dispatch table is `0x8034B0F0`
///   (28 words, indexes `event-3`).
/// - Observed: logs `"L2CAP - st: W4_L2CA_DISC_RSP evt: %d"` at level 4;
///   event 3 logs `Disconnect_Ind_Cb` and tail-calls `[+0x30]+0x18`;
///   event 27 calls `0x80217868([+0x10], +0x36, CID, +0x16)` and
///   `0x80217DE4`; event 30 calls the same `0x80217868`, logs and tail-calls
///   `[+0x30]+0x18`; events 19/29 call `0x801F7240(arg)`.
///
/// # Arguments
/// * `this` - L2CAP control block; `+0x14` CID, `+0x30` callbacks.
/// * `event` - event code; table index `event - 3`.
/// * `arg` - payload forwarded to `0x801F7240`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this+0x30` must hold live callbacks when an arm uses them.
///
/// # Confidence
/// medium - instructions and table entries are literal; the sibling relation
/// to `0x80214238` and the state name come from identical prologue/strings.
pub unsafe fn dispatch_ccb_event_8021441c(this: usize, event: u32, arg: u32) {
    let l2cap_ccb = L2capCcb::at(this);
    if read_u8(0x803D_4C40) >= 4 {
        platform::call3(0x801F_9D30, 0x80003, 0x8034_B0C8, event);
    }
    let id = l2cap_ccb.local_cid() as u32;
    let cb = l2cap_ccb.callbacks() as usize;
    let cb_view = Obj8021441c::at(cb);
    match event.wrapping_sub(3) {
        0 => {
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(0x801F_9D30, 0x80002, 0x8034_A990, id);
            }
            platform::call1(0x8021_7DE4, this as u32);
            platform::call2(cb_view.unk_18() as usize, id, 0);
        }
        24 => {
            platform::call4(
                0x8021_7868,
                l2cap_ccb.unk_10(),
                l2cap_ccb.unk_36() as u32,
                id,
                l2cap_ccb.unk_16() as u32,
            );
            platform::call1(0x8021_7DE4, this as u32);
        }
        27 => {
            platform::call4(
                0x8021_7868,
                l2cap_ccb.unk_10(),
                l2cap_ccb.unk_36() as u32,
                id,
                l2cap_ccb.unk_16() as u32,
            );
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(0x801F_9D30, 0x80002, 0x8034_A990, id);
            }
            platform::call1(0x8021_7DE4, this as u32);
            platform::call2(cb_view.unk_18() as usize, id, 0);
        }
        16 | 26 => {
            platform::call1(0x801F_7240, arg);
        }
        _ => {}
    }
}

// ===========================================================================
// Phase 1.5 lane P84 - `work/phase15/v2/v14.tsv`
//
// Unreferenced `.text` starts in `0x8021A5DC..0x80236120`. Nine have a
// standard `stwu r1` prologue and are transcribed here; five lone `bclr 20,0`
// words after an unconditional tail branch are staged as four-byte empty
// leaves. The other fourteen table entries are interior labels, shared
// epilogues or alignment padding and are recorded in `work/phase15/lane-P84.md`.
// No ledger row, `generated.rs` adapter or `#[no_mangle]` is added.
// ===========================================================================

/// `r13 - 0x5CE8` - capacity of the Bluetooth text scratch buffer.
const P84_TEXT_SIZE: usize = 0x8042_9998;
/// `r13 - 0x4A30` - Bluetooth text scratch pointer, or zero.
const P84_TEXT_SCRATCH: usize = 0x8042_AC50;
/// `r13 - 0x5CE4` - capacity of the console line staging buffer.
const P84_CONSOLE_CAPACITY: usize = 0x8042_999C;
/// `r13 - 0x4A28` - console line staging pointer, or zero.
const P84_CONSOLE_STAGE: usize = 0x8042_AC58;
/// `r13 - 0x49F0` - console script heap A.
const P84_SCRIPT_HEAP_A: usize = 0x8042_AC90;
/// `r2 - 0x4C34` - four-edge seed for the console text box.
const P84_RECT_SEED: usize = 0x8042_E44C;

/// `0x802E15DC` - bounded `snprintf`.
const P84_SNPRINTF: usize = 0x802E_15DC;
/// `0x802E4390` - format into a buffer and return the write count.
const P84_FORMAT: usize = 0x802E_4390;
/// `0x8022F960` - text bounding box over the measuring pass.
const P84_RENDER_TEXT: usize = 0x8022_F960;
/// `0x8022FA70` - text appender used by the draw-side wrappers.
const P84_TEXT_APPEND: usize = 0x8022_FA70;
/// `0x802322C0` - four-edge text-box measure.
const P84_MEASURE_TEXT: usize = 0x8023_22C0;
/// `0x802323E0` - per-run text renderer.
const P84_RENDER_RUN: usize = 0x8023_23E0;
/// `0x80231CF0` - console line layout engine.
const P84_LAYOUT_LINE: usize = 0x8023_1CF0;
/// `0x8022C980` - text stream dispose (frees only for a positive count).
const P84_DISPOSE: usize = 0x8022_C980;
/// `0x801D4860` - largest free block of a heap for an alignment.
const P84_HEAP_AVAILABLE: usize = 0x801D_4860;
/// `0x801D49A0` - heap lock operation.
const P84_HEAP_SET_LOCK: usize = 0x801D_49A0;
/// `0x801D4460` - heap allocation.
const P84_HEAP_ALLOC: usize = 0x801D_4460;
/// `0x801D4710` - heap free.
const P84_HEAP_FREE: usize = 0x801D_4710;
/// `0x80236420` - queue A record sink.
const P84_QUEUE_SINK_A: usize = 0x8023_6420;

/// Writes the 0x64-byte text stream at `this` into a stack copy `copy`.
///
/// # Safety
/// `this` must be readable for `0x64` bytes and `copy` writable for `0x64`.
#[inline]
unsafe fn p84_copy_stream(this: usize, copy: usize) {
    for index in 0..0x19 {
        RecP84CopyStreamCopy::at(copy).set_unk_0_by_4(index, RecP84CopyStreamThis::at(this).unk_0_by_4(index));
    }
}

/// Formats one variadic line into the per-cluster scratch buffer and returns
/// the clamped length together with the buffer address.
///
/// # Safety
/// `args` must be a `va_list` descriptor matching `format`; a non-null
/// scratch pointer must be at least the capacity word long.
#[inline]
unsafe fn p84_format(
    stage: usize,
    capacity: usize,
    formatter: usize,
    format: u32,
    args: u32,
) -> (usize, u32) {
    let (buffer, length, _) = p84_format_inner(false, stage, capacity, formatter, format, args);
    (buffer, length)
}

unsafe fn p84_format_inner(
    reserve_stack: bool,
    stage: usize,
    capacity: usize,
    formatter: usize,
    format: u32,
    args: u32,
) -> (usize, u32, u32) {
    let capacity_addr = capacity;
    let capacity = read_u32(capacity_addr);
    let fallback = crate::platform::GuestLocal::at_frame_unwritten(
        8u32.wrapping_sub(capacity.wrapping_add(7) & !7),
        [0u8; 0x800],
    );
    let mut buffer = read_u32(stage) as usize;
    let stack_size = if reserve_stack && buffer == 0 {
        capacity
    } else {
        0
    };
    if buffer == 0 {
        buffer = fallback.as_mut_ptr() as usize;
    }

    let written: u32 = crate::ui::lyt::text_buffer_call(
        formatter,
        [buffer as u32, capacity, format, args],
        buffer as u32,
        stack_size,
    );
    let limit = read_u32(capacity_addr).wrapping_sub(1);
    let length = if (written as i32) > limit as i32 {
        limit
    } else {
        written
    };
    (buffer, length, stack_size)
}

/// Formats one variadic line and measures its bounding box with
/// `0x8022F960`, leaving the four edges in the caller's `rect`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022E3D0`.
/// - Address: `0x8022E3D0`, extent `476` bytes, ending at the `bclr 20,0` at
///   `0x8022E5AC`; the next body starts at `0x8022E5B0`.
/// - Table: none - no data word names the address (unreferenced `.text` start).
/// - Observed: `stwu r1,-0x120`; saves r3..r10 and f1..f8 into the va_list
///   save area at `r31+0x08`, builds the descriptor at `r31+0x68`
///   (`0x300, r31+0x128, r31+0x08`); formats with
///   `0x802E15DC(buffer, capacity, r5, &descriptor)` where the buffer is
///   `r13-0x4A30` or a frame carve of `r13-0x5CE8`; clamps the count to
///   `capacity-1`; copies the 25 words (0x64 bytes) at `*r3` to `r31+0x74`;
///   `0x8022F960(copy, r4, buffer, length)`; disposes the copy with count 0.
///
/// # Arguments
/// * `this` - 0x64-byte text stream whose snapshot is measured (r3).
/// * `rect` - four writable floats receiving the text box (r4).
/// * `format` - format string (r5).
/// * `args` - va_list descriptor; Rust cannot forward C varargs, so the
///   address of an equivalent descriptor is taken (r6).
///
/// # Returns
/// Nothing; the box is written to `rect`.
///
/// # Safety
/// `rect` must be writable for 16 bytes and `this` a live text stream.
///
/// # Confidence
/// medium - the formatter, comparison, 25-word copy, measure call and dispose
/// are literal; the scratch fallback size is a fixed stand-in for the runtime
/// capacity word.
pub unsafe fn measure_formatted_text_rect_8022e3d0(this: usize, rect: u32, format: u32, args: u32) {
    // The hook supplies the first variadic GPR. Leave the remaining save slots untouched.
    let regs = crate::platform::GuestLocal::at_frame(8, [this as u32, rect, format, args]);
    let saved = regs.as_ptr() as u32;
    let list = crate::platform::GuestLocal::at_frame(
        0x68,
        [0x0300_0000, saved.wrapping_add(0x120), saved],
    );
    let copy = crate::platform::GuestLocal::at_frame_unwritten(0x74, [0u32; 0x19]);
    let base = copy.as_mut_ptr() as usize;
    let (buffer, length, stack_size) = p84_format_inner(
        true,
        P84_TEXT_SCRATCH,
        P84_TEXT_SIZE,
        P84_SNPRINTF,
        format,
        list.as_ptr() as u32,
    );
    p84_copy_stream(this, base);
    crate::ui::lyt::text_buffer_call::<()>(
        P84_RENDER_TEXT,
        [base as u32, rect, buffer as u32, length],
        buffer as u32,
        stack_size,
    );
    platform::call2(P84_DISPOSE, base as u32, 0);
}

/// Formats one variadic line, appends it through `0x8022FA70`, and returns the
/// advanced width while publishing the two cursor words back into the stream.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022ED10`.
/// - Address: `0x8022ED10`, extent `436` bytes, ending at the `bclr 20,0` at
///   `0x8022EEC4`; the next body starts at `0x8022EED0`.
/// - Table: none - no data word names the address (unreferenced `.text` start).
/// - Observed: `mr r7,r4`/`mr r6,r5` keep the format and explicit va_list;
///   formats with `0x802E15DC` into `r13-0x4A30` or the frame carve; copies
///   the 0x64-byte stream; `0x8022FA70(copy, buffer, length, 0)`; `lfs` of
///   `copy+0x34`/`copy+0x38` stored to `this+0x2C`/`this+0x30`; disposes and
///   returns the appender's `f1`.
///
/// # Arguments
/// * `this` - 0x64-byte text stream (r3).
/// * `format` - format string (r4).
/// * `args` - explicit va_list descriptor (r5).
///
/// # Returns
/// The width reported by `0x8022FA70` in `f1`.
///
/// # Safety
/// `args` must match `format`; `this` must be writable at `+0x2C..+0x34`.
///
/// # Confidence
/// medium - the format, copy, appender, two copies back and return are literal.
pub unsafe fn append_formatted_text_8022ed10(this: usize, format: u32, args: u32) -> f32 {
    let obj8022ed10 = Obj8022ed10::at(this);
    let (buffer, length, stack_size) = p84_format_inner(
        true,
        P84_TEXT_SCRATCH,
        P84_TEXT_SIZE,
        P84_SNPRINTF,
        format,
        args,
    );
    let mut copy = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 0x19]);
    let base = copy.as_mut_ptr() as usize;
    let base_view = Obj8022ed10Base::at(base);
    p84_copy_stream(this, base);
    let width = crate::ui::lyt::text_buffer_call(
        P84_TEXT_APPEND,
        [base as u32, buffer as u32, length, 0],
        buffer as u32,
        stack_size,
    );
    obj8022ed10.set_unk_2c(base_view.unk_2c());
    obj8022ed10.set_unk_30(base_view.unk_30());
    platform::call2(P84_DISPOSE, base as u32, 0);
    width
}

/// Formats one variadic line and measures it with the console four-edge box,
/// returning `x1 - x0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80230950`.
/// - Address: `0x80230950`, extent `512` bytes, ending at the `bclr 20,0` at
///   `0x80230B50`; three zero words and the next body at `0x80230B60`.
/// - Table: none - no data word names the address (unreferenced `.text` start).
/// - Observed: builds the va_list descriptor at `r31+0x68`; formats with
///   `0x802E4390`; copies 0x64 bytes to `r31+0x88`; seeds the four floats at
///   `r31+0x78` from `r2-0x4C34`; `0x802322C0(copy, rect, buffer, length)`;
///   disposes; returns `rect[2] - rect[0]` (`0x80` minus `0x78`).
///
/// # Arguments
/// * `this` - 0x64-byte text stream (r3).
/// * `format` - format string (r4).
/// * `args` - va_list descriptor (r5).
///
/// # Returns
/// The measured text width in `f1`.
///
/// # Safety
/// `args` must match `format`; `this` must be a live stream.
///
/// # Confidence
/// medium - the descriptor type word, format/measure calls, seed, clamp and
/// subtraction are literal.
pub unsafe fn measure_formatted_text_80230950(this: usize, format: u32, args: u32) -> f32 {
    // The hook supplies the first variadic GPR. Leave the remaining save slots untouched.
    let regs = crate::platform::GuestLocal::at_frame(8, [this as u32, format, args]);
    let saved = regs.as_ptr() as u32;
    let list = crate::platform::GuestLocal::at_frame(
        0x68,
        [0x0200_0000, saved.wrapping_add(0x140), saved],
    );
    let copy = crate::platform::GuestLocal::at_frame_unwritten(0x88, [0u32; 0x19]);
    let base = copy.as_mut_ptr() as usize;
    let seed = platform::read_f32(P84_RECT_SEED);
    let rect = crate::platform::GuestLocal::at_frame(0x78, [seed; 4]);
    let edges = rect.as_mut_ptr() as usize;
    let (buffer, length, stack_size) = p84_format_inner(
        true,
        P84_CONSOLE_STAGE,
        P84_CONSOLE_CAPACITY,
        P84_FORMAT,
        format,
        list.as_ptr() as u32,
    );
    p84_copy_stream(this, base);
    crate::ui::lyt::text_buffer_call::<()>(
        P84_MEASURE_TEXT,
        [base as u32, edges as u32, buffer as u32, length],
        buffer as u32,
        stack_size,
    );
    platform::call2(P84_DISPOSE, base as u32, 0);
    rect[2] - rect[0]
}

/// Twin of [`measure_formatted_text_80230950`] with the same format/measure pair; returns the text
/// width from its own four-edge box.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80230B60`.
/// - Address: `0x80230B60`, extent `512` bytes, ending at the `bclr 20,0` at
///   `0x80230D60`; the next body starts at `0x80230D70`.
/// - Table: none - no data word names the address (unreferenced `.text` start).
/// - Observed: identical shape to `0x80230950` - va_list descriptor at
///   `r31+0x68`, `0x802E4390` format, 0x64-byte copy at `r31+0x88`, the four
///   edges seeded at `r31+0x78`, `0x802322C0(copy, rect, buffer, length)`,
///   dispose, and `f1 = [0x84] - [0x7C]`.
///
/// # Arguments
/// * `this` - 0x64-byte text stream (r3).
/// * `format` - format string (r4).
/// * `args` - va_list descriptor (r5).
///
/// # Returns
/// The measured text width in `f1`.
///
/// # Safety
/// As [`measure_formatted_text_80230950`].
///
/// # Confidence
/// medium - every call, the copy range and the subtraction are literal; the
/// two functions differ only in their prologue/epilogue save area.
pub unsafe fn measure_formatted_text_80230b60(this: usize, format: u32, args: u32) -> f32 {
    // The hook supplies the first variadic GPR. Leave the remaining save slots untouched.
    let regs = crate::platform::GuestLocal::at_frame(8, [this as u32, format, args]);
    let saved = regs.as_ptr() as u32;
    let list = crate::platform::GuestLocal::at_frame(
        0x68,
        [0x0200_0000, saved.wrapping_add(0x140), saved],
    );
    let copy = crate::platform::GuestLocal::at_frame_unwritten(0x88, [0u32; 0x19]);
    let base = copy.as_mut_ptr() as usize;
    let seed = platform::read_f32(P84_RECT_SEED);
    let rect = crate::platform::GuestLocal::at_frame(0x78, [seed; 4]);
    let edges = rect.as_mut_ptr() as usize;
    let (buffer, length, stack_size) = p84_format_inner(
        true,
        P84_CONSOLE_STAGE,
        P84_CONSOLE_CAPACITY,
        P84_FORMAT,
        format,
        list.as_ptr() as u32,
    );
    p84_copy_stream(this, base);
    crate::ui::lyt::text_buffer_call::<()>(
        P84_MEASURE_TEXT,
        [base as u32, edges as u32, buffer as u32, length],
        buffer as u32,
        stack_size,
    );
    platform::call2(P84_DISPOSE, base as u32, 0);
    rect[3] - rect[1]
}

/// Formats one variadic line and measures it into the caller's rectangle
/// through `0x802322C0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80230D70`.
/// - Address: `0x80230D70`, extent `476` bytes, ending at the `bclr 20,0` at
///   `0x80230F4C`; the next body starts at `0x80230F50`.
/// - Table: none - no data word names the address (unreferenced `.text` start).
/// - Observed: va_list descriptor at `r31+0x68`; `0x802E4390` format; copies
///   the stream to `r31+0x74`; `0x802322C0(copy, r4, buffer, length)`;
///   disposes the copy. No value is returned.
///
/// # Arguments
/// * `this` - 0x64-byte text stream (r3).
/// * `rect` - four writable floats receiving the box (r4).
/// * `format` - format string (r5).
/// * `args` - va_list descriptor (r6).
///
/// # Returns
/// Nothing; the box is written to `rect`.
///
/// # Safety
/// `rect` must be writable for 16 bytes.
///
/// # Confidence
/// medium - the copy, measure call and dispose are literal.
pub unsafe fn measure_formatted_text_rect_80230d70(this: usize, rect: u32, format: u32, args: u32) {
    // The hook supplies the first variadic GPR. Leave the remaining save slots untouched.
    let regs = crate::platform::GuestLocal::at_frame(8, [this as u32, rect, format, args]);
    let saved = regs.as_ptr() as u32;
    let list = crate::platform::GuestLocal::at_frame(
        0x68,
        [0x0300_0000, saved.wrapping_add(0x120), saved],
    );
    let copy = crate::platform::GuestLocal::at_frame_unwritten(0x74, [0u32; 0x19]);
    let base = copy.as_mut_ptr() as usize;
    let (buffer, length, stack_size) = p84_format_inner(
        true,
        P84_CONSOLE_STAGE,
        P84_CONSOLE_CAPACITY,
        P84_FORMAT,
        format,
        list.as_ptr() as u32,
    );
    p84_copy_stream(this, base);
    crate::ui::lyt::text_buffer_call::<()>(
        P84_MEASURE_TEXT,
        [base as u32, rect, buffer as u32, length],
        buffer as u32,
        stack_size,
    );
    platform::call2(P84_DISPOSE, base as u32, 0);
}

/// Formats one explicit-va_list line, renders it through `0x802323E0`, copies
/// the two cursor words back and returns the run width.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80231490`.
/// - Address: `0x80231490`, extent `540` bytes, ending at the `bclr 20,0` at
///   `0x802316A8`; the next body starts at `0x802316B0`.
/// - Table: none - no data word names the address (unreferenced `.text` start).
/// - Observed: `mr r28,r4` keeps the format and `mr r5,r28` passes it to
///   `0x802E4390(buffer, capacity, format, &descriptor)`; copies 0x64 bytes to
///   `r31+0x74`; `0x802323E0(copy, buffer, length, 0)`; stores `copy+0x2C`
///   and `copy+0x30` to `this+0x2C`/`this+0x30`; disposes; returns `f1`.
///
/// # Arguments
/// * `this` - 0x64-byte text stream (r3).
/// * `format` - format string (r4).
/// * `args` - explicit va_list descriptor (r5).
///
/// # Returns
/// The rendered width in `f1`.
///
/// # Safety
/// `args` must match `format`; `this` writable at `+0x2C..+0x34`.
///
/// # Confidence
/// medium - the format, copy, render, two copies back and dispose are literal.
pub unsafe fn render_formatted_text_80231490(this: usize, format: u32, args: u32) -> f32 {
    let obj80231490 = Obj80231490::at(this);
    let (buffer, length) = p84_format(
        P84_CONSOLE_STAGE,
        P84_CONSOLE_CAPACITY,
        P84_FORMAT,
        format,
        args,
    );
    let mut copy = crate::platform::GuestLocal::new([0u32; 0x19]);
    let base = copy.as_mut_ptr() as usize;
    let base_view = Obj80231490Base::at(base);
    p84_copy_stream(this, base);
    let render = crate::platform::guest_fn!(P84_RENDER_RUN, fn(u32, u32, u32, u32) -> f32);
    let width = render(base as u32, buffer as u32, length, 0);
    obj80231490.set_unk_2c(base_view.unk_2c());
    obj80231490.set_unk_30(base_view.unk_30());
    platform::call2(P84_DISPOSE, base as u32, 0);
    width
}

/// Twin of [`render_formatted_text_80231490`]: formats with `0x802E4390`, renders the snapshot
/// with `0x802323E0`, copies the cursor words back and returns the width.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802316B0`.
/// - Address: `0x802316B0`, extent `436` bytes, ending at the `bclr 20,0` at
///   `0x80231864`; the next body is `nw4r_ut_text_writer_base_print`.
/// - Table: none - no data word names the address (unreferenced `.text` start).
/// - Observed: `mr r7,r4`/`mr r6,r5`; `0x802E4390` format into the stage or
///   frame carve; 0x64-byte copy at `r31+0x08`; `0x802323E0(copy, buffer,
///   length, 0)`; `copy+0x34`/`copy+0x38` written to `this+0x2C`/`this+0x30`
///   (the copy starts at `r31+0x08`, so `+0x2C/+0x30` are the same fields);
///   dispose; return `f1`.
///
/// # Arguments
/// * `this` - 0x64-byte text stream (r3).
/// * `format` - format string (r4).
/// * `args` - explicit va_list descriptor (r5).
///
/// # Returns
/// The rendered width in `f1`.
///
/// # Safety
/// As [`render_formatted_text_80231490`].
///
/// # Confidence
/// medium - the calls, the copy and the two stores are literal.
pub unsafe fn render_formatted_text_802316b0(this: usize, format: u32, args: u32) -> f32 {
    let obj802316b0 = Obj802316b0::at(this);
    let (buffer, length) = p84_format(
        P84_CONSOLE_STAGE,
        P84_CONSOLE_CAPACITY,
        P84_FORMAT,
        format,
        args,
    );
    let mut copy = crate::platform::GuestLocal::new([0u32; 0x19]);
    let base = copy.as_mut_ptr() as usize;
    let base_view = Obj802316b0Base::at(base);
    p84_copy_stream(this, base);
    let render = crate::platform::guest_fn!(P84_RENDER_RUN, fn(u32, u32, u32, u32) -> f32);
    let width = render(base as u32, buffer as u32, length, 0);
    obj802316b0.set_unk_2c(base_view.unk_2c());
    obj802316b0.set_unk_30(base_view.unk_30());
    platform::call2(P84_DISPOSE, base as u32, 0);
    width
}

/// Measures one text run on a stream snapshot through `0x80231CF0` and
/// returns `x1 - x0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80231B90`.
/// - Address: `0x80231B90`, extent `336` bytes, ending at the `bclr 20,0` at
///   `0x80231CE0`; three zero words and the next body at `0x80231CF0`.
/// - Table: none - no data word names the address (unreferenced `.text` start).
/// - Observed: seeds four floats at `r1+0x10` from `r2-0x4C34`; stores `r4`
///   at `r1+0x08` and keeps `r6 = r5`; copies 0x64 bytes at `*r3` to
///   `r1+0x20`; writes the seed to `copy+0x2C`/`copy+0x30`;
///   `0x80231CF0(copy, rect, &start, count)`; disposes; returns
///   `rect[2] - rect[0]`.
///
/// # Arguments
/// * `this` - 0x64-byte text stream (r3).
/// * `start` - text pointer stored in a one-word local (r4).
/// * `count` - character count (r5).
///
/// # Returns
/// The measured width in `f1`.
///
/// # Safety
/// `start` must point at a readable character run of at least `count` cells.
///
/// # Confidence
/// medium - the copy, seed, layout call and subtraction are literal; the
/// `start`/`count` roles follow `0x80231CF0`'s own reads.
pub unsafe fn measure_text_run_80231b90(this: usize, start: u32, count: u32) -> f32 {
    let seed = platform::read_f32(P84_RECT_SEED);
    let mut rect = crate::platform::GuestLocal::new([seed; 4]);
    let edges = rect.as_mut_ptr() as usize;
    let edges_view = Obj80231b90Edges::at(edges);
    let mut cursor = crate::platform::GuestLocal::new([start]);
    let mut copy = crate::platform::GuestLocal::new([0u32; 0x19]);
    let base = copy.as_mut_ptr() as usize;
    let base_view = Obj80231b90::at(base);
    p84_copy_stream(this, base);
    base_view.set_unk_2c(seed);
    base_view.set_unk_30(seed);
    platform::call4(
        P84_LAYOUT_LINE,
        base as u32,
        edges as u32,
        cursor.as_mut_ptr() as u32,
        count,
    );
    let width = edges_view.unk_8() - edges_view.unk_0();
    platform::call2(P84_DISPOSE, base as u32, 0);
    width
}

/// Formats one variadic line on heap A and queues the record through
/// `0x80236420` with direction `-4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80236120`.
/// - Address: `0x80236120`, extent `268` bytes, ending at the `bclr 20,0` at
///   `0x8023622C`; the next body is `nw4r_db_dbg_print_base_registerf`.
/// - Table: none - no data word names the address (unreferenced `.text` start).
/// - Observed: saves r3..r10 and f1..f8, builds the va_list descriptor at
///   `r1+0x68`; `heap = r13-0x49F0`; `0x801D4860(heap,4)` then
///   `capacity = (available - 0x1C) >> 1`; `0x801D49A0(heap,0)`;
///   `0x801D4460(heap, capacity, -4)`; on success
///   `0x802E15DC(buffer, capacity, r6, &descriptor)` and
///   `0x80236420(r3, r4, r5, 1, buffer, written)`; `0x801D4710(heap, buffer)`.
///
/// # Arguments
/// * `owner` - queue owner word (r3).
/// * `tag` - caller tag (r4).
/// * `flag` - record flag (r5).
/// * `format` - format string (r6).
/// * `args` - va_list descriptor (r7 save-area pointer is rebuilt by the
///   original; Rust takes an equivalent descriptor).
///
/// # Returns
/// Nothing; the record is appended when the allocation succeeds.
///
/// # Safety
/// The heap slot must hold a live heap and `args` must match `format`.
///
/// # Confidence
/// medium - the heap calls, size arithmetic, formatter and sink arguments are
/// literal; the owner/tag/flag roles are inferred from the sink.
pub unsafe fn queue_formatted_message_80236120(owner: u32, tag: u32, flag: u32, format: u32, args: u32) {
    let heap = read_u32(P84_SCRIPT_HEAP_A);
    let available = platform::call2(P84_HEAP_AVAILABLE, heap, 4);
    let capacity = available.wrapping_sub(0x1C) >> 1;
    platform::call2(P84_HEAP_SET_LOCK, heap, 0);
    let buffer = platform::call3(P84_HEAP_ALLOC, heap, capacity, 0xFFFF_FFFC);
    if buffer != 0 {
        let written = platform::call4(P84_SNPRINTF, buffer, capacity, format, args);
        platform::call6(P84_QUEUE_SINK_A, owner, tag, flag, 1, buffer, written);
        platform::call2(P84_HEAP_FREE, heap, buffer);
    }
}

// ---------------------------------------------------------------------------
// Four-byte `bclr 20,0` alignment stubs
//
// Each word below sits immediately after an unconditional tail branch and
// before the next prologue; no data word and no `bl` names it. They are
// transcribed as empty leaves, not called from anywhere in this crate.
// ---------------------------------------------------------------------------

/// Empty alignment stub; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021E950`.
/// - Address: `0x8021E950`, extent `4` bytes, the single `bclr 20,0`; the
///   preceding word is `b 0x8021B738` at `0x8021E94C` and the next word is the
///   `stwu r1,-0x10` prologue at `0x8021E954`.
/// - Table: none - no data word names the address (unreferenced `.text` start).
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// low - the four bytes are literally a return; the address is unreachable
/// padding after a tail branch, so it is staged only because the slice names it.
pub unsafe fn noop_8021e950() {}

/// Empty alignment stub; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021CAE0`.
/// - Address: `0x8021CAE0`, extent `4` bytes, the single `bclr 20,0`; the
///   preceding word is `b 0x8021D270` at `0x8021CADC` and the next word is the
///   `stwu r1,-0x20` prologue at `0x8021CAE4`.
/// - Table: none - no data word names the address (unreferenced `.text` start).
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// low - the four bytes are literally a return; the address is unreachable
/// padding after a tail branch, so it is staged only because the slice names it.
pub unsafe fn noop_8021cae0() {}

/// Empty alignment stub; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021CBBC`.
/// - Address: `0x8021CBBC`, extent `4` bytes, the single `bclr 20,0`; the
///   preceding word is `b 0x8021D630` at `0x8021CBB8` and the next word is the
///   `stwu r1,-0x20` prologue at `0x8021CBC0`.
/// - Table: none - no data word names the address (unreferenced `.text` start).
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// low - the four bytes are literally a return; the address is unreachable
/// padding after a tail branch, so it is staged only because the slice names it.
pub unsafe fn noop_8021cbbc() {}

/// Empty alignment stub; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802278BC`.
/// - Address: `0x802278BC`, extent `4` bytes, the single `bclr 20,0`; the
///   preceding word is `b 0x80225010` at `0x802278B8` (after the `li r3,-101;
///   bclr` early return) and the next word is the `stwu r1,-0x20` prologue at
///   `0x802278C0`.
/// - Table: none - no data word names the address (unreferenced `.text` start).
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// low - the four bytes are literally a return; the address is unreachable
/// padding after a tail branch, so it is staged only because the slice names it.
pub unsafe fn noop_802278bc() {}

/// Empty alignment stub; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022798C`.
/// - Address: `0x8022798C`, extent `4` bytes, the single `bclr 20,0`; the
///   preceding word is `b 0x80225220` at `0x80227988` (after the `li r3,-101;
///   bclr` early return) and the next word is the `stwu r1,-0x20` prologue at
///   `0x80227990`.
/// - Table: none - no data word names the address (unreferenced `.text` start).
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// low - the four bytes are literally a return; the address is unreachable
/// padding after a tail branch, so it is staged only because the slice names it.
pub unsafe fn noop_8022798c() {}

// ===========================================================================
// Lane P85 (v2/v15) - 4 unreferenced bodies in
// `0x802364D0..0x80237260`
// ===========================================================================
//
// `work/phase15/v2/v15.tsv` lists 28 prologue-shaped starts in executable
// `.text` that no data word in `main.dol` names. Only the four `stwu r1` bodies
// below are real starts. The other 24 words are `blr`: loop exits, switch
// defaults and dead padding of neighbouring functions (for example the
// `cmpli r4` dispatchers at `0x80244310`, `0x80245AF0`, `0x802470F0` and
// `0x80249360`), and no `b`/`bl`/`bc` in any executable segment targets them.
// Each body was re-read from `work/dol/main.elf`.

/// `0x801D4860` - heap bytes still available at the current block.
const P85_HEAP_AVAILABLE: usize = 0x801D_4860;
/// `0x802E15DC` - bounded narrow format (`(buffer, capacity, fmt, va_list)`).
const P85_SNPRINTF: usize = 0x802E_15DC;
/// `0x802E4390` - bounded wide format (`(buffer, capacity, fmt, va_list)`).
const P85_FORMAT_INTO_BUFFER: usize = 0x802E_4390;
/// `0x80236420` - append one prepared record to the queue-A list.
const P85_QUEUE_A_SINK: usize = 0x8023_6420;
/// `0x802371B0` - append one prepared record to the queue-B list.
const P85_QUEUE_B_SINK: usize = 0x8023_71B0;
/// `0x801C1350` - build a projection matrix from six floats.
const P85_PROJECTION: usize = 0x801C_1350;
/// `0x801C9840` - install a twelve-word channel matrix (`(source, mode)`).
const P85_INSTALL_MATRIX: usize = 0x801C_9840;
/// `0x801C04D0` - fill a 3x4 identity matrix.
const P85_IDENTITY: usize = 0x801C_04D0;
/// `0x801C9940` - write a 0x30-byte block to the XF FIFO.
const P85_XF_WRITE: usize = 0x801C_9940;
/// `0x801C9A60` - set the low six bits of the GX channel state.
const P85_SET_MODE: usize = 0x801C_9A60;
/// `0x80236880` - drain and draw the queue-A records.
const P85_DRAIN_QUEUE_A: usize = 0x8023_6880;

/// Formats one queue message into a heap temporary and publishes it.
///
/// Shared body of [`register_formatted_debug_print_802364d0`], [`register_formatted_debug_wprint_80236eb0`] and [`register_formatted_debug_wprint_80237260`]; the
/// originals reserve `0x1C` bytes on top of the requested length, allocate on
/// the opposite end of the heap (`-4` mode), format, publish and free.
///
/// # Safety
/// `owner` must be a live queue and `fmt`/`args` a valid format call.
unsafe fn p85_queue_message(
    heap_slot: usize,
    owner: usize,
    tag: u32,
    flag: u32,
    fmt: u32,
    args: u32,
    formatter: usize,
    sink: usize,
) {
    let heap = read_u32(heap_slot);
    let available = platform::call2(P85_HEAP_AVAILABLE, heap, 4);
    let capacity = available.wrapping_sub(0x1C) >> 1;
    platform::call2(P53_HEAP_SET_LOCK, heap, 0);
    let buffer = platform::call3(P53_HEAP_ALLOC, heap, capacity, 0xFFFF_FFFC);
    if buffer != 0 {
        let written = platform::call4(formatter, buffer, capacity, fmt, args);
        platform::call6(sink, owner as u32, tag, flag, 1, buffer, written);
        platform::call2(P53_HEAP_FREE, heap, buffer);
    }
}

// ---------------------------------------------------------------------------
// 0x802364D0 - queue one formatted message on script heap A
// ---------------------------------------------------------------------------

/// Formats one console-script message into a heap temporary and queues it on
/// the first script heap.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802364D0`.
/// - Address: `0x802364D0`, extent `268` bytes, ending at the `bclr 20,0` at
///   `0x802365DC`; the next body starts at `0x802365E0`.
/// - Table: none - no data word in `main.dol` names it (`v2/v15.tsv`,
///   `unreferenced`), and no `b`/`bl`/`bc` in the executable segments targets
///   it, role unknown.
/// - Observed: the varargs prologue saves `f1..f8` and `r3..r10`; `owner`,
///   `tag`, `flag` and `fmt` are kept in `r25..r28`; `available =
///   0x801D4860([r13-0x49F0], 4)`, `capacity = (available - 0x1C) >> 1`;
///   `0x801D49A0(heap, 0)` clears the lock; `0x801D4460(heap, capacity, -4)`
///   allocates; when non-null it calls `0x802E15DC(buffer, capacity, fmt,
///   va_list)`, `0x80236420(owner, tag, flag, 1, buffer, written)` and
///   `0x801D4710(heap, buffer)`.
///
/// # Arguments
/// * `owner` - `r3`, queue object whose `+0x04` list receives the record.
/// * `tag` - `r4`, stored in the record header.
/// * `flag` - `r5`, stored in the record header.
/// * `fmt` - `r6`, format string.
/// * `args` - the `va_list` descriptor the original builds at `r1+0x68`; a
///   Rust caller passes an equivalent descriptor because C varargs cannot be
///   forwarded.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `owner` must be a live queue and `fmt`/`args` a valid format call.
///
/// # Confidence
/// medium - every call, offset and store is literal; the `va_list` is taken as
/// an explicit argument (same convention as `resource::bres::nw4r_ut_text_writer_base_printf_mutable`).
pub unsafe fn register_formatted_debug_print_802364d0(owner: usize, tag: u32, flag: u32, fmt: u32, args: u32) {
    p85_queue_message(
        P53_SCRIPT_HEAP_A,
        owner,
        tag,
        flag,
        fmt,
        args,
        P85_SNPRINTF,
        P85_QUEUE_A_SINK,
    );
}

// ---------------------------------------------------------------------------
// 0x80236EB0 - queue one formatted message on script heap B
// ---------------------------------------------------------------------------

/// Formats one console-script message into a heap temporary and queues it on
/// the second script heap.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80236EB0`.
/// - Address: `0x80236EB0`, extent `268` bytes, ending at the `bclr 20,0` at
///   `0x80236FBC`; the next body starts at `0x80236FC0`.
/// - Table: none - no data word in `main.dol` names it (`v2/v15.tsv`,
///   `unreferenced`), and no `b`/`bl`/`bc` in the executable segments targets
///   it, role unknown.
/// - Observed: the queue-B twin of `0x802364D0` - same varargs prologue and
///   same `HEAP_AVAILABLE`/capacity/`HEAP_ALLOC(-4)`/free sequence, with the
///   heap word at `r13-0x49E8`, the formatter `0x802E4390` and the sink
///   `0x802371B0`; the sink's direction word is `1`.
///
/// # Arguments
/// As [`register_formatted_debug_print_802364d0`]; `owner` is the queue-B record list.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `owner` must be a live queue and `fmt`/`args` a valid format call.
///
/// # Confidence
/// medium - every call, offset and store is literal; the `va_list` is taken as
/// an explicit argument (same convention as `resource::bres::nw4r_ut_text_writer_base_printf_mutable`).
pub unsafe fn register_formatted_debug_wprint_80236eb0(owner: usize, tag: u32, flag: u32, fmt: u32, args: u32) {
    p85_queue_message(
        P53_SCRIPT_HEAP_B,
        owner,
        tag,
        flag,
        fmt,
        args,
        P85_FORMAT_INTO_BUFFER,
        P85_QUEUE_B_SINK,
    );
}

// ---------------------------------------------------------------------------
// 0x80237260 - byte-for-byte twin of 0x80236EB0
// ---------------------------------------------------------------------------

/// Formats one console-script message and queues it on the second script heap
/// (the second entry point of the same body).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80237260`.
/// - Address: `0x80237260`, extent `268` bytes, ending at the `bclr 20,0` at
///   `0x8023736C`; the next body starts at `0x80237370`.
/// - Table: none - no data word in `main.dol` names it (`v2/v15.tsv`,
///   `unreferenced`), and no `b`/`bl`/`bc` in the executable segments targets
///   it, role unknown.
/// - Observed: word-for-word `0x80236EB0` - the same `r13-0x49E8` heap word,
///   capacity `(available - 0x1C) >> 1`, `-4` allocation, `0x802E4390`
///   formatter and `0x802371B0` sink with direction `1`.
///
/// # Arguments
/// As [`register_formatted_debug_print_802364d0`].
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `owner` must be a live queue and `fmt`/`args` a valid format call.
///
/// # Confidence
/// high - the body is the same word sequence as [`register_formatted_debug_wprint_80236eb0`], which was
/// read from its own listing.
pub unsafe fn register_formatted_debug_wprint_80237260(owner: usize, tag: u32, flag: u32, fmt: u32, args: u32) {
    p85_queue_message(
        P53_SCRIPT_HEAP_B,
        owner,
        tag,
        flag,
        fmt,
        args,
        P85_FORMAT_INTO_BUFFER,
        P85_QUEUE_B_SINK,
    );
}

// ---------------------------------------------------------------------------
// 0x80236A10 - draw queued script text inside a screen rectangle
// ---------------------------------------------------------------------------

/// Draws the queued script text inside a screen rectangle.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80236A10`.
/// - Address: `0x80236A10`, extent `188` bytes, ending at the `bclr 20,0` at
///   `0x80236ACC`; the next body starts at `0x80236AD0`.
/// - Table: none - no data word in `main.dol` names it (`v2/v15.tsv`,
///   `unreferenced`), and no `b`/`bl`/`bc` in the executable segments targets
///   it, role unknown.
/// - Observed: four int-to-single conversions (the `0x43300000`/`xoris
///   0x8000`/`r2-0x4C10` bias) form `f1=(float)r5`, `f2=(float)(r5+r7)`,
///   `f3=(float)r4`, `f4=(float)(r4+r6)`; `f5`/`f6` are the small-data singles
///   at `r2-0x4C14`/`r2-0x4C18` (`0.0`/`-1.0`);
///   `0x801C1350(r1+0x38, f1..f6)` builds a projection,
///   `0x801C9840(r1+0x38, 1)` installs it, `0x801C04D0(r1+8)` makes an
///   identity, `0x801C9940(r1+8, 0)` writes it, `0x801C9A60(0)` sets the mode
///   and `0x80236880(r3)` drains queue A.
///
/// # Arguments
/// * `queue` - `r3`, queue object drained by `0x80236880`.
/// * `arg4` - `r4`, vertical origin converted to `a3`.
/// * `arg5` - `r5`, horizontal origin converted to `a1`.
/// * `arg6` - `r6`, vertical extent added to `arg4` for `a4`.
/// * `arg7` - `r7`, horizontal extent added to `arg5` for `a2`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `queue` must be a live script queue; the callees read the small-data
/// constants and write the guest GX state.
///
/// # Confidence
/// medium - every register move, conversion, constant and call is literal;
/// the `x`/`y` roles follow `0x801C1350`'s `(a1-a2)`/`(a4-a3)` divisors.
pub unsafe fn draw_queue_a_80236a10(queue: usize, arg4: u32, arg5: u32, arg6: u32, arg7: u32) {
    let x0 = arg5 as i32 as f32;
    let x1 = arg5.wrapping_add(arg7) as i32 as f32;
    let y0 = arg4 as i32 as f32;
    let y1 = arg4.wrapping_add(arg6) as i32 as f32;
    let mut projection = GuestLocal::new([0u32; 16]);
    let matrix = projection.as_mut_ptr() as usize;
    crate::platform::guest_fn!(P85_PROJECTION, fn(f32, f32, f32, f32, f32, f32, u32))(
        x0,
        x1,
        y0,
        y1,
        0.0,
        1.0,
        matrix as u32,
    );
    platform::call2(P85_INSTALL_MATRIX, matrix as u32, 1);
    let mut identity = GuestLocal::new([0u32; 12]);
    let block = identity.as_mut_ptr() as usize;
    platform::call1(P85_IDENTITY, block as u32);
    platform::call2(P85_XF_WRITE, block as u32, 0);
    platform::call1(P85_SET_MODE, 0);
    platform::call1(P85_DRAIN_QUEUE_A, queue as u32);
}

// ===========================================================================
// Lane P95 (deferred slice `work/phase15/deferred/d06.tsv`) - 0x8022A280 and
// 0x8024D750
// ===========================================================================
//
// Two record writers whose extents were walked to their own `bclr 20,0` on
// `work/dol/main.elf`. The first reserves a byte range in a ring/buffer object
// and reports the result of the copy callback; the second fills one of three
// 48-byte vector records and normalises kind `2`.

// ---------------------------------------------------------------------------
// 0x8022A280 - reserve and fill a byte range in the `+0x14`/`+0x18` buffer
// ---------------------------------------------------------------------------

/// Reserves a 32-byte-aligned range in the object's buffer, calls the
/// `0x801CAA30` writer and returns whether it succeeded.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022A280`.
/// - Address: `0x8022A280`, extent 244 bytes, ending at the `bclr 20,0` at
///   `0x8022A370`.
/// - Table: none - no data word names the address; `work/phase15/deferred/d06.tsv`
///   lists it as a deferred start, and the preceding word is zero.
/// - Observed: `r8 = [this+0x18]` (used), `r9 = [this+0x14]` (limit); the size
///   is `arg5`, clamped to `(limit - used + 31) & ~31` when
///   `(used + arg5 + 31) & ~31` exceeds `(limit + 31) & ~31`; `[this+0xC] = arg6` and `[this+0x10] =
///   arg7`; the same clamp runs again with the reloaded bound; `[this+0x6C] =
///   1`; `bl 0x801CAA30(this+0x28, arg4, size, used, 0x80239ED0,
///   [this+0x68])`; `neg`/`or`/`rlwinm 1,31,31` reduce its result to
///   "not zero"; that calls `0x80229D60(this+0x14, size)`, otherwise `[this+0x6C] =
///   0`; the flag is returned.
///
/// # Arguments
/// * `this` - buffer/ring object (r3).
/// * `source` - source pointer forwarded to `0x801CAA30` (r4).
/// * `length` - requested byte count (r5).
/// * `arg6` - first word stored at `this+0xC` (r6).
/// * `arg7` - second word stored at `this+0x10` (r7).
///
/// # Returns
/// `1` when the writer returned non-zero, else `0` (`r3`).
///
/// # Confidence
/// medium - every alignment mask, clamp, store and call is literal; the
/// callback's meaning is inferred from the code.
pub unsafe fn read_file_async_8022a280(
    this: u32,
    source: u32,
    length: u32,
    arg6: u32,
    arg7: u32,
) -> u32 {
    let obj8022a280 = Obj8022a280::at(this as usize);
    // `rlwinm rX,rX,0,0,26` clears the low five bits.
    let mut size = length;
    let used = obj8022a280.unk_18();
    let limit = obj8022a280.unk_14();
    let end = used.wrapping_add(size).wrapping_add(31) & !31;
    let capacity = limit.wrapping_add(31) & !31;
    if end > capacity {
        size = limit.wrapping_sub(used).wrapping_add(31) & !31;
    }
    // The second clamp only feeds the read (`r5`); `0x80229D60` still gets
    // the first one (`r30`).
    let used = obj8022a280.unk_18();
    let limit = obj8022a280.unk_14();
    obj8022a280.set_unk_c(arg6);
    obj8022a280.set_unk_10(arg7);
    let mut read_size = size;
    let end = used.wrapping_add(size).wrapping_add(31) & !31;
    let capacity = limit.wrapping_add(31) & !31;
    if end > capacity {
        read_size = limit.wrapping_sub(used).wrapping_add(31) & !31;
    }
    obj8022a280.set_unk_6c(1);
    let callback_state = obj8022a280.unk_68();
    let result = platform::call6(
        0x801C_AA30,
        this.wrapping_add(0x28),
        source,
        read_size,
        used,
        0x8022_9ED0,
        callback_state,
    );
    let flag = (result != 0) as u32;
    if flag != 0 {
        platform::call2(0x8022_9D60, this.wrapping_add(0x14), size);
    } else {
        obj8022a280.set_unk_6c(0);
    }
    flag
}

// ---------------------------------------------------------------------------
// 0x8024D750 - fill one of three 48-byte vector records
// ---------------------------------------------------------------------------

/// Fills record `index` (`1..=3`) of the 48-byte table from `vector`, storing
/// the negated half-scaled components; kind `2` normalises a `z-1` point into
/// `+0x18..+0x20`, kind `1` zeroes that triple.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8024D750`.
/// - Address: `0x8024D750`, extent 348 bytes, ending at the `bclr 20,0` at
///   `0x8024D8A8`.
/// - Table: none - no data word names the address; `work/phase15/deferred/d06.tsv`
///   lists it as a deferred start, and the preceding word is zero.
/// - Observed: `index-1 <= 2` and `kind != 0 && kind != 3` gate the body;
///   `[this + (index-1) + 4] = 1`; with a null `vector`,
///   `0x80238110(this + (index-1)*48 + 8)` runs and returns; otherwise the
///   three `vector` floats are stored at `+8/+0xC/+0x10` as
///   `0.5 * -component` (`SDA2-0x49EC`); kind `2` stores `(x, y, z-1.0)`
///   (`SDA2-0x49F0`), calls `0x801C1470(r1+8, r1+8)` and stores the three
///   normalised components at `+0x18/+0x1C/+0x20` with the same scale, while
///   other kinds store the `0.0` constant (`SDA2-0x49FC`) there; finally
///   `0x801C0540(entry+8, arg6, entry+8)` runs.
///
/// # Arguments
/// * `this` - table base (r3).
/// * `index` - record selector `1..=3` (r4).
/// * `vector` - three-float source, or zero (r5).
/// * `arg6` - word forwarded to `0x801C0540` (r6).
/// * `kind` - `1` zeroes the normal triple, `2` normalises (r7).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every index check, float load/store, constant and call is literal;
/// the coordinate/record roles are inferred from the fill pattern.
pub unsafe fn fill_vector_record_8024d750(
    this: u32,
    index: u32,
    vector: u32,
    arg6: u32,
    kind: u32,
) {
    let vector_view = Obj8024d750Vector::at(vector as usize);
    let slot = index.wrapping_sub(1);
    if slot > 2 || kind == 0 || kind == 3 {
        return;
    }
    let entry = this.wrapping_add(slot.wrapping_mul(48));
    let entry_view = Obj8024d750::at(entry as usize);
    // `add r4,r3,r8; stb r0,4(r4)`: the flag byte is indexed by `slot`
    // itself, not by the 48-byte stride.
    Obj8024d750::at(this.wrapping_add(slot) as usize).set_unk_4(1);
    if vector == 0 {
        platform::call1(0x8023_8110, entry.wrapping_add(8));
        return;
    }
    let scale = read_f32(crate::boot::entry::SDA2_BASE - 0x49EC);
    // Each component is loaded just before its store, and loaded again for
    // the kind-`2` point, as the original does.
    entry_view.set_unk_8(scale * -vector_view.unk_0());
    entry_view.set_unk_c(scale * -vector_view.unk_4());
    entry_view.set_unk_10(scale * -vector_view.unk_8());
    if kind == 2 {
        let z = vector_view.unk_8();
        let y = vector_view.unk_4();
        let x = vector_view.unk_0();
        let point = GuestLocal::at_frame(8, [0u32; 3]);
        let point_ptr = point.as_ptr() as u32;
        let point_ptr_view = Obj8024d750PointPtr::at(point_ptr as usize);
        point_ptr_view.set_unk_0(x);
        point_ptr_view.set_unk_4(y);
        point_ptr_view.set_unk_8(z - read_f32(crate::boot::entry::SDA2_BASE - 0x49F0));
        platform::call2(0x801C_1470, point_ptr, point_ptr);
        entry_view.set_unk_18(scale * -point_ptr_view.unk_0());
        entry_view.set_unk_1c(scale * -point_ptr_view.unk_4());
        entry_view.set_unk_20(scale * -point_ptr_view.unk_8());
    } else {
        let zero = read_f32(crate::boot::entry::SDA2_BASE - 0x49FC);
        entry_view.set_unk_18(zero);
        entry_view.set_unk_1c(zero);
        entry_view.set_unk_20(zero);
    }
    platform::call3(
        0x801C_0540,
        entry.wrapping_add(8),
        arg6,
        entry.wrapping_add(8),
    );
}

// ===========================================================================
// Lane P99 - data-referenced slice `work/phase15/w2/w03.tsv` -
// `0x802294E0`, a kind-9/kind-10 record vector update
// ===========================================================================

/// Updates a three-float record from a kind-9/kind-10 source and rewrites the
/// output vector with the `fsel` min/max pairs.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802294E0`.
/// - Address: `0x802294E0`, extent 484 bytes, ending at the `bclr 20,0` at
///   `0x802296C0`; the next start is `0x802296C8` (zero-filled).
/// - Table: slot `2` of `0x8034CC34` (word at `0x8034CC3C`), role unknown.
/// - Observed: kind `10` stores `[rec+0x2C]/[rec+0x30]` into `out+8/+4`,
///   advances `[rec+0x30]` by `0x8022DF30(rec)`, writes `[rec+0x2C]` into
///   `out`, then adds `0x8022D4A0(rec)` to `[rec+0x30]`; four `fsel` pairs
///   clamp `out` to the moved range and return `3`. Kind `9` stores
///   `[rec+0x2C]` into `out`, and when `[rec+0x58] > 0` scales the
///   `[rec+0x2C]` step by `[rec+0x44]` (or `0x8022D440(rec)`) times the
///   count, truncates with `fctiwz`, and stores the `count+1` step; it then
///   adds `0x8022D4A0(rec)` to `out+4` and stores the same four `fsel`
///   results, returning `1`. Other kinds return `0`.
///
/// # Arguments
/// * `_this` - unused context word (r3).
/// * `out` - four-float destination, `+0x0C` included (r4).
/// * `kind` - `9` or `10` (r5).
/// * `source` - pointer to a record pointer, with a float at `+8` (r6).
///
/// # Returns
/// `3` for kind `10`, `1` for kind `9`, `0` otherwise.
///
/// # Side effects
/// Writes `out` and may advance the source record's `+0x2C`/`+0x30` floats.
///
/// # Safety
/// `source` must point at a live record pointer with the used fields; `out`
/// writable for four floats.
///
/// # Confidence
/// medium - every branch, float operation, `fsel` order and store is literal;
/// the field meanings and the two helper roles are inferred.
pub unsafe fn process_text_control_char_802294e0(_this: u32, out: u32, kind: u32, source: u32) -> u32 {
    let out_view = TextRect::at(out as usize);
    let source_view = Obj802294e0::at(source as usize);
    if kind == 10 {
        let first = source_view.unk_0();
        out_view.set_right(Nw4rUtCharWriter::at(first as usize).unk_2c());
        out_view.set_top(Nw4rUtCharWriter::at(first as usize).unk_30());

        let record = source_view.unk_0();
        let target = source_view.unk_8();
        let base_y = Nw4rUtCharWriter::at(record as usize).unk_30();
        let delta = crate::platform::guest_fn!(0x8022_DF30, fn(u32) -> f32)(record);
        Nw4rUtCharWriter::at(record as usize).set_unk_2c(target);
        Nw4rUtCharWriter::at(record as usize).set_unk_30(base_y + delta);

        // `r30`, the first `source[0]`, is read again (not a fresh load).
        out_view.set_left(Nw4rUtCharWriter::at(first as usize).unk_2c());
        let moved = Nw4rUtCharWriter::at(first as usize).unk_30();
        let extra = crate::platform::guest_fn!(0x8022_D4A0, fn(u32) -> f32)(
            source_view.unk_0(),
        );
        let y = moved + extra;
        let old_x = out_view.left();
        let old_y = out_view.top();
        let old_z = out_view.right();
        let dy = y - old_y;
        let dz = old_z - old_x;
        let fsel = |a: f32, b: f32, c: f32| if a >= 0.0 { b } else { c };
        let new_y = fsel(dy, old_y, y);
        let x_hi = fsel(dz, old_x, old_z);
        let z_hi = fsel(dz, old_z, old_x);
        out_view.set_top(new_y);
        let new_w = fsel(dy, y, old_y);
        out_view.set_left(x_hi);
        out_view.set_right(z_hi);
        out_view.set_bottom(new_w);
        3
    } else if kind == 9 {
        let first = source_view.unk_0();
        out_view.set_left(Nw4rUtCharWriter::at(first as usize).unk_2c());

        let record = source_view.unk_0();
        let count = Nw4rUtCharWriter::at(record as usize).unk_58() as i32;
        if count > 0 {
            let span = if Nw4rUtCharWriter::at(record as usize).unk_43() != 0 {
                Nw4rUtCharWriter::at(record as usize).unk_44()
            } else {
                crate::platform::guest_fn!(0x8022_D440, fn(u32) -> f32)(record)
            };
            let step = source_view.unk_8();
            let distance = Nw4rUtCharWriter::at(record as usize).unk_2c() - step;
            let scaled = span * (count as f32);
            let whole = crate::rel_fill::fctiwz(distance / scaled) as i32;
            let next = (whole.wrapping_add(1)) as f32;
            Nw4rUtCharWriter::at(record as usize).set_unk_2c(step + scaled * next);
        }

        // `r29`, the first `source[0]`, not a fresh load.
        out_view.set_right(Nw4rUtCharWriter::at(first as usize).unk_2c());
        out_view.set_top(Nw4rUtCharWriter::at(first as usize).unk_30());
        let extra = crate::platform::guest_fn!(0x8022_D4A0, fn(u32) -> f32)(first);
        let y = out_view.top() + extra;
        let old_x = out_view.left();
        let old_y = out_view.top();
        let old_z = out_view.right();
        let dy = y - old_y;
        let dz = old_z - old_x;
        let fsel = |a: f32, b: f32, c: f32| if a >= 0.0 { b } else { c };
        let new_y = fsel(dy, old_y, y);
        let x_hi = fsel(dz, old_x, old_z);
        let z_hi = fsel(dz, old_z, old_x);
        out_view.set_left(x_hi);
        let new_w = fsel(dy, y, old_y);
        out_view.set_right(z_hi);
        out_view.set_top(new_y);
        out_view.set_bottom(new_w);
        1
    } else {
        0
    }
}

// ===========================================================================
// Lane P109 (unreferenced `.text` slice `work/phase15/x2/x08.tsv`) - two
// isolated four-byte empty leaves at `0x8024BF68` and `0x8024C018`
// ===========================================================================
//
// The other 26 starts in this slice are interior labels: eleven are switch
// defaults and fifteen are loop-tail epilogues, all reached by fall-through
// from a conditional branch inside an already-listed function (see
// `work/phase15/lane-P109.md`). These two are the only slots that sit between
// a neighbouring body's final tail branch and the next routine, with no
// branch or data word naming them; they are recorded as empty leaves, not as
// callable functions with arguments.

// ---------------------------------------------------------------------------
// 0x8024BF68 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8024BF68`.
/// - Address: `0x8024BF68`, extent `4` bytes, the single word `blr` at
///   `0x8024BF68`; the preceding word `0x8024BF64` is the tail branch
///   `b 0x8023CB00` of the adjacent ledger body `nw4r_g3d_g3_d_state_load_res_mat_pix`, the next word
///   `0x8024BF6C` is zero, and the next routine starts at `0x8024BF70`.
///   No data word and no `b`/`bc` in `main.dol` targets it (unreferenced).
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
/// medium - the 4-byte body is literally one `blr`, but that the slot is a
/// distinct function is inferred from the alignment gap after the neighbouring
/// tail branch; nothing references it.
pub unsafe fn noop_8024bf68() {}

// ---------------------------------------------------------------------------
// 0x8024C018 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8024C018`.
/// - Address: `0x8024C018`, extent `4` bytes, the single word `blr` at
///   `0x8024C018`; the preceding word `0x8024C014` is the tail branch
///   `b 0x8023CB30` of the adjacent ledger body `nw4r_g3d_g3_d_state_load_res_mat_tev_color`, the next word
///   `0x8024C01C` is zero, and the next routine starts at `0x8024C020`.
///   No data word and no `b`/`bc` in `main.dol` targets it (unreferenced).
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
/// medium - the 4-byte body is literally one `blr`, but that the slot is a
/// distinct function is inferred from the alignment gap after the neighbouring
/// tail branch; nothing references it.
pub unsafe fn noop_8024c018() {}

// ===========================================================================
// Lane P110 (unreferenced `.text` slice `work/phase15/x2/x09.tsv`) - one
// isolated four-byte empty leaf at `0x80257FB8`
// ===========================================================================
//
// This is the only row of `x09.tsv` that falls in the `0x80200xxx-0x80260xxx`
// range; the other 27 are in `r80260_802ed.rs` (26) or are interior labels.
// It sits after the tail branch `b 0x80257FC0` of the guard at `0x80257FA8`
// and before the `stwu r1,-0x30(r1)` routine at `0x80257FC0`.

// ---------------------------------------------------------------------------
// 0x80257FB8 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80257FB8`.
/// - Address: `0x80257FB8`, extent `4` bytes, the single word `bclr 20,0`
///   (`0x4E800020`) at `0x80257FB8`; the preceding word `0x80257FB4` is the
///   tail branch `b 0x80257FC0` of the `li r0,0`/`cmpi`/`bclr 4,2` guard at
///   `0x80257FA8`, the next word `0x80257FBC` is zero, and the next routine
///   starts at `0x80257FC0` with `stwu r1,-0x30(r1)`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `x2/x09.tsv`); a scan of every `b`/`bc` in the executable segments finds
///   no branch target either.
/// - Observed: the whole body is `bclr 20,0`; no instruction reads an argument
///   register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the 4-byte body is literally one `blr`, but the preceding tail
/// branch jumps over it to `0x80257FC0`; it is a dead alignment slot that is
/// recorded as an empty leaf, not as a callable routine.
pub unsafe fn noop_80257fb8() {}

// ===========================================================================
// Lane P108 (unreferenced `.text` slice `work/phase15/x2/x07.tsv`) - one
// isolated four-byte empty leaf at `0x8021B770`
// ===========================================================================
//
// This slice's 28 starts are almost all interior labels. Twenty-six are
// `blr` words: seventeen are the fall-through return of a switch ladder or a
// loop, five are dead slots a `b` jumps over by four bytes, two are the
// default arm of a jump-table dispatcher, and one is the second adjacent
// `blr` of a frame epilogue; the remaining one is recorded below. The two
// `stwu` candidates are real starts but are not settled here: `0x801AD8A0`
// is the 764-byte MetroTRK exception
// reporter, and `0x801D9960` is already transcribed as the body of
// `nand_simple_safe_open` in `src/runtime/dvd.rs`. Full reasons are in
// `work/phase15/lane-P108.md`. The one slot that sits between a neighbouring
// body's final tail branch and the next routine, with no branch or data word
// naming it, is recorded below as an empty leaf.

// ---------------------------------------------------------------------------
// 0x8021B770 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021B770`.
/// - Address: `0x8021B770`, extent `4` bytes, the single word `bclr 20,0`
///   (`0x4E800020`). The preceding word `0x8021B76C` is the tail branch
///   `b 0x801F9D30` of the adjacent helper, and the next routine starts
///   immediately at `0x8021B774` (`lbz r0,0x68(r3)`). No data word and no
///   `b`/`bc` in `main.dol` targets this address (unreferenced).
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
/// medium - the 4-byte body is literally one `blr`; that the slot is a
/// distinct function is inferred from the unconditional tail branch before it
/// and the next routine at `0x8021B774`, because nothing references it.
pub unsafe fn noop_8021b770() {}

// ===========================================================================
// Lane P116 - deferred2 slice `work/phase15/deferred2/e02.tsv` -
// `0x8024EBD0` and `0x8024F1A0`
// ===========================================================================
//
// Two `nw4r::g3d` calcview helpers that share their normalise/scale tail.
// Extents are recursive-descent measurements on `work/dol/main.elf`; both
// starts are standard `stwu` prologues preceded by a zero word.

/// Builds the axis-scaled matrix shared by `0x8024EBD0` and `0x8024F1A0`.
///
/// # Original
/// Host-side helper; no binary address. The originals normalise `(v0, v1)`
/// through `0x801C1470` unless both components are within the SDA2 epsilon at
/// `0x8042E6CC`, then scale the matrix's basis columns by `sum * 0x80237BA0`
/// (`nw4r::math::FrSqrt`) and store the rotated axes at
/// `+0/+4/+8/+0x10/+0x14/+0x18/+0x20/+0x24/+0x28`; the translation words
/// `+0x0C/+0x1C/+0x2C` stay untouched. A zero vector instead reaches
/// `0x80238110` (`MTX34Zero`).
///
/// # Safety
/// `dest` must be writable for the nine basis floats; `matrix + index*0x30`
/// must be readable through `+0x28`.
///
/// # Confidence
/// medium - the branch polarities, the `FrSqrt` product and all nine stores
/// are literal; the helper exists only to keep the two address bodies equal.
unsafe fn lane_p116_axis_matrix(
    dest: u32,
    matrix: u32,
    flag: u32,
    index: u32,
    vector: [f32; 3],
) {
    let dest_view = RecLaneP116AxisMatrixDest::at(dest as usize);
    let epsilon = read_f32(0x8042_E6CC);
    if !(vector[0].abs() >= epsilon) && !(vector[1].abs() >= epsilon) {
        platform::call1(0x8023_8110, dest);
        return;
    }

    let mut normalized = crate::platform::GuestLocal::new(vector);
    platform::call2(
        0x801C_1470,
        normalized.as_mut_ptr() as u32,
        normalized.as_ptr() as u32,
    );
    let n0 = normalized[0];
    let n1 = normalized[1];

    let base = matrix.wrapping_add(index.wrapping_mul(0x30)) as usize;
    let base_view = RecLaneP116AxisMatrix::at(base);
    let fr_sqrt = crate::platform::guest_fn!(0x8023_7BA0, fn(f32) -> f32);
    let length = |first: f32, second: f32, third: f32| -> f32 {
        let sum = (first * first + second * second) + third * third;
        if !(sum <= 0.0) {
            sum * fr_sqrt(sum)
        } else {
            0.0
        }
    };

    if flag != 0 {
        let scale = length(
            base_view.unk_0(),
            base_view.unk_10(),
            base_view.unk_20(),
        );
        dest_view.set_unk_0(n1 * scale);
        dest_view.set_unk_4(n0 * scale);
        dest_view.set_unk_8(0.0);
        // `ps_neg` after `ps_muls0`: the product is negated.
        dest_view.set_unk_10(-(n0 * scale));
        dest_view.set_unk_14(n1 * scale);
        dest_view.set_unk_18(0.0);
        dest_view.set_unk_20(0.0);
        dest_view.set_unk_24(0.0);
        dest_view.set_unk_28(scale);
    } else {
        let len0 = length(
            base_view.unk_0(),
            base_view.unk_10(),
            base_view.unk_20(),
        );
        let len1 = length(
            base_view.unk_4(),
            base_view.unk_14(),
            base_view.unk_24(),
        );
        let len2 = length(
            base_view.unk_8(),
            base_view.unk_18(),
            base_view.unk_28(),
        );
        dest_view.set_unk_0(n1 * len0);
        dest_view.set_unk_4(n0 * len1);
        dest_view.set_unk_8(0.0);
        dest_view.set_unk_10(-n0 * len0);
        dest_view.set_unk_14(n1 * len1);
        dest_view.set_unk_18(0.0);
        dest_view.set_unk_20(0.0);
        dest_view.set_unk_24(0.0);
        dest_view.set_unk_28(len2);
    }
}

// ---------------------------------------------------------------------------
// 0x8024EBD0 - scale the basis axes from the `(m01, m11)` vector
// ---------------------------------------------------------------------------

/// Normalises `(m01, m11)` and writes the axis-scaled 3x4 matrix at `dest`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8024EBD0`.
/// - Address: `0x8024EBD0`, extent 608 bytes, ending at the `bclr 20,0` at
///   `0x8024EE2C`; the next body starts at `0x8024EE30`.
/// - Table: none - no data word points at `0x8024EBD0` (deferred2 pool).
/// - Observed: `f2 = [matrix+4]`, `f3 = [matrix+0x14]`, both stored in
///   `r1+8/r1+0xC` with `0.0` at `r1+0x10`; the `fcmpo`/`cror 2,1,2` pair
///   against the `0x8042E6CC` epsilon sends a vector with both components
///   below it to `0x80238110` (`MTX34Zero`). Otherwise `0x801C1470`
///   (`PSVECNormalize`) normalises `r1+8` in place. With `r5 != 0` the first
///   column `[matrix+0]/[+0x10]/[+0x20]` is measured, `0x80237BA0` (`FrSqrt`)
///   gives its length, and the paired-single stores write
///   `dest+0 = n1*len`, `+4 = n0*len`, `+8 = 0`, `+0x10 = -n0*len`,
///   `+0x14 = n1*len`, `+0x18 = 0`, `+0x20/+0x24 = 0` and `+0x28 = len`.
///   With `r5 == 0` the three columns are measured separately and
///   `dest+0 = n1*len0`, `+4 = n0*len1`, `+0x10 = -n0*len0`,
///   `+0x14 = n1*len1`, `+0x28 = len2`; the other stores are unchanged. The
///   matrix index is `r8`, the matrix is `r4`, the
///   destination `r3`; `r6`/`r7` are not read.
///
/// # Arguments
/// * `dest` - destination 3x4 matrix (r3).
/// * `matrix` - source 3x4 matrix array (r4).
/// * `flag` - non-zero selects the single-column scale (r5).
/// * `_arg6` - unused register (r6).
/// * `_arg7` - unused register (r7).
/// * `index` - 0x30-byte matrix index (r8).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the epsilon branch, both scale paths, every store offset and the
/// `FrSqrt` product are literal; the g3d field names are inferred from the
/// `GetModelLocalAxisY2` twin.
pub unsafe fn scale_axis_matrix_8024ebd0(
    dest: u32,
    matrix: u32,
    flag: u32,
    _arg6: u32,
    _arg7: u32,
    index: u32,
) {
    // `lfs f2,4(r3)` / `lfs f3,0x14(r3)`: the axis comes from `dest`
    // (`r3`), not from `matrix`.
    let matrix_view = Obj8024ebd0::at(dest as usize);
    let vector = [
        matrix_view.unk_4(),
        matrix_view.unk_14(),
        0.0,
    ];
    lane_p116_axis_matrix(dest, matrix, flag, index, vector);
}

// ---------------------------------------------------------------------------
// 0x8024F1A0 - select the axis pair, then run the same scale tail
// ---------------------------------------------------------------------------

/// Resolves the `(m01, m11)` axis pair either from a `ResMdl` node or from the
/// source matrix, then writes the same axis-scaled matrix as `0x8024EBD0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8024F1A0`.
/// - Address: `0x8024F1A0`, extent 780 bytes, ending at the `bclr 20,0` at
///   `0x8024F4A8`; the word after it is zero.
/// - Table: none - no data word points at `0x8024F1A0` (deferred2 pool).
/// - Observed: `r6 = [object] + 0x4C`; the word at `r6 + [r6+0x24] +
///   index*4 + 4` is read. When it is negative the vector is
///   `[matrix+index*0x30+4]`/`[+0x14]`/`0.0`; otherwise `0x8023B2A0`
///   (`ResMdl::GetResNode`) resolves the node, its `+0x5C` offset is added, and
///   `0x8024EA30` (`GetModelLocalAxisY2`) fills the vector from
///   `matrix+index*0x30` and `matrix+node*0x30` (or `matrix+0` when the node
///   is null). The shared tail from `0x8024F2A4` is the `0x8024EBD0` one:
///   the `0x8042E6CC` epsilon, `PSVECNormalize` (`0x801C1470`), the
///   `FrSqrt` (`0x80237BA0`) column lengths and the nine basis stores; a
///   zero vector reaches `0x80238110` (`MTX34Zero`). `r3` is the destination,
///   `r4` the matrix, `r5` the flag, `r7` the model (r6 is unused), `r8` the
///   index.
///
/// # Arguments
/// * `dest` - destination 3x4 matrix (r3).
/// * `matrix` - source 3x4 matrix array (r4).
/// * `flag` - non-zero selects the single-column scale (r5).
/// * `_arg6` - unused register (r6).
/// * `object` - model whose node table selects the axis pair (r7).
/// * `index` - 0x30-byte matrix index (r8).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the node lookup, the `+0x5C`/`+0x10` indirections, the null
/// fallback and the shared scale tail are literal; the `ResMdl` field roles
/// are inferred from the named `GetResNode`/`GetModelLocalAxisY2` callees.
pub unsafe fn scale_axis_matrix_from_node_8024f1a0(
    dest: u32,
    matrix: u32,
    flag: u32,
    _arg6: u32,
    object: u32,
    index: u32,
) {
    let table = read_u32(object as usize) as usize + 0x4C;
    let table_view = Obj8024f1a0Table::at(table);
    let entry = table + table_view.unk_24() as usize + index as usize * 4;
    let entry_view = Obj8024f1a0Entry::at(entry);
    let node_index = entry_view.unk_4() as i32;
    let vector = if node_index < 0 {
        let base = matrix.wrapping_add(index.wrapping_mul(0x30)) as usize;
        let base_view = Obj8024f1a0::at(base);
        [base_view.unk_4(), base_view.unk_14(), 0.0]
    } else {
        let node = platform::call2(0x8023_B2A0, object, node_index as u32);
        let offset = Nw4rG3dResNode::at(node as usize).unk_5c();
        let node = if offset != 0 {
            node.wrapping_add(offset)
        } else {
            0
        };
        if node == 0 {
            // `beq 0x8024F260`: a null node falls back to the matrix axis.
            let base = matrix.wrapping_add(index.wrapping_mul(0x30)) as usize;
            let base_view = Obj8024f1a0::at(base);
            let vector = [base_view.unk_4(), base_view.unk_14(), 0.0];
            lane_p116_axis_matrix(dest, matrix, flag, index, vector);
            return;
        }
        let other = Nw4rG3dResNode::at(node as usize).unk_10();
        let mut vector = crate::platform::GuestLocal::new([0f32; 3]);
        platform::call3(
            0x8024_EA30,
            vector.as_mut_ptr() as u32,
            matrix.wrapping_add(index.wrapping_mul(0x30)),
            matrix.wrapping_add(other.wrapping_mul(0x30)),
        );
        [vector[0], vector[1], vector[2]]
    };
    lane_p116_axis_matrix(dest, matrix, flag, index, vector);
}

// ---------------------------------------------------------------------------
// 0x8021328C - L2CAP CLOSED-state event dispatcher (`l2c_csm_closed`)
// ---------------------------------------------------------------------------

/// Dispatches L2CAP channel events in the CLOSED state for `ccb`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021328C`.
/// - Address: `0x8021328C`, extent 660 bytes, ending at the `bclr 20,0` at
///   `0x8021351C`.
/// - Table: none - unreferenced in data tables (tail-called via the `b` ladder
///   in `l2c_csm_execute`).
/// - Observed: loads `p_rcb = [r3+0x30]`, caches `Disconnect_Ind_Cb =
///   [p_rcb+0x18]`, `ConnectCfm_Cb = [p_rcb+0x08]` and `local_cid =
///   [r3+0x14]`, traces through `0x801F9D30` when `[0x803D4C40] >= 4`, and
///   switches on `r4 <= 0x1E` via the jump table at `0x8034AA10`. Arms `0`,
///   `10` and `20` call `0x8020815C` (`btm_sec_l2cap_access_req`) with
///   callback `0x80214AA8` and update `[ccb+4]`; arms `1`, `3`, `8` and `30`
///   optionally trace (`0x801F9D30`/`0x801F9D50`), release the CCB via
///   `0x80217DE4` and invoke the cached RCB callback (`bcctrl`); arm `7`
///   calls `0x80216D94`, sets `[ccb+4] = 3` and starts timer `0x801FA320`;
///   arms `19`/`29` free `p_data` via `0x801F7240`; arm `26` calls
///   `0x80217DE4`.
///
/// # Arguments
/// * `ccb` - L2CAP channel control block pointer (`r3`).
/// * `event` - L2CAP state-machine event code (`r4`).
/// * `p_data` - optional event payload pointer (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every jump-table arm, trace guard, store and indirect callback is
/// literal; L2CAP symbol names are inferred from the format strings at
/// `0x8034A974`/`0x8034A990`/`0x8034A9D4`.
pub unsafe fn dispatch_l2cap_closed_event_8021328c(ccb: u32, event: u32, p_data: u32) {
    let p_data_view = Obj8021328c::at(p_data as usize);
    let ccb_view = L2capCcb::at(ccb as usize);
    let rcb = ccb_view.callbacks();
    let rcb_view = Obj8021328cRcb::at(rcb as usize);
    let disconnect_ind_cb = rcb_view.unk_18();
    let connect_cfm_cb = rcb_view.unk_8();
    let local_cid = ccb_view.local_cid() as u32;

    if read_u8(0x803D_4C40) >= 4 {
        platform::call3(0x801F_9D30, 0x0008_0003, 0x8034_A974, event);
    }

    match event {
        0 => {
            ccb_view.set_state(1);
            let lcb = ccb_view.unk_10();
            let rcb_cur = ccb_view.callbacks();
            platform::call5(
                0x8020_815C,
                lcb.wrapping_add(0x2A),
                Obj8021328cRcbCur::at(rcb_cur as usize).unk_2() as u32,
                L2capLcb::at(lcb as usize).unk_28() as u32,
                1,
                0x8021_4AA8,
            );
        }
        1 => {
            if read_u8(0x803D_4C40) >= 3 {
                platform::call4(
                    0x801F_9D50,
                    0x0008_0002,
                    0x8034_A9D4,
                    ccb_view.local_cid() as u32,
                    p_data_view.unk_6() as u32,
                );
            }
            platform::call1(0x8021_7DE4, ccb);
            platform::call2(
                connect_cfm_cb as usize,
                local_cid,
                p_data_view.unk_6() as u32,
            );
        }
        3 => {
            if read_u8(0x803D_4C40) >= 3 {
                platform::call3(
                    0x801F_9D30,
                    0x0008_0002,
                    0x8034_A990,
                    ccb_view.local_cid() as u32,
                );
            }
            platform::call1(0x8021_7DE4, ccb);
            platform::call2(disconnect_ind_cb as usize, local_cid, 0);
        }
        7 => {
            platform::call1(0x8021_6D94, ccb);
            ccb_view.set_state(3);
            platform::call3(0x801F_A320, ccb.wrapping_add(0x18), 3, 60);
        }
        8 => {
            if read_u8(0x803D_4C40) >= 3 {
                platform::call4(
                    0x801F_9D50,
                    0x0008_0002,
                    0x8034_A9D4,
                    ccb_view.local_cid() as u32,
                    0xEEEE,
                );
            }
            platform::call1(0x8021_7DE4, ccb);
            platform::call2(connect_cfm_cb as usize, local_cid, 3);
        }
        10 => {
            ccb_view.set_state(2);
            let lcb = ccb_view.unk_10();
            let rcb_cur = ccb_view.callbacks();
            platform::call5(
                0x8020_815C,
                lcb.wrapping_add(0x2A),
                Obj8021328cRcbCur::at(rcb_cur as usize).unk_2() as u32,
                L2capLcb::at(lcb as usize).unk_28() as u32,
                0,
                0x8021_4AA8,
            );
        }
        19 | 29 => {
            platform::call1(0x801F_7240, p_data);
        }
        20 => {
            let lcb = ccb_view.unk_10();
            let rcb_cur = ccb_view.callbacks();
            let res = platform::call5(
                0x8020_815C,
                lcb.wrapping_add(0x2A),
                Obj8021328cRcbCur::at(rcb_cur as usize).unk_2() as u32,
                L2capLcb::at(lcb as usize).unk_28() as u32,
                1,
                0x8021_4AA8,
            );
            if (res & 0xFF) == 1 {
                ccb_view.set_state(1);
            }
        }
        26 => {
            platform::call1(0x8021_7DE4, ccb);
        }
        30 => {
            if read_u8(0x803D_4C40) >= 3 {
                platform::call4(
                    0x801F_9D50,
                    0x0008_0002,
                    0x8034_A9D4,
                    ccb_view.local_cid() as u32,
                    0xEEEE,
                );
            }
            platform::call1(0x8021_7DE4, ccb);
            platform::call2(connect_cfm_cb as usize, local_cid, 0xEEEE);
        }
        _ => {}
    }
}

/// `fres r` then one Newton step in paired singles: `ps_add t,r,r`,
/// `ps_mul q,r,r`, `ps_nmsub inv,len,q,t` (`inv = -(len * q - t)`).
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Confidence
/// high - the interpreter's `fres` is the single-rounded exact reciprocal and
/// [`platform::fnmsubs`] is its fused `ps_nmsub` (including the NaN sign the
/// final negation gives a `0 * inf` product).
fn g3d_billboard_reciprocal(len: f32) -> f32 {
    let r = 1.0f32 / len;
    let twice = r + r;
    let square = platform::fmuls(r as f64, r as f64);
    platform::fnmsubs(len as f64, square as f64, twice as f64)
}

/// Computes the Euclidean length of column `col` (`0..=2`) of a 3x4 matrix at
/// `base` using `0x80237BA0` (`nw4r::math::FrSqrt`).
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Safety
/// `base + col * 4` through `base + 0x20 + col * 4` must be readable floats.
///
/// # Confidence
/// medium - matches the `fmuls`/`fadds`/`fcmpo`/`cror 2,0,2`/`FrSqrt` idiom
/// used across `0x8024F4B0`, `0x8024F8C0` and `0x8024FBC0`.
unsafe fn g3d_billboard_col_len(base: usize, col: usize) -> f32 {
    let off = col * 4;
    let a = RecG3dBillboardColLenBase::at(base).unk_0_by_1(off);
    let b = RecG3dBillboardColLenBase::at(base).unk_10_by_1(off);
    let c = RecG3dBillboardColLenBase::at(base).unk_20_by_1(off);
    let sum = (a * a + b * b) + c * c;
    let zero = read_f32(0x8042_E6C8);
    if !(sum <= zero) {
        let fr_sqrt = platform::guest_fn!(0x8023_7BA0, fn(f32) -> f32);
        sum * fr_sqrt(sum)
    } else {
        zero
    }
}

/// Writes three scaled basis column vectors into the 3x3 rotation part of the
/// 3x4 matrix at `dest`, leaving the translation column untouched.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Safety
/// `dest` must be writable at offsets `+0x00..=+0x28`.
///
/// # Confidence
/// medium - exact column-major paired-single store sequence of the g3d
/// billboard functions.
unsafe fn g3d_billboard_store_basis(
    dest: u32,
    vx: [f32; 3],
    vy: [f32; 3],
    vz: [f32; 3],
    sx: f32,
    sy: f32,
    sz: f32,
) {
    let d = dest as usize;
    let d_view = RecG3dBillboardStoreBasis::at(d);
    d_view.set_unk_0(vx[0] * sx);
    d_view.set_unk_4(vy[0] * sy);
    d_view.set_unk_8(vz[0] * sz);
    d_view.set_unk_10(vx[1] * sx);
    d_view.set_unk_14(vy[1] * sy);
    d_view.set_unk_18(vz[1] * sz);
    d_view.set_unk_20(vx[2] * sx);
    d_view.set_unk_24(vy[2] * sy);
    d_view.set_unk_28(vz[2] * sz);
}

// ---------------------------------------------------------------------------
// 0x8024F4B0 - perspective billboard basis from model local Y axis
// ---------------------------------------------------------------------------

/// Builds a perspective billboard 3x4 basis matrix at `dest` using the
/// negated translation as Z and the model/parent Y axis from `object`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8024F4B0`.
/// - Address: `0x8024F4B0`, extent 1032 bytes, ending at the `bclr 20,0` at
///   `0x8024F8B4`.
/// - Table: data-ref site `0x802F8EE0` (g3d billboard function table).
/// - Observed: negates `[dest+0x0C/+0x1C/+0x2C]` into `v_z`, resolves the
///   parent node index at `[object]+0x4C + [[object]+0x70] + index*4 + 4`
///   through `0x8023B2A0` (`ResMdl::GetResNode`) and `0x8024EAF0` (or falls
///   back to column 1 of `matrix+index*0x30`), checks `v_z` against epsilon
///   `0x8042E6CC`, normalises via `0x801C1470`, crosses `v_y x v_z -> v_x`
///   (`0x801C1530`), checks and normalises `v_x`, crosses `v_z x v_x -> v_y`,
///   and scales columns by column 0 (`flag != 0`) or columns 0/1/2
///   (`flag == 0`) via `0x80237BA0`; degenerate vectors call `0x80238110`
///   (`MTX34Zero`).
///
/// # Arguments
/// * `dest` - destination 3x4 matrix (`r3`).
/// * `matrix` - source 3x4 matrix array (`r4`).
/// * `flag` - non-zero selects uniform scale from column 0 (`r5`).
/// * `_arg6` - unused register (`r6`).
/// * `object` - `ResMdl` handle used to resolve the parent node (`r7`).
/// * `index` - 0x30-byte matrix index (`r8`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every branch, epsilon guard, cross product, `FrSqrt` length and
/// store offset is literal; g3d billboard role is inferred from `0x8024F1A0`.
pub unsafe fn build_perspective_basis_8024f4b0(
    dest: u32,
    matrix: u32,
    flag: u32,
    _arg6: u32,
    object: u32,
    index: u32,
) {
    let dest_view = Obj8024f4b0Dest::at(dest as usize);
    let mut v_z = GuestLocal::new([
        -dest_view.unk_c(),
        -dest_view.unk_1c(),
        -dest_view.unk_2c(),
    ]);
    let mut v_y = GuestLocal::new([0.0f32; 3]);

    let mdl_hdr = read_u32(object as usize);
    let mdl_hdr_view = Obj8024f4b0::at(mdl_hdr as usize);
    let table_entry = mdl_hdr
        .wrapping_add(0x4C)
        .wrapping_add(mdl_hdr_view.unk_70())
        .wrapping_add(index.wrapping_mul(4));
    let table_entry_view = Obj8024f4b0TableEntry::at(table_entry as usize);
    let node_index = table_entry_view.unk_4() as i32;
    let mat_off = index.wrapping_mul(0x30);
    let base = matrix.wrapping_add(mat_off) as usize;
    let base_view = Obj8024f4b0Base::at(base);

    if node_index < 0 {
        v_y[0] = base_view.unk_4();
        v_y[1] = base_view.unk_14();
        v_y[2] = base_view.unk_24();
    } else {
        let node = platform::call2(0x8023_B2A0, object, node_index as u32);
        let offset = Nw4rG3dResNode::at(node as usize).unk_5c();
        let node = if offset != 0 {
            node.wrapping_add(offset)
        } else {
            0
        };
        if node == 0 {
            v_y[0] = base_view.unk_4();
            v_y[1] = base_view.unk_14();
            v_y[2] = base_view.unk_24();
        } else {
            let other = Nw4rG3dResNode::at(node as usize).unk_10();
            platform::call3(
                0x8024_EAF0,
                v_y.as_mut_ptr() as u32,
                matrix.wrapping_add(mat_off),
                matrix.wrapping_add(other.wrapping_mul(0x30)),
            );
        }
    }

    let eps = read_f32(0x8042_E6CC);
    if !(v_z[0].abs() >= eps) && !(v_z[1].abs() >= eps) && !(v_z[2].abs() >= eps) {
        platform::call1(0x8023_8110, dest);
        return;
    }

    platform::call2(0x801C_1470, v_z.as_mut_ptr() as u32, v_z.as_ptr() as u32);
    let mut v_x = GuestLocal::new([0.0f32; 3]);
    platform::call3(
        0x801C_1530,
        v_y.as_ptr() as u32,
        v_z.as_ptr() as u32,
        v_x.as_mut_ptr() as u32,
    );

    let eps = read_f32(0x8042_E6CC);
    if !(v_x[0].abs() >= eps) && !(v_x[1].abs() >= eps) && !(v_x[2].abs() >= eps) {
        platform::call1(0x8023_8110, dest);
        return;
    }

    platform::call2(0x801C_1470, v_x.as_mut_ptr() as u32, v_x.as_ptr() as u32);
    platform::call3(
        0x801C_1530,
        v_z.as_ptr() as u32,
        v_x.as_ptr() as u32,
        v_y.as_mut_ptr() as u32,
    );

    let vx = [v_x[0], v_x[1], v_x[2]];
    let vy = [v_y[0], v_y[1], v_y[2]];
    let vz = [v_z[0], v_z[1], v_z[2]];
    if flag != 0 {
        let s = g3d_billboard_col_len(base, 0);
        g3d_billboard_store_basis(dest, vx, vy, vz, s, s, s);
    } else {
        let s0 = g3d_billboard_col_len(base, 0);
        let s1 = g3d_billboard_col_len(base, 1);
        let s2 = g3d_billboard_col_len(base, 2);
        g3d_billboard_store_basis(dest, vx, vy, vz, s0, s1, s2);
    }
}

// ---------------------------------------------------------------------------
// 0x8024F8C0 - Y-axis orthographic billboard basis
// ---------------------------------------------------------------------------

/// Builds a Y-axis billboard 3x4 basis matrix at `dest` preserving column 1.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8024F8C0`.
/// - Address: `0x8024F8C0`, extent 764 bytes, ending at the `bclr 20,0` at
///   `0x8024FBB8`.
/// - Table: data-ref site `0x802F8EE4` (g3d billboard function table).
/// - Observed: loads `v_y = [dest+4, dest+0x14, dest+0x24]` and `v_x =
///   [dest+0x14, -dest+4, 0.0]`, guards `v_y` against `0x8042E6CC`, measures
///   column 1 length `len1` of `matrix+index*0x30` via `0x80237BA0`, scales
///   `v_y` by `1.0 / len1` (`fres` + one Newton-Raphson step), guards
///   `v_x[0..2]` against `0x8042E6CC`, normalises `v_x` (`0x801C1470`),
///   crosses `v_x x v_y -> v_z` (`0x801C1530`), and stores columns scaled by
///   `len1` (`flag != 0`) or `(len0, len1, len2)` (`flag == 0`); degenerate
///   vectors call `0x80238110` (`MTX34Zero`).
///
/// # Arguments
/// * `dest` - destination 3x4 matrix (`r3`).
/// * `matrix` - source 3x4 matrix array (`r4`).
/// * `flag` - non-zero selects uniform scale from column 1 (`r5`).
/// * `_arg6` - unused register (`r6`).
/// * `_arg7` - unused register (`r7`).
/// * `index` - 0x30-byte matrix index (`r8`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every guard, reciprocal scale, cross product and store is literal;
/// `fres` + Newton step is [`g3d_billboard_reciprocal`].
pub unsafe fn build_y_axis_basis_8024f8c0(
    dest: u32,
    matrix: u32,
    flag: u32,
    _arg6: u32,
    _arg7: u32,
    index: u32,
) {
    let dest_view = Obj8024f8c0::at(dest as usize);
    let eps = read_f32(0x8042_E6CC);
    let zero = read_f32(0x8042_E6C8);
    let y0 = dest_view.unk_4();
    let y1 = dest_view.unk_14();
    let y2 = dest_view.unk_24();

    let mut v_y = GuestLocal::new([y0, y1, y2]);
    let mut v_x = GuestLocal::new([y1, -y0, zero]);

    if !(y0.abs() >= eps) && !(y1.abs() >= eps) && !(y2.abs() >= eps) {
        platform::call1(0x8023_8110, dest);
        return;
    }

    let base = matrix.wrapping_add(index.wrapping_mul(0x30)) as usize;
    let len1 = g3d_billboard_col_len(base, 1);
    let inv_len1 = g3d_billboard_reciprocal(len1);
    v_y[0] *= inv_len1;
    v_y[1] *= inv_len1;
    v_y[2] *= inv_len1;

    let eps = read_f32(0x8042_E6CC);
    if !(v_x[0].abs() >= eps) && !(v_x[1].abs() >= eps) {
        platform::call1(0x8023_8110, dest);
        return;
    }

    platform::call2(0x801C_1470, v_x.as_mut_ptr() as u32, v_x.as_ptr() as u32);
    let mut v_z = GuestLocal::new([0.0f32; 3]);
    platform::call3(
        0x801C_1530,
        v_x.as_ptr() as u32,
        v_y.as_ptr() as u32,
        v_z.as_mut_ptr() as u32,
    );

    let vx = [v_x[0], v_x[1], v_x[2]];
    let vy = [v_y[0], v_y[1], v_y[2]];
    let vz = [v_z[0], v_z[1], v_z[2]];
    if flag != 0 {
        g3d_billboard_store_basis(dest, vx, vy, vz, len1, len1, len1);
    } else {
        let len0 = g3d_billboard_col_len(base, 0);
        let len2 = g3d_billboard_col_len(base, 2);
        g3d_billboard_store_basis(dest, vx, vy, vz, len0, len1, len2);
    }
}

// ---------------------------------------------------------------------------
// 0x8024FBC0 - Y-axis perspective billboard basis
// ---------------------------------------------------------------------------

/// Builds a perspective Y-axis billboard 3x4 basis matrix at `dest`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8024FBC0`.
/// - Address: `0x8024FBC0`, extent 812 bytes, ending at the `bclr 20,0` at
///   `0x8024FEE8`.
/// - Table: data-ref site `0x802F8EE8` (g3d billboard function table).
/// - Observed: loads `v_y = [dest+4, dest+0x14, dest+0x24]` and `v_z =
///   [-dest+0x0C, -dest+0x1C, -dest+0x2C]`, guards `v_y` against `0x8042E6CC`,
///   computes column 1 length `len1` of `matrix+index*0x30` via `0x80237BA0`,
///   scales `v_y` by `1.0 / len1` (`fres` + Newton step), crosses
///   `v_y x v_z -> v_x` (`0x801C1530`), guards `v_x` against `0x8042E6CC`,
///   normalises `v_x` (`0x801C1470`), crosses `v_x x v_y -> v_z`, and writes
///   the basis scaled by `len1` (`flag != 0`) or `(len0, len1, len2)`
///   (`flag == 0`); degenerate vectors call `0x80238110` (`MTX34Zero`).
///
/// # Arguments
/// * `dest` - destination 3x4 matrix (`r3`).
/// * `matrix` - source 3x4 matrix array (`r4`).
/// * `flag` - non-zero selects uniform scale from column 1 (`r5`).
/// * `_arg6` - unused register (`r6`).
/// * `_arg7` - unused register (`r7`).
/// * `index` - 0x30-byte matrix index (`r8`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every guard, cross product, length calculation and store is
/// literal; `fres` + Newton step is [`g3d_billboard_reciprocal`].
pub unsafe fn build_perspective_y_basis_8024fbc0(
    dest: u32,
    matrix: u32,
    flag: u32,
    _arg6: u32,
    _arg7: u32,
    index: u32,
) {
    let dest_view = Obj8024fbc0::at(dest as usize);
    let eps = read_f32(0x8042_E6CC);
    let y0 = dest_view.unk_4();
    let y1 = dest_view.unk_14();
    let y2 = dest_view.unk_24();

    let mut v_y = GuestLocal::new([y0, y1, y2]);
    let mut v_z = GuestLocal::new([
        -dest_view.unk_c(),
        -dest_view.unk_1c(),
        -dest_view.unk_2c(),
    ]);

    if !(y0.abs() >= eps) && !(y1.abs() >= eps) && !(y2.abs() >= eps) {
        platform::call1(0x8023_8110, dest);
        return;
    }

    let base = matrix.wrapping_add(index.wrapping_mul(0x30)) as usize;
    let len1 = g3d_billboard_col_len(base, 1);
    let inv_len1 = g3d_billboard_reciprocal(len1);
    v_y[0] *= inv_len1;
    v_y[1] *= inv_len1;
    v_y[2] *= inv_len1;

    let mut v_x = GuestLocal::new([0.0f32; 3]);
    platform::call3(
        0x801C_1530,
        v_y.as_ptr() as u32,
        v_z.as_ptr() as u32,
        v_x.as_mut_ptr() as u32,
    );

    let eps = read_f32(0x8042_E6CC);
    if !(v_x[0].abs() >= eps) && !(v_x[1].abs() >= eps) && !(v_x[2].abs() >= eps) {
        platform::call1(0x8023_8110, dest);
        return;
    }

    platform::call2(0x801C_1470, v_x.as_mut_ptr() as u32, v_x.as_ptr() as u32);
    platform::call3(
        0x801C_1530,
        v_x.as_ptr() as u32,
        v_y.as_ptr() as u32,
        v_z.as_mut_ptr() as u32,
    );

    let vx = [v_x[0], v_x[1], v_x[2]];
    let vy = [v_y[0], v_y[1], v_y[2]];
    let vz = [v_z[0], v_z[1], v_z[2]];
    if flag != 0 {
        g3d_billboard_store_basis(dest, vx, vy, vz, len1, len1, len1);
    } else {
        let len0 = g3d_billboard_col_len(base, 0);
        let len2 = g3d_billboard_col_len(base, 2);
        g3d_billboard_store_basis(dest, vx, vy, vz, len0, len1, len2);
    }
}

/// Invokes a `ScnMdlSimple` user callback slot when the callback pointer,
/// execution mask (`+0xDA`) and timing mask (`+0xD8`) all match.
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Safety
/// `this` and its callback vtable (when non-null) must be valid guest pointers.
///
/// # Confidence
/// medium - factors the ten identical callback dispatch blocks in `0x8025AB10`.
unsafe fn scn_mdl_simple_callback(
    this: u32,
    param: u32,
    info: u32,
    exec_mask: u16,
    timing_mask: u8,
    vtbl_off: usize,
    timing_arg: u32,
) {
    let nw4r_g3d_scn_mdl_simple = Nw4rG3dScnMdlSimple::at(this as usize);
    let cb = nw4r_g3d_scn_mdl_simple.callback();
    if cb != 0
        && (nw4r_g3d_scn_mdl_simple.unk_da() & exec_mask) != 0
        && (nw4r_g3d_scn_mdl_simple.unk_d8() & timing_mask) != 0
    {
        let vtbl = read_u32(cb as usize);
        let func = RecScnMdlSimpleCallbackVtbl::at(vtbl as usize).unk_0_by_1(vtbl_off);
        platform::call5(func as usize, cb, timing_arg, this, param, info);
    }
}

/// Computes the 32-byte-aligned per-buffer slice address inside a
/// `ScnMdlSimple` matrix buffer field (`+0xF4`, `+0xF8`, or `+0xFC`).
///
/// # Original
/// Host-side helper; no binary address.
///
/// # Safety
/// `this` must be a readable `ScnMdlSimple` object.
///
/// # Confidence
/// medium - matches the `mulli`/`addi 31`/`rlwinm 0,0,26`/`mullw`/`add`
/// sequence repeated in `0x8025AB10`.
unsafe fn scn_mdl_simple_buf_slice(this: u32, field_off: usize, elem_size: u32) -> u32 {
    let nw4r_g3d_scn_mdl_simple = Nw4rG3dScnMdlSimple::at(this as usize);
    let base = Nw4rG3dScnMdlSimple::at(this as usize).unk_0_by_1(field_off);
    if base == 0 {
        return 0;
    }
    let num_mtx = nw4r_g3d_scn_mdl_simple.matrix_count() as u32;
    let cur_buf = nw4r_g3d_scn_mdl_simple.buffer_index() as u32;
    let stride = num_mtx.wrapping_mul(elem_size).wrapping_add(31) & !31;
    base.wrapping_add(cur_buf.wrapping_mul(stride))
}

// ---------------------------------------------------------------------------
// 0x8025AB10 - `nw4r::g3d::ScnMdlSimple::G3dProc`
// ---------------------------------------------------------------------------

/// Executes one `G3dProc` scene-graph task on a `ScnMdlSimple` node.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025AB10`.
/// - Address: `0x8025AB10`, extent 2192 bytes, ending at the `bclr 20,0` at
///   `0x8025B39C` (the next body starts at `0x8025B3A0`).
/// - Table: data-ref site `0x8034E8B4` (`ScnMdlSimple` vtable `G3dProc` slot).
/// - Observed: returns immediately if `1 <= task < 9` and bit `(task - 1)` of
///   `[this+0xCC]` is set; otherwise dispatches `task` across cases `1`
///   (`0x8025A520` + optional `0x80243000`), `2` (optional `0x8025EC70` with
///   pre/post callbacks), `4` (rotates `[this+0x101]` modulo `[this+0x100]`,
///   calls `0x802570E0`, then chooses `0x80250710`/`0x80250230` + `0x8022B380`
///   or `0x8024FEF0` based on `0x8022B310` and `[this+0x104] & 1`), `5`
///   (calls `info` vtable `+0x0C` with bits 29/30 of `[this+0xCC]` inverted),
///   `6`/`7` (draws OPA/XLU through `0x80252710` with pre/post callbacks), `8`
///   (updates non-null animation objects at `+0x124..=+0x134` via vtable
///   `+0x24`), `0x10001` (`this` vtable `+0x38`), and default (`0x80257A40`).
///
/// # Arguments
/// * `this` - `ScnMdlSimple` object pointer (`r3`).
/// * `task` - `G3dProc` task identifier (`r4`).
/// * `param` - task parameter word (`r5`).
/// * `info` - optional task info/context pointer (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every task branch, bitmask, buffer stride calculation, callback
/// slot and 8-argument draw/view call is literal; `ScnMdlSimple` field names
/// are inferred from the NW4R g3d layout.
pub unsafe fn dispatch_scn_mdl_simple_task_8025ab10(this: u32, task: u32, param: u32, info: u32) {
    let nw4r_g3d_scn_mdl_simple = Nw4rG3dScnMdlSimple::at(this as usize);
    if task >= 1 && task < 9 {
        let mask = 1u32 << (task - 1);
        if (mask & nw4r_g3d_scn_mdl_simple.unk_cc()) != 0 {
            return;
        }
    }

    match task {
        1 => {
            platform::call3(0x8025_A520, this, param, info);
            let anm_shp = nw4r_g3d_scn_mdl_simple.unk_128();
            if anm_shp != 0 {
                let mut mdl = GuestLocal::new(nw4r_g3d_scn_mdl_simple.unk_e8());
                platform::call2(0x8024_3000, mdl.as_mut_ptr() as u32, anm_shp);
            }
            scn_mdl_simple_callback(this, param, info, 0x01, 0x04, 0x0C, 4);
        }
        2 => {
            scn_mdl_simple_callback(this, param, info, 0x02, 0x01, 0x10, 1);
            let anm_tex_srt = nw4r_g3d_scn_mdl_simple.unk_130();
            let anm_tex_pat = nw4r_g3d_scn_mdl_simple.unk_134();
            let anm_clr = nw4r_g3d_scn_mdl_simple.unk_12c();
            if anm_tex_srt != 0 || anm_tex_pat != 0 || anm_clr != 0 {
                let mut mdl = GuestLocal::new(nw4r_g3d_scn_mdl_simple.unk_e8());
                platform::call4(
                    0x8025_EC70,
                    mdl.as_mut_ptr() as u32,
                    anm_tex_srt,
                    anm_tex_pat,
                    anm_clr,
                );
            }
            scn_mdl_simple_callback(this, param, info, 0x02, 0x04, 0x10, 4);
        }
        4 => {
            let cur = nw4r_g3d_scn_mdl_simple.buffer_index() as u32;
            let count = nw4r_g3d_scn_mdl_simple.buffer_count() as u32;
            // `divw` by a zero count leaves `0` (the dividend is positive),
            // so the remainder is the dividend itself.
            let next = cur + 1;
            let quotient = if count == 0 { 0 } else { next / count };
            nw4r_g3d_scn_mdl_simple.set_buffer_index(next.wrapping_sub(quotient.wrapping_mul(count)) as u8);

            scn_mdl_simple_callback(this, param, info, 0x04, 0x01, 0x14, 1);
            platform::call2(0x8025_70E0, this, info);
            scn_mdl_simple_callback(this, param, info, 0x04, 0x02, 0x14, 2);

            let use_dma = platform::guest_fn!(0x8022_B310, fn() -> u32)();
            if use_dma != 0 {
                if (nw4r_g3d_scn_mdl_simple.unk_104() & 1) != 0 {
                    let num_mtx = nw4r_g3d_scn_mdl_simple.matrix_count() as u32;
                    platform::call2(
                        0x801A_C4A0,
                        nw4r_g3d_scn_mdl_simple.unk_ec(),
                        num_mtx.wrapping_mul(48),
                    );
                    let view_nrm = scn_mdl_simple_buf_slice(this, 0xF8, 36);
                    let view_aux = scn_mdl_simple_buf_slice(this, 0xFC, 48);
                    let mut mdl = GuestLocal::new(nw4r_g3d_scn_mdl_simple.unk_e8());
                    let view_pos = scn_mdl_simple_buf_slice(this, 0xF4, 48);
                    let call_view = platform::guest_fn!(
                        0x8025_0710,
                        fn(u32, u32, u32, u32, u32, u32, u32, u32)
                    );
                    call_view(
                        view_pos,
                        view_nrm,
                        nw4r_g3d_scn_mdl_simple.unk_ec(),
                        nw4r_g3d_scn_mdl_simple.unk_f0(),
                        nw4r_g3d_scn_mdl_simple.matrix_count() as u32,
                        info,
                        mdl.as_mut_ptr() as u32,
                        view_aux,
                    );
                } else {
                    let view_nrm = scn_mdl_simple_buf_slice(this, 0xF8, 36);
                    let view_aux = scn_mdl_simple_buf_slice(this, 0xFC, 48);
                    let mut mdl = GuestLocal::new(nw4r_g3d_scn_mdl_simple.unk_e8());
                    let view_pos = scn_mdl_simple_buf_slice(this, 0xF4, 48);
                    let call_view = platform::guest_fn!(
                        0x8025_0230,
                        fn(u32, u32, u32, u32, u32, u32, u32, u32)
                    );
                    call_view(
                        view_pos,
                        view_nrm,
                        nw4r_g3d_scn_mdl_simple.unk_ec(),
                        nw4r_g3d_scn_mdl_simple.unk_f0(),
                        nw4r_g3d_scn_mdl_simple.matrix_count() as u32,
                        info,
                        mdl.as_mut_ptr() as u32,
                        view_aux,
                    );
                }
                platform::call0(0x8022_B380);
            } else {
                let view_nrm = scn_mdl_simple_buf_slice(this, 0xF8, 36);
                let view_aux = scn_mdl_simple_buf_slice(this, 0xFC, 48);
                let mut mdl = GuestLocal::new(nw4r_g3d_scn_mdl_simple.unk_e8());
                let view_pos = scn_mdl_simple_buf_slice(this, 0xF4, 48);
                let call_view = platform::guest_fn!(
                    0x8024_FEF0,
                    fn(u32, u32, u32, u32, u32, u32, u32, u32)
                );
                call_view(
                    view_pos,
                    view_nrm,
                    nw4r_g3d_scn_mdl_simple.unk_ec(),
                    nw4r_g3d_scn_mdl_simple.unk_f0(),
                    nw4r_g3d_scn_mdl_simple.matrix_count() as u32,
                    info,
                    mdl.as_mut_ptr() as u32,
                    view_aux,
                );
            }

            scn_mdl_simple_callback(this, param, info, 0x04, 0x04, 0x14, 4);
        }
        5 => {
            let flags = nw4r_g3d_scn_mdl_simple.unk_cc();
            let opa = u32::from((flags & 0x2000_0000) == 0);
            let xlu = u32::from((flags & 0x4000_0000) == 0);
            let vtbl = read_u32(info as usize);
            let func = read_u32(vtbl as usize + 0x0C);
            platform::call4(func as usize, info, this, opa, xlu);
        }
        6 => {
            scn_mdl_simple_callback(this, param, info, 0x10, 0x01, 0x18, 1);
            let draw_mode = if info != 0 {
                read_u32(info as usize)
            } else {
                nw4r_g3d_scn_mdl_simple.unk_118()
            };
            let view_nrm = scn_mdl_simple_buf_slice(this, 0xF8, 36);
            let view_aux = scn_mdl_simple_buf_slice(this, 0xFC, 48);
            let mut mdl = GuestLocal::new(nw4r_g3d_scn_mdl_simple.unk_e8());
            let view_pos = scn_mdl_simple_buf_slice(this, 0xF4, 48);
            let draw = platform::guest_fn!(
                0x8025_2710,
                fn(u32, u32, u32, u32, u32, u32, u32, u32)
            );
            draw(
                mdl.as_mut_ptr() as u32,
                view_pos,
                view_nrm,
                view_aux,
                nw4r_g3d_scn_mdl_simple.unk_110(),
                0,
                0,
                draw_mode,
            );
            scn_mdl_simple_callback(this, param, info, 0x10, 0x04, 0x18, 4);
        }
        7 => {
            scn_mdl_simple_callback(this, param, info, 0x20, 0x01, 0x1C, 1);
            let draw_mode = if info != 0 {
                read_u32(info as usize)
            } else {
                nw4r_g3d_scn_mdl_simple.unk_118()
            };
            let view_nrm = scn_mdl_simple_buf_slice(this, 0xF8, 36);
            let view_aux = scn_mdl_simple_buf_slice(this, 0xFC, 48);
            let mut mdl = GuestLocal::new(nw4r_g3d_scn_mdl_simple.unk_e8());
            let view_pos = scn_mdl_simple_buf_slice(this, 0xF4, 48);
            let draw = platform::guest_fn!(
                0x8025_2710,
                fn(u32, u32, u32, u32, u32, u32, u32, u32)
            );
            draw(
                mdl.as_mut_ptr() as u32,
                view_pos,
                view_nrm,
                view_aux,
                0,
                nw4r_g3d_scn_mdl_simple.unk_114(),
                0,
                draw_mode,
            );
            scn_mdl_simple_callback(this, param, info, 0x20, 0x04, 0x1C, 4);
        }
        8 => {
            for off in [0x124usize, 0x128, 0x12C, 0x130, 0x134] {
                let obj = Nw4rG3dScnMdlSimple::at(this as usize).unk_0_by_1(off);
                if obj != 0 {
                    let vtbl = read_u32(obj as usize);
                    let func = read_u32(vtbl as usize + crate::game::vslot::NW4R_G3D_ANM_OBJ_UPDATE_FRAME);
                    platform::call1(func as usize, obj);
                }
            }
        }
        0x1_0001 => {
            let vtbl = read_u32(this as usize);
            let func = read_u32(vtbl as usize + crate::game::vslot::NW4R_G3D_SCN_MDL_SIMPLE_REMOVE_ANM_OBJ);
            platform::call2(func as usize, this, info);
        }
        _ => {
            platform::call4(0x8025_7A40, this, task, param, info);
        }
    }
}

/// Empty `blr` leaf at `0x8021A5DC`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021A5DC`.
/// - Address: `0x8021A5DC`, extent `4` bytes, the single word `blr` at
///   `0x8021A5DC`; the preceding word is a terminator or zero padding.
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
pub unsafe fn noop_8021a5dc() {}

/// Appends one text run with the appender's "newline" flag set.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022F1D0`.
/// - Address: `0x8022F1D0`, extent `8` bytes, ending at the `b 0x8022FA70` at
///   `0x8022F1D4`; the previous body ends at the `bclr 20,0` at `0x8022F1C8`
///   with one zero word between, and two zero words separate this leaf from
///   the next start `0x8022F1E0` (a companion `b 0x802E15DC` thunk).
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it; it is the prologue-less start inside the unreferenced gap
///   `0x8022F1CC` of `docs/UNTABLED_POINTER_TABLES.md` (row 277 of the
///   `## Unreferenced entries` table, whose prologue-verified entry is the
///   translated `0x8022F1F0`).
/// - Observed: `li r6,1` then an unconditional tail branch to `0x8022FA70`;
///   `r3`/`r4`/`r5` are untouched, so the wrapper only supplies the fourth
///   argument, `newline = 1`.
///
/// # Arguments
/// * `object` - live `0x64`-byte text state object (`r3`).
/// * `buffer` - first byte of the encoded run (`r4`).
/// * `length` - bytes available (`r5`).
///
/// # Returns
/// The rendered width in `f1`, as `0x8022FA70` leaves it.
///
/// # Safety
/// `object` must have a valid font at `+0x60` and inner layout object at
/// `+0x48`; `buffer` must be readable for `length` bytes.
///
/// # Confidence
/// high - both instructions and the untouched argument registers are literal;
/// the role names come from the translated callee `nw4r_ut_text_writer_base_char_print_impl`.
pub unsafe fn forward_with_newline_8022f1d0(object: usize, buffer: u32, length: u32) -> f64 {
    // observed 0x8022F1D4: tail `b 0x8022FA70` with `r6 = 1`.
    #[cfg(feature = "guest-memory")]
    {
        platform::call_registers(0x8022_FA70, &[object as u32, buffer, length, 1], &[])
            .expect("guest call failed")
            .f1
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let function: extern "C" fn(u32, u32, u32, u32) -> f64 =
            core::mem::transmute(0x8022_FA70usize);
        function(object as u32, buffer, length, 1)
    }
}

/// Tail-jumps to the wide-character formatter `0x802E4390`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80231B80`.
/// - Address: `0x80231B80`, extent `4` bytes, the single `b 0x802E4390` at
///   `0x80231B80`; the preceding 8-byte leaf `0x80231B70` ends with
///   `b 0x802323E0` at `0x80231B74`, two zero words follow, then the next
///   start `0x80231B90` after three more zero words.
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it; it is the prologue-less start inside the unreferenced gap
///   `0x80231B78` of `docs/UNTABLED_POINTER_TABLES.md` (row 279, whose
///   prologue-verified entry is the translated `0x80231B90`).
/// - Observed: an unconditional tail branch only; `r3`..`r6` pass through
///   unchanged and no prologue or stack slot is used.
///
/// # Arguments
/// * `dst` - output buffer of `count` wide characters (`r3`).
/// * `count` - capacity in wide characters (`r4`).
/// * `fmt`, `args` - forwarded untouched to the format driver `0x802E3998`.
///
/// # Returns
/// The driver's character count when it fit, otherwise `-1`.
///
/// # Safety
/// `dst..dst+count` must be writable and `count > 0`; the forwarded arguments
/// must satisfy `0x802E3998`.
///
/// # Confidence
/// high - the single branch is literal and the callee is the translated
/// `vswprintf`.
pub unsafe fn forward_to_vswprintf_80231b80(dst: usize, count: u32, fmt: u32, args: u32) -> i32 {
    platform::call4(0x802E_4390, dst as u32, count, fmt, args) as i32
}

/// Returns the first record allocated on script queue A.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80235F40`.
/// - Address: `0x80235F40`, extent `8` bytes, ending at the `bclr 20,0` at
///   `0x80235F44`; the previous body ends at the `bclr 20,0` at `0x80235F30`
///   with three zero words between, and two zero words separate it from the
///   next start `0x80235F50`.
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it; it is the prologue-less start inside the unreferenced gap
///   `0x80235F34` of `docs/UNTABLED_POINTER_TABLES.md` (row 280, whose
///   prologue-verified entry is the translated `0x80235F50`).
/// - Observed: `lwz r3,-0x49EC(r13)` then return; no argument is read. That
///   is the same small-data slot the queue-A creators write when they allocate
///   their first record.
///
/// # Returns
/// The queue-A record pointer, or `0` before the queue is created.
///
/// # Safety
/// Reads only the small-data slot; callers that dereference the result need a
/// live queue-A record.
///
/// # Confidence
/// high - the load and return are literal; the slot is named by the translated
/// creator `create_console_heap_record_80235f50` and by `SCRIPT_RECORD_A` in `resource::bres`.
pub unsafe fn get_global_8042ac94_80235f40() -> u32 {
    read_u32(0x8042_F680 - 0x49EC)
}

/// Stores the first word of a `0x1C`-byte script record.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80236080`.
/// - Address: `0x80236080`, extent `8` bytes, ending at the `bclr 20,0` at
///   `0x80236084`; the previous body ends at the `bclr 20,0` at `0x80236074`
///   with two zero words between, and two zero words separate this setter from
///   the paired getter `0x80236090`.
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it; it is the prologue-less start inside the unreferenced gap
///   `0x80236078` of `docs/UNTABLED_POINTER_TABLES.md` (row 281, whose
///   prologue-verified entry is the translated `0x80236120`).
/// - Observed: `stw r4,0(r3)`. The same gap holds the rest of the record
///   accessor set: `0x80236090` (word at `+0x00`), `0x802360A0` (four bytes to
///   `+0x10`), `0x802360D0` (word at `+0x00` from `[r4+0x10]`),
///   `0x802360E0`/`0x802360F0` (`f32` at `+0x14`) and
///   `0x80236100`/`0x80236110` (byte at `+0x18`).
///
/// # Arguments
/// * `this` - writable `0x1C`-byte script record (`r3`).
/// * `value` - word stored at `+0x00`, the record's kind/tag (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a writable record of that shape.
///
/// # Confidence
/// high - a single store; the record layout is the one built by the
/// translated creator `nw4r_db_dbg_print_base_initialize`/`create_console_heap_record_80235f50`.
pub unsafe fn set_unk_0_80236080(this: usize, value: u32) {
    write_u32(this, value);
}

/// Appends one prepared message record to the first script queue.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802367D0`.
/// - Address: `0x802367D0`, extent `4` bytes, the single `b 0x80236420` at
///   `0x802367D0`; the previous body ends at the `bclr 20,0` at `0x802367C4`
///   with two zero words between, and three zero words separate it from
///   `0x802367E0`.
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it; it is the prologue-less start inside the unreferenced gap
///   `0x802367C8` of `docs/UNTABLED_POINTER_TABLES.md` (row 283, whose
///   prologue-verified entry is the translated `0x802367E0`).
/// - Observed: an unconditional tail branch to `0x80236420` with all six
///   argument registers untouched; no prologue, no stack use, no return value.
///
/// # Arguments
/// * `owner` - live queue-A owner (`r3`).
/// * `tag`, `flag`, `direction` - record header words (`r4`..`r6`).
/// * `data`, `len` - readable payload range (`r7`, `r8`).
///
/// # Returns
/// Nothing; whatever `r3` the callee leaves is passed through.
///
/// # Safety
/// As `nw4r_db_dbg_print_base_register`: `owner` must be a live queue and `data` readable for
/// `len` bytes.
///
/// # Confidence
/// high - the branch is literal and the callee is translated.
pub unsafe fn forward_debug_print_register_802367d0(
    owner: usize,
    tag: u32,
    flag: u32,
    direction: i32,
    data: usize,
    len: u32,
) {
    platform::call6(
        0x8023_6420,
        owner as u32,
        tag,
        flag,
        direction as u32,
        data as u32,
        len,
    );
}

/// Frees one block back to script heap A.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80236CC0`.
/// - Address: `0x80236CC0`, extent `12` bytes, ending at the `b 0x801D4710` at
///   `0x80236CC8`; the previous body ends at the `bclr 20,0` at `0x80236CB0`
///   with three zero words between, and one zero word separates it from the
///   queue-B record getter `0x80236CD0`.
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it; it is the prologue-less start inside the unreferenced gap
///   `0x80236CB4` of `docs/UNTABLED_POINTER_TABLES.md` (row 285, whose
///   prologue-verified entry is the translated `0x80236CE0`).
/// - Observed: `mr r4,r3` keeps the incoming block in the second argument
///   register, `lwz r3,-0x49F0(r13)` loads script heap A, then a tail
///   `b 0x801D4710(heap, block)`.
///
/// # Arguments
/// * `block` - block to return to the heap (`r3`, moved to `r4`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `block` must be a block allocated from script heap A and not already freed.
///
/// # Confidence
/// high - the argument shuffle, the small-data heap slot and the tail branch
/// are literal; the slot's role is the one `create_console_heap_record_80235f50`/`nw4r_db_dbg_print_base_initialize` give it
/// (`SCRIPT_HEAP_A` in `resource::bres`).
pub unsafe fn forward_to_memfreetoexpheap_80236cc0(block: u32) {
    let heap = read_u32(0x8042_F680 - 0x49F0);
    platform::call2(0x801D_4710, heap, block);
}

/// Stores the first word of a `0x1C`-byte queue-B script record.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80236E10`.
/// - Address: `0x80236E10`, extent `8` bytes, ending at the `bclr 20,0` at
///   `0x80236E14`; the previous body ends at the `bclr 20,0` at `0x80236E04`
///   with two zero words between, and two zero words separate this setter from
///   the paired getter `0x80236E20`.
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it; it is the prologue-less start inside the unreferenced gap
///   `0x80236E08` of `docs/UNTABLED_POINTER_TABLES.md` (row 286, whose
///   prologue-verified entry is the translated `0x80236EB0`).
/// - Observed: `stw r4,0(r3)`, the queue-B twin of `set_unk_0_80236080`. The same gap
///   holds the matching accessor set: `0x80236E20` (word at `+0x00`),
///   `0x80236E30` (four bytes to `+0x10`), `0x80236E60` (word at `+0x00`),
///   `0x80236E70`/`0x80236E80` (`f32` at `+0x14`) and
///   `0x80236E90`/`0x80236EA0` (byte at `+0x18`).
///
/// # Arguments
/// * `this` - writable `0x1C`-byte script record (`r3`).
/// * `value` - word stored at `+0x00` (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a writable record of that shape.
///
/// # Confidence
/// high - a single store, word for word the same as `set_unk_0_80236080`; the layout
/// is the queue-B record built by `nw4r_db_dbg_print_base_initialize_80236d70`.
pub unsafe fn set_unk_0_80236e10(this: usize, value: u32) {
    write_u32(this, value);
}

/// Appends one prepared message record to the second script queue.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80237560`.
/// - Address: `0x80237560`, extent `4` bytes, the single `b 0x802371B0` at
///   `0x80237560`; the previous body ends at the `bclr 20,0` at `0x80237554`
///   with two zero words between, and three zero words separate it from
///   `0x80237570`.
/// - Table: none - no data word in `main.dol` names it and no `b`/`bl`/`bc`
///   targets it; it is the prologue-less start inside the unreferenced gap
///   `0x80237558` of `docs/UNTABLED_POINTER_TABLES.md` (row 288, whose
///   prologue-verified entry is the translated `0x80237570`).
/// - Observed: an unconditional tail branch to `0x802371B0` with all six
///   argument registers untouched; the queue-B twin of `forward_debug_print_register_802367d0`.
///
/// # Arguments
/// * `owner` - live queue-B owner (`r3`).
/// * `tag`, `flag`, `direction` - record header words (`r4`..`r6`).
/// * `data`, `len` - readable payload range (`r7`, `r8`).
///
/// # Returns
/// Nothing; whatever `r3` the callee leaves is passed through.
///
/// # Safety
/// As `nw4r_db_dbg_print_base_register_802371b0`: `owner` must be a live queue and `data` readable for
/// `len` bytes.
///
/// # Confidence
/// high - the branch is literal and the callee is translated.
pub unsafe fn forward_debug_wprint_register_80237560(
    owner: usize,
    tag: u32,
    flag: u32,
    direction: i32,
    data: usize,
    len: u32,
) {
    platform::call6(
        0x8023_71B0,
        owner as u32,
        tag,
        flag,
        direction as u32,
        data as u32,
        len,
    );
}

/// Reads one byte at a stored cursor and advances the cursor by one.
///
/// # Original (untabled)
/// - Address: `0x802292e0`, extent 28 bytes, ending at `0x802292f8`; no `functions.tsv` row.
/// - Observed: `lwz r5,0x0(r3)` / `mr r6,r3` / `lwz r4,0x0(r3)` /
///   `lbz r3,0x0(r5)` / `addi r0,r4,1` / `stw r0,0x0(r6)` / `blr`.
///
/// # Arguments
/// - `cursor`: word holding the current guest address.
///
/// # Returns
/// The byte at the stored address in `r3`.
///
/// # Safety
/// The stored address must be readable; `cursor` writable.
///
/// # Confidence
/// high - the seven instructions are literal.
pub unsafe fn read_stream_byte_802292e0(cursor: usize) -> u32 {
    let at = crate::platform::read_u32(cursor) as usize;
    let value = crate::platform::read_u8(at) as u32;
    crate::platform::write_u32(cursor, at as u32 + 1);
    value
}

/// `li r3,1; blr` constant-return leaf.
///
/// # Original (untabled)
/// - Address: `0x80229d50`, extent 8 bytes, ending at `0x80229d54`; no `functions.tsv` row.
/// - Observed: `li r3,1` / `blr`.
///
/// # Returns
/// `1` in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn return_1_80229d50() -> u32 { 1 }

/// Returns the constant `265`.
///
/// # Original (untabled)
/// - Address: `0x8020CC04`, extent 8 bytes, ending at `blr` at `0x8020CC08`.
/// - Observed: `li r3,265`; `blr`.
/// # Returns
/// `265`.
/// # Confidence
/// high - single literal.
pub unsafe fn return_265_8020cc04() -> u32 {
    265
}

/// Returns the constant `32`.
///
/// # Original (untabled)
/// - Address: `0x8022B160`, extent 8 bytes, ending at `blr` at `0x8022B164`.
/// - Observed: `li r3,32`; `blr`.
/// # Returns
/// `32`.
/// # Confidence
/// high - single literal; byte-identical twin at `0x8022B170`.
pub unsafe fn return_32_8022b160() -> u32 {
    32
}

/// Returns the constant `32`.
///
/// # Original (untabled)
/// - Address: `0x8022B170`, extent 8 bytes, ending at `blr` at `0x8022B174`.
/// - Observed: `li r3,32`; `blr`.
/// # Returns
/// `32`.
/// # Confidence
/// high - single literal; byte-identical twin at `0x8022B160`.
pub unsafe fn return_32_8022b170() -> u32 {
    32
}

/// Returns the constant `1`.
///
/// # Original (untabled)
/// - Address: `0x8022B180`, extent 8 bytes, ending at `blr` at `0x8022B184`.
/// - Observed: `li r3,1`; `blr`.
/// # Returns
/// `1`.
/// # Confidence
/// high - single literal.
pub unsafe fn return_1_8022b180() -> u32 {
    1
}

/// Returns the constant `0`.
///
/// # Original (untabled)
/// - Address: `0x8022B190`, extent 8 bytes, ending at `blr` at `0x8022B194`.
/// - Observed: `li r3,0`; `blr`.
/// # Returns
/// `0`.
/// # Confidence
/// high - single literal.
pub unsafe fn return_0_8022b190() -> u32 {
    0
}

/// Loads the byte at `+0x169`.
///
/// # Original (untabled)
/// - Address: `0x8022B1A0`, extent 8 bytes, ending at `blr` at `0x8022B1A4`.
/// - Observed: `lbz r3,0x169(r3)`; `blr`.
/// # Returns
/// the byte at `+0x169`, zero-extended.
/// # Confidence
/// high - single literal load.
pub unsafe fn get_unk_169_8022b1a0(this: usize) -> u32 {
    let obj8022b1a0 = Obj8022b1a0::at(this);
    obj8022b1a0.unk_169() as u32
}

/// Loads the byte at `+0x168`.
///
/// # Original (untabled)
/// - Address: `0x8022B1B0`, extent 8 bytes, ending at `blr` at `0x8022B1B4`.
/// - Observed: `lbz r3,0x168(r3)`; `blr`.
/// # Returns
/// the byte at `+0x168`, zero-extended.
/// # Confidence
/// high - single literal load.
pub unsafe fn get_unk_168_8022b1b0(this: usize) -> u32 {
    let obj8022b1b0 = Obj8022b1b0::at(this);
    obj8022b1b0.unk_168() as u32
}

/// Returns the constant `1`.
///
/// # Original (untabled)
/// - Address: `0x8022B1C0`, extent 8 bytes, ending at `blr` at `0x8022B1C4`.
/// - Observed: `li r3,1`; `blr`.
/// # Returns
/// `1`.
/// # Confidence
/// high - single literal.
pub unsafe fn return_1_8022b1c0() -> u32 {
    1
}

/// Returns the constant `1`.
///
/// # Original (untabled)
/// - Address: `0x8022B1D0`, extent 8 bytes, ending at `blr` at `0x8022B1D4`.
/// - Observed: `li r3,1`; `blr`.
/// # Returns
/// `1`.
/// # Confidence
/// high - single literal; byte-identical to `0x8022B1C0`.
pub unsafe fn return_1_8022b1d0() -> u32 {
    1
}

/// Loads the byte at `+0x16A`.
///
/// # Original (untabled)
/// - Address: `0x8022B200`, extent 8 bytes, ending at `blr` at `0x8022B204`.
/// - Observed: `lbz r3,0x16A(r3)`; `blr`.
/// # Returns
/// the byte at `+0x16A`, zero-extended.
/// # Confidence
/// high - single literal load.
pub unsafe fn get_unk_16a_8022b200(this: usize) -> u32 {
    let obj8022b200 = Obj8022b200::at(this);
    obj8022b200.unk_16a() as u32
}

/// Returns the address of the SDA word at `r13-0x4A40`.
///
/// # Original (untabled)
/// - Address: `0x8022B210`, extent 8 bytes, ending at `blr` at `0x8022B214`.
/// - Observed: `addi r3,r13,-19008` (`0xB5C0`); `blr`.
/// # Returns
/// `r13 + 0xFFFFB5C0`, the guest address of a small global.
/// # Confidence
/// high - single literal address computation; `sda` is the incoming `r3`,
///   which the original never reads (`r13` is the fixed base `0x8042F680`).
pub unsafe fn get_addr_ffffb5c0_8022b210(sda: u32) -> u32 {
    // `addi r3, r13, -0x4A40`: the incoming `r3` is ignored; `r13` is the
    // fixed small-data base `0x8042F680`.
    let _ = sda;
    0x8042_F680u32.wrapping_sub(0x4A40)
}

/// Returns the constant `0`.
///
/// # Original (untabled)
/// - Address: `0x80242BA0`, extent 8 bytes, ending at `blr` at `0x80242BA4`.
/// - Observed: `li r3,0`; `blr`.
/// # Returns
/// `0`.
/// # Confidence
/// high - single literal.
pub unsafe fn return_0_80242ba0() -> u32 {
    0
}

/// Switches on the kind word in `r4` and stores a state/handle word at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x80242BB0`, extent 60 bytes, ending at `blr` at `0x80242BEC`.
/// - Observed: `cmpli cr0,4,r4,8` tail-calls `0x80249C60` with `r4=2,r5=1`;
///   otherwise `addis r0,r4,0xffff` and `r0==3` stores `0` at `+0x4`, `r0==2`
///   stores `r6` there, anything else falls through to the `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// medium - the compare chain and stores are literal; the meaning
///   of the kind values and of `r6` is inferred.
pub unsafe fn set_word4_by_kind_80242bb0(this: usize, kind: u32, _flag: u32, value: u32) {
    let nw4r_g3d_anm_obj = Nw4rG3dAnmObj::at(this);
    let key = kind.wrapping_add(0xFFFF_0000);
    if kind == 8 {
        platform::call3(0x8024_9C60, this as u32, 2, 1);
    } else if key == 3 {
        nw4r_g3d_anm_obj.set_unk_4(0);
    } else if key == 2 {
        nw4r_g3d_anm_obj.set_unk_4(value);
    }
}

/// Sets or clears bits `0x60` of the flags word at `+0xCC`.
///
/// # Original (untabled)
/// - Address: `0x80257870`, extent 60 bytes, ending at `blr` at `0x802578AC`.
/// - Observed: `addis r0,r4,0xffff` selects on `r0==1`; either `ori` sets `0x60`
///   (when `r5!=0`) or `rlwinm ...,0,27,24` clears it; otherwise tail-jumps
///   `0x80257270`.
/// # Returns
/// `1` on the handled path, else the tail call's `r3`.
/// # Confidence
/// medium - the mask update is literal; the meaning of the kind
///   selector and of the flag pair is inferred.
pub unsafe fn set_flag_bits_80257870(this: usize, kind: u32, on: u32) -> u32 {
    let obj80257870 = Obj80257870::at(this);
    if kind.wrapping_add(0xFFFF_0000) == 1 {
        let flags = obj80257870.unk_cc();
        if on != 0 {
            obj80257870.set_unk_cc(flags | 0x60);
        } else {
            obj80257870.set_unk_cc(flags & !0x60);
        }
        1
    } else {
        platform::call3(0x8025_7270, this as u32, kind, on)
    }
}

/// Reports whether any of the `0x60` flag bits at `+0xCC` is set.
///
/// # Original (untabled)
/// - Address: `0x802578B0`, extent 64 bytes, ending at `blr` at `0x802578F0`.
/// - Observed: `r5==0` returns `0`; `addis r0,r4,0xffff` and `r0!=1` tail-jumps
///   `0x80257410`; else `rlwinm ...,0,25,26` masks `0x60`, `neg`/`or`/`rlwinm`
///   normalise it to `0`/`1` and store it through `r5`.
/// # Returns
/// `1` on the handled path, `0` for a null out-pointer.
/// # Confidence
/// medium - the bit test is literal; the selector meaning is inferred.
pub unsafe fn test_flag_bits_802578b0(this: usize, kind: u32, out: usize) -> u32 {
    let obj802578b0 = Obj802578b0::at(this);
    if out == 0 {
        return 0;
    }
    if kind.wrapping_add(0xFFFF_0000) != 1 {
        return platform::call3(0x8025_7410, this as u32, kind, out as u32);
    }
    let bits = obj802578b0.unk_cc() & 0x60;
    write_u32(out, (bits | bits.wrapping_neg()) >> 31);
    1
}

/// Returns the constant `267`.
///
/// # Original (untabled)
/// - Address `0x8020CBF4`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8020CBF8`; the preceding word is `bclr 20,0` and the next body
///   (`0x8020CBFC`, also listed here) follows with no gap.
/// - Observed: `li r3,267`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `267`, probably an input-channel code.
///
/// # Confidence
/// high - constant return; the meaning of the code is not recovered.
pub unsafe fn return_267_8020cbf4() -> u32 {
    267
}

/// Returns the constant `259`.
///
/// # Original (untabled)
/// - Address `0x8020CBFC`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8020CC00`; the preceding word is `bclr 20,0`.
/// - Observed: `li r3,259`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `259`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_259_8020cbfc() -> u32 {
    259
}

/// Returns the constant `268`.
///
/// # Original (untabled)
/// - Address `0x8020CC0C`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8020CC10`; the preceding word `0x8020CC08` is `bclr 20,0` (the entry
///   at `0x8020CC04` is skipped only because it is not in this set).
/// - Observed: `li r3,268`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `268`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_268_8020cc0c() -> u32 {
    268
}

/// Returns the constant `269`.
///
/// # Original (untabled)
/// - Address `0x8020CC14`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8020CC18`; the preceding word is `bclr 20,0`.
/// - Observed: `li r3,269`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `269`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_269_8020cc14() -> u32 {
    269
}

/// Returns the constant `277`.
///
/// # Original (untabled)
/// - Address `0x8020CC1C`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8020CC20`; the preceding word is `bclr 20,0`.
/// - Observed: `li r3,277`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `277`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_277_8020cc1c() -> u32 {
    277
}

/// Returns the constant `276`.
///
/// # Original (untabled)
/// - Address `0x8020CC24`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8020CC28`; the preceding word is `bclr 20,0`, and the next start
///   `0x8020CC2C` is the already translated `btsnd_hcic_inquiry`.
/// - Observed: `li r3,276`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `276`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_276_8020cc24() -> u32 {
    276
}

/// Decodes one `u16` value from the byte stream cursor at `reader + 0`.
///
/// # Original (untabled)
/// - Address `0x80229240`, extent `0x74` bytes, ending at `bclr 20,0` at
///   `0x802292B4`; the preceding word `0x8022923C` is zero and two zero words
///   follow at `0x802292B8`.
/// - Observed: `r7 = *[r3]`, `r6 = byte[r7]`; if `r6 & 0x80 == 0` the cursor
///   advances one and `r6` is returned; else if `(r6 & 0xE0) == 0xC0` the
///   cursor advances two and the value is `((r6 & 0x1F) << 6) | (b1 & 0x3F)`;
///   otherwise the cursor advances three and the value is
///   `((r6 & 0x1F) << 12) | ((b1 & 0x3F) << 6) | (b2 & 0x3F)`, masked to
///   `0xFFFF`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The decoded value; the stream cursor at `reader + 0` is advanced by the
/// number of bytes consumed.
///
/// # Safety
/// `reader` must be readable and writable for four bytes, and the cursor must
/// point at a readable leader byte plus up to two continuation bytes.
///
/// # Confidence
/// high - the mask tests and the three arms are literal; the encoding is the
/// familiar UTF-8 shape with a 16-bit result, not a verified text decoder.
pub unsafe fn decode_utf8_char_80229240(reader: usize) -> u32 {
    let cursor = platform::read_u32(reader) as usize;
    let cursor_view = Obj80229240::at(cursor);
    let first = cursor_view.unk_0() as u32;
    if first & 0x80 == 0 {
        platform::write_u32(reader, cursor as u32 + 1);
        return first;
    }
    if first & 0xE0 == 0xC0 {
        let second = cursor_view.unk_1() as u32;
        platform::write_u32(reader, platform::read_u32(reader) + 2);
        return ((first & 0x1F) << 6) | (second & 0x3F);
    }
    let second = cursor_view.unk_1() as u32;
    let third = cursor_view.unk_2() as u32;
    platform::write_u32(reader, platform::read_u32(reader) + 3);
    (((first & 0x1F) << 12) | ((second & 0x3F) << 6) | (third & 0x3F)) & 0xFFFF
}

/// Reads one big-endian `u16` and advances the cursor by two.
///
/// # Original (untabled)
/// - Address `0x802292C0`, extent `0x18` bytes, ending at `bclr 20,0` at
///   `0x802292D8`; the preceding word `0x802292BC` is zero.
/// - Observed: `r5 = *[r3]`, `r4 = *[r3]`, `lhz r3,0(r5)`,
///   `stw (r4+2),0(r6)` with `r6 = r3`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The halfword at the old cursor.
///
/// # Safety
/// The cursor must be readable for two bytes and `reader` writable.
///
/// # Confidence
/// high - five literal instructions.
pub unsafe fn read_u16_advance_802292c0(reader: usize) -> u32 {
    let cursor = platform::read_u32(reader) as usize;
    let value = platform::read_u16(cursor) as u32;
    platform::write_u32(reader, platform::read_u32(reader) + 2);
    value
}

/// Reads one shift-JIS style character and advances the cursor.
///
/// # Original (untabled)
/// - Address `0x80229300`, extent `0x5C` bytes, ending at `bclr 20,0` at
///   `0x8022935C`; the preceding word `0x802292FC` is zero.
/// - Observed: a lead-byte test `0x81 <= b < 0xA0 || b >= 0xE0`; when set the
///   result is `(b << 8) | b1` and the cursor advances two, otherwise the
///   result is `b` and the cursor advances one.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The decoded code unit.
///
/// # Safety
/// The cursor must be readable for two bytes and `reader` writable.
///
/// # Confidence
/// high - the three comparisons and both arms are literal.
pub unsafe fn decode_sjis_char_80229300(reader: usize) -> u32 {
    let cursor = platform::read_u32(reader) as usize;
    let cursor_view = Obj80229300::at(cursor);
    let first = cursor_view.unk_0() as u32;
    let lead = (0x81..0xA0).contains(&first) || first >= 0xE0;
    if !lead {
        platform::write_u32(reader, platform::read_u32(reader) + 1);
        return first;
    }
    let second = cursor_view.unk_1() as u32;
    platform::write_u32(reader, platform::read_u32(reader) + 2);
    (first << 8) | second
}

/// Returns `0`.
///
/// # Original (untabled)
/// - Address `0x80229CF0`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x80229CF4`; the preceding word `0x80229CEC` is zero and two zero words
///   follow.
/// - Observed: `li r3,0`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row; it sits between the translated
///   `return_0_80229ce0` and `return_1_80229d00`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_0_80229cf0() -> u32 {
    0
}

/// Returns `1`.
///
/// # Original (untabled)
/// - Address `0x80229D00`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x80229D04`; the preceding word `0x80229CFC` is zero.
/// - Observed: `li r3,1`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_1_80229d00() -> u32 {
    1
}

/// Returns `1`; second `true` predicate of the run.
///
/// # Original (untabled)
/// - Address `0x80229D10`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x80229D14`; the preceding word `0x80229D0C` is zero.
/// - Observed: `li r3,1`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_1_80229d10() -> u32 {
    1
}

/// Returns `1`; third `true` predicate of the run.
///
/// # Original (untabled)
/// - Address `0x80229D20`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x80229D24`; the preceding word `0x80229D1C` is zero, and the next start
///   `0x80229D30` is already translated.
/// - Observed: `li r3,1`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_1_80229d20() -> u32 {
    1
}

/// Returns the SDA address `0x8042AC18` (`r13 - 19048`).
///
/// # Original (untabled)
/// - Address `0x80229EB0`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x80229EB4`; the preceding word `0x80229EAC` is zero.
/// - Observed: `addi r3,r13,-19048`; `bclr 20,0`, with `r13 = 0x8042F680`.
/// - Ghidra: none - no `functions.tsv` row; the neighbouring translated body
///   stores `r13-19056` into this slot at boot.
///
/// # Returns
/// The address of the SDA word, not its value.
///
/// # Safety
/// The returned address aliases mutable static storage.
///
/// # Confidence
/// high - the `r13` base is documented for this module.
pub unsafe fn return_data_8042ac18_80229eb0() -> usize {
    0x8042_AC18
}

/// Returns the word at `this + 0x14`.
///
/// # Original (untabled)
/// - Address `0x8022B1E0`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8022B1E4`; the preceding word `0x8022B1DC` is zero.
/// - Observed: `lwz r3,0x14(r3)`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The field word.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_unk_14_8022b1e0(this: usize) -> u32 {
    let obj8022b1e0 = Obj8022b1e0::at(this);
    obj8022b1e0.unk_14()
}

/// Returns the word at `this + 0x18`.
///
/// # Original (untabled)
/// - Address `0x8022B1F0`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8022B1F4`; the preceding word `0x8022B1EC` is zero.
/// - Observed: `lwz r3,0x18(r3)`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The field word.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_unk_18_8022b1f0(this: usize) -> u32 {
    let obj8022b1f0 = Obj8022b1f0::at(this);
    obj8022b1f0.unk_18()
}

/// Returns the single-precision field at `this + 0x18`.
///
/// # Original (untabled)
/// - Address `0x80242DF0`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x80242DF4`; the preceding word `0x80242DEC` is zero.
/// - Observed: `lfs f1,0x18(r3)`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `f1`, the field value.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_unk_18_80242df0(this: usize) -> f32 {
    let obj80242df0 = Obj80242df0::at(this);
    obj80242df0.unk_18()
}

/// Writes the single-precision field at `this + 0x1C`.
///
/// # Original (untabled)
/// - Address `0x80242E00`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x80242E04`; the preceding word `0x80242DFC` is zero.
/// - Observed: `stfs f1,0x1c(r3)`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this + 0x1C` must be writable.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn set_unk_1c_80242e00(this: usize, value: f32) {
    let obj80242e00 = Obj80242e00::at(this);
    obj80242e00.set_unk_1c(value);
}

/// Returns the single-precision field at `this + 0x1C`.
///
/// # Original (untabled)
/// - Address `0x80242E10`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x80242E14`; the preceding word `0x80242E0C` is zero, and the next start
///   `0x80242E20` is already translated.
/// - Observed: `lfs f1,0x1c(r3)`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `f1`, the field value.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_unk_1c_80242e10(this: usize) -> f32 {
    let obj80242e10 = Obj80242e10::at(this);
    obj80242e10.unk_1c()
}

/// Returns `1` for a "hidden" table slot, otherwise tail-dispatches it.
///
/// # Original (untabled)
/// - Address `0x80242FC0`, extent `0x30` bytes, ending at the tail
///   `b 0x8023F250` at `0x80242FEC`; the preceding word `0x80242FBC` is zero
///   and the next start `0x80242FF0` is an empty leaf.
/// - Observed: the table word is `u16[*(this+0x14) + index*2]`; when either
///   bit `0x4000` or bit `0x8000` is set the function returns `1`, otherwise
///   it sets `f1 = *(this+0x18)` and tail-branches to `0x8023F250` with
///   `r3 = this + 0x2C`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `1` when the slot is hidden or unselectable; otherwise whatever
/// `0x8023F250` returns.
///
/// # Safety
/// `this + 0x14` must hold a table base readable through `index*2 + 2`, and
/// `0x8023F250` must accept the `(this+0x2C, f1)` pair.
///
/// # Confidence
/// high - the mask tests, the float load and the tail branch are literal.
pub unsafe fn dispatch_visible_slot_80242fc0(this: usize, index: u32) -> u32 {
    let obj80242fc0 = Obj80242fc0::at(this);
    let table = obj80242fc0.unk_14() as usize;
    let slot = Obj80242fc0Table::at(table).unk_0_by_2(index as usize) as u32;
    if slot & 0x4000 == 0 && slot & 0x8000 == 0 {
        let value = obj80242fc0.unk_18();
        // observed 0x80242FEC: tail `b 0x8023F250` with `r3 = this + 0x2C`.
        #[cfg(feature = "guest-memory")]
        {
            return platform::call_registers(
                0x8023_F250,
                &[this as u32 + 0x2C, slot],
                &[value as f64],
            )
            .expect("guest call failed")
            .r3;
        }
        #[cfg(not(feature = "guest-memory"))]
        {
            let function: extern "C" fn(u32, u32, f64) -> u32 =
                core::mem::transmute(0x8023_F250usize);
            return function(this as u32 + 0x2C, slot, value as f64);
        }
    }
    1
}

/// Returns `1` when the object's vtable is one of four related tables.
///
/// # Original (untabled)
/// - Address `0x80243150`, extent `0x64` bytes, ending at `bclr 20,0` at
///   `0x802431B4`; the preceding word `0x8024314C` is zero.
/// - Observed: three `cmpl` equality tests against `0x80308540`,
///   `0x80308530` and `0x80308700`, each returning `1` on a hit, then
///   `subf`/`cntlzw`/`rlwinm` for the `0x803086F0` test.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `1` when `*[class]` is any of `0x80308540`, `0x80308530`, `0x80308700`,
/// `0x803086F0`; otherwise `0`.
///
/// # Safety
/// `class` must be readable for four bytes.
///
/// # Confidence
/// high - the four constants and the `cntlzw >> 5` idiom are literal.
pub unsafe fn is_one_of_four_type_records_80243150(_this: usize, class: usize) -> u32 {
    let vtable = platform::read_u32(class);
    (vtable == 0x802F_8540
        || vtable == 0x802F_8530
        || vtable == 0x802F_8700
        || vtable == 0x802F_86F0) as u32
}

/// Returns `1` when the object's vtable is one of three related tables.
///
/// # Original (untabled)
/// - Address `0x802431C0`, extent `0x4C` bytes, ending at `bclr 20,0` at
///   `0x8024320C`; the preceding word `0x802431BC` is zero.
/// - Observed: `cmpl` tests against `0x80308530` and `0x80308700`, then the
///   `subf`/`cntlzw` test against `0x803086F0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `1` when `*[class]` is `0x80308530`, `0x80308700` or `0x803086F0`;
/// otherwise `0`.
///
/// # Safety
/// `class` must be readable for four bytes.
///
/// # Confidence
/// high - the three constants are literal.
pub unsafe fn is_vtable_one_of_three_802431c0(_this: usize, class: usize) -> u32 {
    let vtable = platform::read_u32(class);
    (vtable == 0x802F_8530 || vtable == 0x802F_8700 || vtable == 0x802F_86F0) as u32
}

/// Returns the vtable word `0x80308540`.
///
/// # Original (untabled)
/// - Address `0x80243240`, extent `12` bytes, ending at `bclr 20,0` at
///   `0x80243248`; the preceding word `0x8024323C` is `bclr 20,0`.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-31424`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0x80308540`.
///
/// # Confidence
/// high - literal address materialisation.
pub unsafe fn return_data_802f8540_80243240() -> u32 {
    0x802F_8540
}

/// Returns the vtable word `0x80308530`.
///
/// # Original (untabled)
/// - Address `0x802432D0`, extent `12` bytes, ending at `bclr 20,0` at
///   `0x802432D8`; the preceding word `0x802432CC` is `bclr 20,0`.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-31440`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0x80308530`.
///
/// # Confidence
/// high - literal address materialisation.
pub unsafe fn return_data_802f8530_802432d0() -> u32 {
    0x802F_8530
}

/// Returns the vtable word `0x80308570`.
///
/// # Original (untabled)
/// - Address `0x80244A60`, extent `12` bytes, ending at `bclr 20,0` at
///   `0x80244A68`; the preceding word `0x80244A5C` is `bclr 20,0`.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-31376`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0x80308570`.
///
/// # Confidence
/// high - literal address materialisation.
pub unsafe fn return_data_802f8570_80244a60() -> u32 {
    0x802F_8570
}

/// Returns the vtable word `0x80308558`.
///
/// # Original (untabled)
/// - Address `0x80244AA0`, extent `12` bytes, ending at `bclr 20,0` at
///   `0x80244AA8`; the preceding word `0x80244A9C` is `bclr 20,0`.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-31400`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0x80308558`.
///
/// # Confidence
/// high - literal address materialisation.
pub unsafe fn return_data_802f8558_80244aa0() -> u32 {
    0x802F_8558
}

/// Returns the vtable word `0x803085D8`.
///
/// # Original (untabled)
/// - Address `0x80246060`, extent `12` bytes, ending at `bclr 20,0` at
///   `0x80246068`; the preceding word `0x8024605C` is `bclr 20,0`.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-31272`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0x803085D8`.
///
/// # Confidence
/// high - literal address materialisation.
pub unsafe fn return_data_802f85d8_80246060() -> u32 {
    0x802F_85D8
}

/// Returns the vtable word `0x803085C0`.
///
/// # Original (untabled)
/// - Address `0x802460A0`, extent `12` bytes, ending at `bclr 20,0` at
///   `0x802460A8`; the preceding word `0x8024609C` is `bclr 20,0`.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-31296`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0x803085C0`.
///
/// # Confidence
/// high - literal address materialisation.
pub unsafe fn return_data_802f85c0_802460a0() -> u32 {
    0x802F_85C0
}

/// Returns `1` when the object's vtable is one of three related tables.
///
/// # Original (untabled)
/// - Address `0x80247400`, extent `0x4C` bytes, ending at `bclr 20,0` at
///   `0x8024744C`; the preceding word `0x802473FC` is zero.
/// - Observed: `cmpl` tests against `0x80308628` and `0x80308700`, then the
///   `subf`/`cntlzw` test against `0x803086F0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `1` when `*[class]` is `0x80308628`, `0x80308700` or `0x803086F0`;
/// otherwise `0`.
///
/// # Safety
/// `class` must be readable for four bytes.
///
/// # Confidence
/// high - the three constants are literal.
pub unsafe fn is_vtable_one_of_three_80247400(_this: usize, class: usize) -> u32 {
    let vtable = platform::read_u32(class);
    (vtable == 0x802F_8628 || vtable == 0x802F_8700 || vtable == 0x802F_86F0) as u32
}

/// Returns the vtable word `0x80308640`.
///
/// # Original (untabled)
/// - Address `0x802476B0`, extent `12` bytes, ending at `bclr 20,0` at
///   `0x802476B8`; the preceding word `0x802476AC` is `bclr 20,0`.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-31168`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0x80308640`.
///
/// # Confidence
/// high - literal address materialisation.
pub unsafe fn return_data_802f8640_802476b0() -> u32 {
    0x802F_8640
}

/// Returns the vtable word `0x80308628`.
///
/// # Original (untabled)
/// - Address `0x802476F0`, extent `12` bytes, ending at `bclr 20,0` at
///   `0x802476F8`; the preceding word `0x802476EC` is `bclr 20,0`.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-31192`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0x80308628`.
///
/// # Confidence
/// high - literal address materialisation.
pub unsafe fn return_data_802f8628_802476f0() -> u32 {
    0x802F_8628
}

/// Returns the vtable word `0x803086A0`.
///
/// # Original (untabled)
/// - Address `0x802496D0`, extent `12` bytes, ending at `bclr 20,0` at
///   `0x802496D8`; the preceding word `0x802496CC` is `bclr 20,0`.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-31072`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0x803086A0`.
///
/// # Confidence
/// high - literal address materialisation.
pub unsafe fn return_data_802f86a0_802496d0() -> u32 {
    0x802F_86A0
}

/// Returns the vtable word `0x80308690`.
///
/// # Original (untabled)
/// - Address `0x80249710`, extent `12` bytes, ending at `bclr 20,0` at
///   `0x80249718`; the preceding word `0x8024970C` is `bclr 20,0`.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-31088`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0x80308690`.
///
/// # Confidence
/// high - literal address materialisation.
pub unsafe fn return_data_802f8690_80249710() -> u32 {
    0x802F_8690
}

/// Returns the shared base vtable word `0x803086F0`.
///
/// # Original (untabled)
/// - Address `0x80249BD0`, extent `12` bytes, ending at `bclr 20,0` at
///   `0x80249BD8`; the preceding word `0x80249BCC` is `bclr 20,0`.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-30992`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0x803086F0`.
///
/// # Confidence
/// high - literal address materialisation.
pub unsafe fn return_data_802f86f0_80249bd0() -> u32 {
    0x802F_86F0
}

/// Copies three flag-gated blocks of twelve words from `source` to `dest`.
///
/// # Original (untabled)
/// - Address `0x8024D900`, extent `0x16C` bytes, ending at `bclr 20,0` at
///   `0x8024DA68`; the preceding word `0x8024D8FC` is `bclr 20,0`.
/// - Observed: for the byte flag at `source+4` copy the twelve words
///   `source+0x08..0x34` to `dest+0x04..0x30` and set bit 0 of `*[dest]`;
///   for `source+5` copy `source+0x38..0x64` to `dest+0x34..0x60` and set
///   bit 1; for `source+6` copy `source+0x68..0x94` to `dest+0x64..0x90`
///   and set bit 2, returning immediately through `beqlr` when that third
///   flag is zero.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// Nothing; `dest+0` accumulates the block-membership bits.
///
/// # Safety
/// `source` must be readable through `+0x98` and `dest` writable through
/// `+0x94`.
///
/// # Confidence
/// high - the three flags, the `+4` destination shift and the twelve-word
/// strides are literal; the record layout is not otherwise interpreted.
pub unsafe fn copy_flagged_word_blocks_8024d900(source: usize, dest: usize) {
    let source_view = Obj8024d900::at(source);
    if source_view.unk_4() != 0 {
        let mut block = 0;
        while block < 12 {
            Obj8024d900Dest::at(dest).set_unk_4_by_4(block, Obj8024d900::at(source).unk_8_by_4(block));
            block += 1;
        }
        let flags = platform::read_u32(dest) | 1;
        platform::write_u32(dest, flags);
    }
    if source_view.unk_5() != 0 {
        let mut block = 0;
        while block < 12 {
            Obj8024d900Dest::at(dest).set_unk_34_by_4(block, Obj8024d900::at(source).unk_38_by_4(block));
            block += 1;
        }
        let flags = platform::read_u32(dest) | 2;
        platform::write_u32(dest, flags);
    }
    if source_view.unk_6() == 0 {
        // observed 0x8024D9F8: `bclr 12,2` (beqlr).
        return;
    }
    let mut block = 0;
    while block < 12 {
        Obj8024d900Dest::at(dest).set_unk_64_by_4(block, Obj8024d900::at(source).unk_68_by_4(block));
        block += 1;
    }
    let flags = platform::read_u32(dest) | 4;
    platform::write_u32(dest, flags);
}

/// Tail-dispatches unless bit `index - 1` is set in the object's `+0xCC` mask.
///
/// # Original (untabled)
/// - Address `0x80257F80`, extent `0x38` bytes, ending at `bclr 20,0` at
///   `0x80257FB8`; the word before it is the tail `b 0x80257FC0`, and the
///   preceding word `0x80257F7C` is zero.
/// - Observed: `flag = 0`; when `index < 9` (unsigned) `flag` is
///   `1 << (index-1)` masked against `*[this+0xCC] != 0`; then `bnelr`
///   returns while `flag != 0`, otherwise the function tail-branches to the
///   already translated `0x80257FC0` with `r3..r6` untouched.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// Nothing when the bit is set; otherwise whatever `0x80257FC0` returns.
///
/// # Safety
/// `this + 0xCC` must be readable and `0x80257FC0` must accept the same
/// argument registers.
///
/// # Confidence
/// high - the `slw`/`and` test, the `bnelr` and the tail branch are literal.
pub unsafe fn skip_masked_task_80257f80(this: usize, index: u32, a: u32, b: u32) {
    let nw4r_g3d_scn_group = Nw4rG3dScnGroup::at(this);
    let mut flag = 0u32;
    if index < 9 {
        let bit = 1u32.wrapping_shl(index.wrapping_sub(1));
        if nw4r_g3d_scn_group.unk_cc() & bit != 0 {
            flag = 1;
        }
    }
    if flag != 0 {
        return;
    }
    platform::call4(0x8025_7FC0, this as u32, index, a, b);
}

/// Returns `1` when the object's vtable is `0x80308F98` or `0x803086F0`.
///
/// # Original (untabled)
/// - Address `0x80258840`, extent `0x34` bytes, ending at `bclr 20,0` at
///   `0x80258874`; the preceding word `0x8025883C` is zero.
/// - Observed: `cmpl` against `0x80308F98` returning `1`, then
///   `subf`/`cntlzw` against `0x803086F0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `1` on either match, otherwise `0`.
///
/// # Safety
/// `class` must be readable for four bytes.
///
/// # Confidence
/// high - both constants are literal.
pub unsafe fn is_vtable_one_of_two_80258840(_this: usize, class: usize) -> u32 {
    let vtable = platform::read_u32(class);
    (vtable == 0x802F_8F98 || vtable == 0x802F_86F0) as u32
}

/// Returns `1` when the object's vtable is one of three related tables.
///
/// # Original (untabled)
/// - Address `0x80258880`, extent `0x4C` bytes, ending at `bclr 20,0` at
///   `0x802588CC`; the preceding word `0x8025887C` is zero.
/// - Observed: `cmpl` tests against `0x80308FA8` and `0x80308F98`, then the
///   `subf`/`cntlzw` test against `0x803086F0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `1` on any of the three matches, otherwise `0`.
///
/// # Safety
/// `class` must be readable for four bytes.
///
/// # Confidence
/// high - the three constants are literal.
pub unsafe fn is_vtable_one_of_three_80258880(_this: usize, class: usize) -> u32 {
    let vtable = platform::read_u32(class);
    (vtable == 0x802F_8FA8 || vtable == 0x802F_8F98 || vtable == 0x802F_86F0) as u32
}

/// Returns the vtable word `0x80308FA8`.
///
/// # Original (untabled)
/// - Address `0x80258900`, extent `12` bytes, ending at `bclr 20,0` at
///   `0x80258908`; the preceding word `0x802588FC` is `bclr 20,0`, and the
///   next start `0x80258910` is already translated.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-28760`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0x80308FA8`.
///
/// # Confidence
/// high - literal address materialisation.
pub unsafe fn return_data_802f8fa8_80258900() -> u32 {
    0x802F_8FA8
}

/// Returns `0`.
///
/// # Original (untabled)
/// - Address `0x8025A270`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8025A274`; the preceding word `0x8025A26C` is zero.
/// - Observed: `li r3,0`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_0_8025a270() -> u32 {
    0
}

/// Clears the two cursor words at `this + 0x10` and `this + 0x14`.
///
/// # Original (untabled)
/// - Address `0x8025A280`, extent `16` bytes, ending at `bclr 20,0` at
///   `0x8025A28C`; the preceding word `0x8025A27C` is zero, and the next start
///   `0x8025A290` is already translated.
/// - Observed: `li r0,0`; `stw r0,0x14(r3)`; `stw r0,0x10(r3)`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be writable through `+0x14`.
///
/// # Confidence
/// high - three literal instructions.
pub unsafe fn clear_cursor_words_8025a280(this: usize) {
    let obj8025a280 = Obj8025a280::at(this);
    obj8025a280.set_unk_14(0);
    obj8025a280.set_unk_10(0);
}

/// Stores bit 8 of `this+0xCC` into `out`, or tail-dispatches one kind.
///
/// # Original (untabled)
/// - Address `0x8025B3E0`, extent `0x38` bytes, ending at `bclr 20,0` at
///   `0x8025B414`; the preceding word `0x8025B3DC` is `bclr 20,0`.
/// - Observed: `0` when `out == 0`; when `kind + 0xFFFE0000 != 1` the body is
///   the tail `b 0x802578B0` with the arguments untouched; otherwise
///   `*[out] = (*[this+0xCC] >> 8) & 1` and the function returns `1`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0` without `out`, `1` after the store, or the guest result of
/// `0x802578B0`.
///
/// # Safety
/// `out` must be writable and `this+0xCC` readable.
///
/// # Confidence
/// high - the `addis`/`cmpli` kind test and the `rlwinm` bit extraction are
/// literal.
pub unsafe fn read_flag_bit8_8025b3e0(this: usize, kind: u32, out: u32) -> u32 {
    let obj8025b3e0 = Obj8025b3e0::at(this);
    if out == 0 {
        return 0;
    }
    if kind.wrapping_add(0xFFFE_0000) != 1 {
        return platform::call3(0x8025_78B0, this as u32, kind, out);
    }
    platform::write_u32(out as usize, (obj8025b3e0.unk_cc() >> 8) & 1);
    1
}

/// Returns `1` when the object's vtable is one of four related tables.
///
/// # Original (untabled)
/// - Address `0x8025C370`, extent `0x64` bytes, ending at `bclr 20,0` at
///   `0x8025C3D4`; the preceding word `0x8025C36C` is `bclr 20,0`.
/// - Observed: `cmpl` tests against `0x80308FD8`, `0x80308FA8` and
///   `0x80308F98`, then the `subf`/`cntlzw` test against `0x803086F0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `1` on any of the four matches, otherwise `0`.
///
/// # Safety
/// `class` must be readable for four bytes.
///
/// # Confidence
/// high - the four constants are literal.
pub unsafe fn is_one_of_four_type_records_8025c370(_this: usize, class: usize) -> u32 {
    let vtable = platform::read_u32(class);
    (vtable == 0x802F_8FD8
        || vtable == 0x802F_8FA8
        || vtable == 0x802F_8F98
        || vtable == 0x802F_86F0) as u32
}

/// Returns the vtable word `0x80308FD8`.
///
/// # Original (untabled)
/// - Address `0x8025C410`, extent `12` bytes, ending at `bclr 20,0` at
///   `0x8025C418`; the preceding word `0x8025C40C` is `bclr 20,0`.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-28712`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0x80308FD8`.
///
/// # Confidence
/// high - literal address materialisation.
pub unsafe fn return_data_802f8fd8_8025c410() -> u32 {
    0x802F_8FD8
}

/// Returns `1` when the object's vtable is one of four related tables.
///
/// # Original (untabled)
/// - Address `0x8025F1C0`, extent `0x64` bytes, ending at `bclr 20,0` at
///   `0x8025F224`; the preceding word `0x8025F1BC` is `bclr 20,0`.
/// - Observed: `cmpl` tests against `0x80309018`, `0x80308FA8` and
///   `0x80308F98`, then the `subf`/`cntlzw` test against `0x803086F0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `1` on any of the four matches, otherwise `0`.
///
/// # Safety
/// `class` must be readable for four bytes.
///
/// # Confidence
/// high - the four constants are literal.
pub unsafe fn is_one_of_four_type_records_8025f1c0(_this: usize, class: usize) -> u32 {
    let vtable = platform::read_u32(class);
    (vtable == 0x802F_9018
        || vtable == 0x802F_8FA8
        || vtable == 0x802F_8F98
        || vtable == 0x802F_86F0) as u32
}

/// Returns the vtable word `0x80309018`.
///
/// # Original (untabled)
/// - Address `0x8025F260`, extent `12` bytes, ending at `bclr 20,0` at
///   `0x8025F268`; the preceding word `0x8025F25C` is `bclr 20,0`, and the
///   next start `0x8025F270` is already translated.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-28648`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0x80309018`.
///
/// # Confidence
/// high - literal address materialisation.
pub unsafe fn return_data_802f9018_8025f260() -> u32 {
    0x802F_9018
}

/// Returns the constant `0`.
///
/// # Original (untabled)
/// - Address: `0x80242B90`, extent `8` bytes, ending at the `bclr 20,0` at `0x80242B94`;
///   the following two words are zero padding and the data word at `0x8034E1DC` points here.
/// - Observed: `li r3,0`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn return_0_80242b90() -> u32 {
    0
}


/// Returns constant `0`.
///
/// # Original (untabled)
/// - Address: `0x8020CBEC`, extent 8 bytes, ending at the `blr` at
///   `0x8020CBF0`; no `functions.tsv` row.
/// - Data word: `0x80349C4C` (slot 0 of the jump table at `0x80349C4C`, built
///   by `lis r4,0x8035` / `addi r4,r4,-25524` at `0x8020CBD4`/`0x8020CBE0`
///   and indexed with `lwzx r4,r4,r0`).
/// - Observed: `li r3,0` / `blr`; the following slots return `267`, `259`,
///   `265`, `268`, `269`, `277` and `276`.
///
/// # Returns
/// `0` in `r3`.
///
/// # Confidence
/// high - the two words are the whole body.
pub unsafe fn return_0_8020cbec() -> u32 {
    0
}

/// Tail branch into the L2CAP state handler `0x8021441C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80213284`.
/// - Address: `0x80213284`, extent `4` bytes, the single tail `b 0x8021441C`
///   at `0x80213284`; the `bclr 20,0` at `0x80213288` is the shared tail of
///   the ten-arm ladder and is not reached from this arm.
/// - Data word: `0x8034A970`, arm 9 of the ten-word table
///   `0x8034A950..0x8034A974`, whose entries point at the one-instruction
///   arms `0x80213264..0x80213284` (`0x8021327C`/`0x80213280` target the
///   sibling handlers `0x80213FDC`/`0x80214238`).
/// - Observed: `b 0x8021441C`; no GPR is read or written, so `r3`, `r4` and
///   `r5` reach the handler unchanged.
///
/// # Arguments
/// - `this`, `event`, `arg`: the handler's `r3`/`r4`/`r5`, forwarded intact.
///
/// # Returns
/// Whatever `0x8021441C` returns; that body returns nothing.
///
/// # Confidence
/// high - one tail branch; `0x8021441C` is already transcribed as
/// `dispatch_ccb_event_8021441c(this, event, arg)` in `src/subsystems/r80200_80260.rs`.
pub unsafe fn forward_to_dispatch_ccb_event_80213284(this: usize, event: u32, arg: u32) {
    platform::call3(0x8021_441C, this as u32, event, arg);
}

/// Tail branch into the port-state body `0x8021B3DC`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8021AB30`.
/// - Address: `0x8021AB30`, extent `4` bytes, the single tail `b 0x8021B3DC`
///   at `0x8021AB30`; the `bclr 20,0` at `0x8021AB34` closes the seven-arm
///   ladder and is not reached from this arm.
/// - Data word: `0x8034BDB0`, arm 6 of the seven-word table
///   `0x8034BD98..0x8034BDB0`, whose entries point at the arms
///   `0x8021AB18..0x8021AB30`.
/// - Observed: `b 0x8021B3DC`; no GPR is touched, so `r3`, `r4` and `r5`
///   arrive at the callee unchanged.
///
/// # Arguments
/// - `chan`, `event`, `frame`: the callee's `r3`/`r4`/`r5`, forwarded intact.
///
/// # Returns
/// Whatever `0x8021B3DC` returns; that body returns nothing.
///
/// # Confidence
/// high - one tail branch; `0x8021B3DC` is already transcribed as
/// `dispatch_chan_event_8021b3dc(chan, event, frame)` in `src/subsystems/r80200_80260.rs`.
pub unsafe fn forward_to_dispatch_chan_event_8021ab30(chan: usize, event: u32, frame: usize) {
    platform::call3(0x8021_B3DC, chan as u32, event, frame as u32);
}

/// Returns zero: a frameless two-word stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80229CC0`.
/// - Address: `0x80229CC0`, extent `8` bytes, ending at the `bclr 20,0` at
///   `0x80229CC4`; three zero words precede (`0x80229CB4..0x80229CBC`), two
///   follow, and the next stub starts at `0x80229CD0`.
/// - Data word: `0x8034EC48`, slot 4 of the twenty-one-word method array
///   `0x8034EC38..0x8034EC88`.
/// - Observed: `li r3,0`; `bclr 20,0`; no argument register is read.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - two literal instructions, same shape as `0x80229CD0`/`0x80229CE0`
/// which follow it.
pub unsafe fn return_0_80229cc0() -> u32 {
    0
}

/// Returns one: a frameless two-word stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022A530`.
/// - Address: `0x8022A530`, extent `8` bytes, ending at the `bclr 20,0` at
///   `0x8022A534`; the preceding body ends at the `bclr 20,0` at
///   `0x8022A524`, two zero words separate the two, and the next body starts
///   at `0x8022A540` (`lwz r3,0x14(r3)`).
/// - Data word: `0x8034CC68`, slot 8 of the method array
///   `0x8034CC48..0x8034CCA0` of the base vtable `0x8034CC40`.
/// - Observed: `li r3,1`; `bclr 20,0`; no argument register is read.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_1_8022a530() -> u32 {
    1
}

/// Returns the third word of the constructor-table list chain at
/// `0x8042AC20`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022A570`.
/// - Address: `0x8022A570`, extent `8` bytes, ending at the `bclr 20,0` at
///   `0x8022A574`; two zero words precede, two follow, and the next body
///   starts at `0x8022A580` (`addi r0,r13,-0x4A68` / `stw r0,-0x4A60(r13)`).
/// - Data word: `0x8034CC48`, slot 0 of the method array `0x8034CC48..`
///   of the base vtable `0x8034CC40`.
/// - Observed: `addi r3,r13,-19040`; `bclr 20,0`, i.e. `r3 = r13 - 0x4A60`;
///   with `r13 = 0x8042F680` this is `0x8042AC20`. The body at `0x8022A580`
///   stores `0x8042AC18` (`r13 - 0x4A68`) into that word, so this getter
///   returns the middle word of the `0x8042AC18` / `0x8042AC20` /
///   `0x8042AC28` chain; the derived vtable's slot 0 returns the fourth word,
///   `0x8042AC28`.
///
/// # Arguments
/// None; the address is a link-time constant.
///
/// # Returns
/// `0x8042AC20`.
///
/// # Confidence
/// high - `addi reg,r13,imm` is a literal address; the chain role matches
/// the sibling getter already documented in `src/runtime/bt.rs`.
pub unsafe fn get_addr_8042ac20_8022a570() -> usize {
    // r13 - 0x4A60, with r13 = 0x8042F680 (engine::startup::SDA_BASE).
    crate::engine::startup::SDA_BASE - 0x4A60
}

/// Returns its third float argument: a frameless two-word stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80249BE0`.
/// - Address: `0x80249BE0`, extent `8` bytes, ending at the `bclr 20,0` at
///   `0x80249BE4`; the preceding body ends at the `bclr 20,0` at
///   `0x80249BD8`, one zero word separates them, two follow, and the next
///   body starts at `0x80249BF0` (the three-float easing body that uses
///   `f1`, `f2`, `f3` as `a`, `b`, `t`).
/// - Data word: `0x80429A00`, first of the two code words
///   `0x80429A00`/`0x80429A04` inside the float data around the two
///   vtables (`1e-4f` at `0x804299F8`, `1.0f` at `0x80429A08`).
/// - Observed: `fmr f1,f3`; `bclr 20,0`; `f1` and `f2` are never read.
///
/// # Arguments
/// - `a` (`f1`), `b` (`f2`): unused.
/// - `t` (`f3`): copied to the result register.
///
/// # Returns
/// `t`.
///
/// # Confidence
/// high - the copy and `blr` are literal; the `a`/`b`/`t` naming follows the
/// sibling body at `0x80249BF0`, which subtracts `f1` from `f2` and scales
/// by `f3`.
pub unsafe fn return_argument_80249be0(_a: f32, _b: f32, t: f32) -> f32 {
    t
}

/// Returns the constant `0x802F8F98`, the head of the scene-node type
/// records.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802589D0`.
/// - Address: `0x802589D0`, extent `12` bytes, ending at the `bclr 20,0` at
///   `0x802589D8`; the preceding body ends at the `bclr 20,0` at
///   `0x802589CC`, one zero word follows, and the next body starts at
///   `0x802589E0` (`stwu r1,-0x40(r1)`).
/// - Data word: `0x8034E808`, single site between the code words
///   `0x8034E804` and `0x8034E80C`.
/// - Observed: `lis r3,0x8030`; `addi r3,r3,-0x7068`, i.e. `0x802F8F98`;
///   `bclr 20,0`. The word there is `7` followed by the string `"ScnObj"`,
///   then `8 "ScnLeaf"` and `9 "ScnGroup"`.
///
/// # Returns
/// `0x802F8F98`.
///
/// # Confidence
/// high - both instructions and the pointed-at record table are literal; the
/// record semantics ("scene-node type records") are `// inferred:` from the
/// `Scn*` names.
pub unsafe fn return_data_802f8f98_802589d0() -> usize {
    0x802F_8F98
}
