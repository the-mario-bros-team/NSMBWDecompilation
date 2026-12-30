//! Promotion tombstone - `0x80260000..0x802ED9DF` (`r80260_802ed`).
//!
//! # What this file is
//!
//! This range module was the extraction home of twenty translated functions in
//! the tight cluster `0x8026F2D0..0x80270DA0`. The promotion pass **moved** every
//! one of them (definitions, doc comments and `# Original` evidence) into
//! semantic modules and left this tombstone behind so the address lane stays
//! traceable. Nothing is duplicated: the code lives only at the destinations.
//!
//! | cluster | functions | destination | ledger module |
//! |---|---|---|---|
//! | archive reader + packed values | 5 | `src/resource/archive.rs` | `resource/archive` |
//! | four-slot player table, pool, alarms, completions | 13 | `src/game/player.rs` | `game/player` |
//! | `RSEQ` header + name lookup | 2 | `src/audio/seq.rs` | `audio/seq` |
//!
//! The lane-local call helpers moved with their callers: the four-, five-,
//! seven-argument and 64-bit forms now come from `crate::platform`, and the two
//! destinations that need a result-preserving `call0` declare `call0_u32`
//! locally (`crate::platform::call0` discards its result).
//!
//! # Start here
//!
//! * `resource::archive` - read `nw4r_snd_nand_sound_archive_open` first (the reader layout and the
//!   path normaliser), then `nw4r_snd_nand_sound_archive_load_header`, `nw4r_snd_nand_sound_archive_nand_file_stream_read`, `nw4r_snd_nand_sound_archive_close` and
//!   `nw4r_snd_detail_mml_parser_read_arg`.
//! * `game::player` - read `nw4r_snd_detail_player_heap_create` first (the pool header), then
//!   `nw4r_snd_remote_speaker_ctor` ΓåÆ `nw4r_snd_remote_speaker_setup` ΓåÆ `nw4r_snd_remote_speaker_update` ΓåÆ `nw4r_snd_remote_speaker_update_stream_data`, and
//!   `nw4r_snd_detail_remote_speaker_manager_get_remote_speaker` + `nw4r_snd_remote_speaker_speaker_on_callback` for the completion path.
//! * `audio::seq` - read `nw4r_snd_seq_file_reader_ctor` (the `RSEQ` magic/version test) then
//!   `nw4r_snd_seq_file_reader_read_offset_by_label` (the name-table walk).
//!
//! # What remains staged
//!
//! **Nothing.** All twenty translated functions had an identified subsystem and
//! an evidence chain, so none was unclassifiable and none was left behind.
//!
//! The rest of the address range was never translated by this lane: 1678
//! eligible entries existed and only these 20 were translated. The untranslated
//! neighbours that matter to the promoted cluster - `0x80270AD0` (lazy table
//! initialiser), `0x80270C20` (periodic tick), `0x80270920` (completion C),
//! `0x8026FD00` (index-block sibling), `0x8026FB90` (archive header loader) and
//! the path helpers `0x802756E0` / `0x80275CC0` / `0x80275ED0` - are listed with
//! rationale in `docs/COVERAGE_r80260_802ed.md`.
//!
//! # Glossary
//!
//! * **DOL** - the Wii executable container `sys/main.dol`; addresses here are
//!   its *virtual* addresses (image base `0x80004000`), not file offsets.
//! * **NW4R / nw4hbm** - NintendoWare 4 Revolution, the SDK layer this sound
//!   code belongs to (see `docs/GLOSSARY.md`).
//! * **RSEQ** - the sound-sequence file format; magic bytes `R S E Q`.
//! * **Stage / promotion** - see `docs/ORGANIZATION.md`: an address-range module
//!   is staging; a semantic module is the reader-facing home.
//!
//! # Phase 1.5 staging (untabled `main.dol` starts)
//!
//! Lane P19 transcribed fifteen pointer-table targets in
//! `0x802B8480..0x802BFE80` that have no `functions.tsv` row. They keep their
//! `fn_<address>` names, their `# Original (untabled)` evidence block, and no
//! ledger row or generated adapter. See `work/phase15/lane-P19.md`.
//!
//! Slice `work/phase15/refslices/r21.tsv` (lane P55) adds one unreferenced
//! `stwu` body and three unreferenced `blr` leaves below: `step_sequence_tracks_80271d20` (268
//! bytes, the sequence-control clock step) plus `noop_802695bc`, `noop_8026febc`
//! and `noop_80270400`. The other `stwu` start in that slice, `0x8026E2B0`, is a
//! large mixed decoder/parser body and stays for a later pass; see
//! `work/phase15/lane-P55.md`.
//!
//! Lane P56 transcribed eleven unreferenced `.text` starts in
//! `0x80275340..0x802A5CA8` from `work/phase15/refslices/r22.tsv` (three empty
//! leaves, four normalisers, three effect-release bodies and one float copy).
//! They keep the same untabled staging contract; see
//! `work/phase15/lane-P56.md`.
//!
//! Lane P58 re-read the all-`blr` tail slice `work/phase15/refslices/r24.tsv`
//! (`0x802DDEEC..0x802ED96C`). Most of its words are returns inside a tabled
//! body, so only four lone leaves are staged below: `noop_802ddeec`,
//! `noop_802e9394`, `noop_802e9428` and `noop_802ea9b0`. The other seventeen are
//! interior returns or a shared return block and are listed with their
//! preceding branches in `work/phase15/lane-P58.md`.
//!
//! Lane P57 transcribed eight unreferenced `.text` starts in
//! `0x802A6200..0x802DC470` from `work/phase15/refslices/r23.tsv` (five
//! direction/normalise bodies and three call wrappers) and seven unreferenced
//! `blr` leaves (`.text` starts, not pointer-table targets). The rest of that
//! slice is loop-exit returns, switch arms or a 1,212-byte body; see
//! `work/phase15/lane-P57.md`.
//!
//! Lane P86 transcribed six unreferenced `.text` starts from the leftovers
//! pool `work/phase15/v2/v16.tsv`: three descendants of the `0x802A62xx`
//! direction ladder (`call_descendant_direction_8029f1a0`, `call_descendant_direction_802a5cb0`, `combine_descendant_directions_802a5f30`) and three
//! entry-state bodies of the `+0xB58` record arrays (`update_entry_states_8027dec0`,
//! `redispatch_until_quotient_8027e3b0`, `teardown_entry_states_80284c80`). The five v16 entries already staged by lane
//! P57 are not repeated; the rest are interior returns, default switch arms or
//! alignment fillers. See `work/phase15/lane-P86.md`.

use crate::game::layouts::{Obj8027ce00DstAt, Obj802ba290Out, Obj802becd0Out, Vec3};
use crate::game::layouts::{Dat8034eaf0, Dat8034eb40, Dat8034eb90, Dat8034ebe0, Obj80267920Out, Obj80267920Row, Obj802679c0Out, Obj802679c0Row, Obj80267a60Out, Obj80267a60Row, Obj8026afd0Base, Obj8026afd0Source, Obj8026bb60Base, Obj8026bb60Source, Obj8026c210Base, Obj8026c210Source, Obj8026c950Base, Obj8026c950Source, Obj8026cfd0Base, Obj8026cfd0Source, Obj8026d6d0Base, Obj8026d6d0Source, Obj8027ce00Dst, Obj8027ce00Entry, Obj8027ce00Src, Obj802972f0FramePtr, Obj80297640FramePtr, Obj80297980FrameBase, Obj80297ec0FrameBase, Obj8029dd40Base, Obj802a1a20FrameBase, Obj802a2310FramePtr, Obj802a2940FramePtr, Obj802a4f70Node, Obj802a9e10FlagsBase, Obj802a9e10Node, Obj802add10Owner, Obj802add30Base, Obj802add30Bytes, Obj802add60Owner, Obj802add80Owner, RecP15AdjustFourthBase, RecP15Copy12Dst, RecP15Copy12Src, RecVcallAtObject};
use crate::game::layouts::{Obj8026aa30Base, Obj8026aa30Source, Obj8026b560, Obj8026b560Source, Obj8026dea0Head, Obj8026dea0InnerPtr, Obj8026dea0ThirdPtr, Obj80274f10Base, Obj80278ad0Cfg, Obj80278ad0InfoBase, Obj80279f00CursorPtr, Obj80279f00ResolvedPtr, Obj8027ce00, Obj8027ce00ValuesPtr, Obj80297640, Obj80297980, Obj80297ec0, Obj8029dd40, Obj802a1830, Obj802a4f70Base, Obj802a9e10, Obj802adb50Tag, Obj802bf210, Obj802bf300, Obj802bf720Point, Obj802bf760, Obj802bf7f0, Obj802bf890, Obj802bfd40, Obj802c0150, Obj802dc3f0Position};
use crate::game::layouts::{Obj8026a750, Obj8026a750Field, Obj8026aa30, Obj8026afd0, Obj8026c210, Obj8026c950, Obj8026cfd0, Obj8026d6d0, Obj8026dea0, Obj8026e000Reader, Obj8026e0a0, Obj8026e2b0, Obj8026e940Param, Obj8026e940Player, Obj8026e940Slot, Obj8026f540, Obj8026f540Child, Obj8026f980, Obj8026f980Child, Obj80270030, Obj802715d0, Obj80271d20, Obj80272a90, Obj80274ea0Config, Obj80274f10, Obj802751f0, Obj802752c0, Obj80278ad0, Obj80278ad0Node, Obj80279f00, Obj80279f00Arg2, Obj80279f00Inner, Obj8027a030, Obj8027d330, Obj8027dec0, Obj8027dec0Record, Obj8027e3b0Holder, Obj8027e3b0Node, Obj8027f0a0, Obj8027f0a0Owner, Obj8027f1a0, Obj8027f1a0Owner, Obj80280730, Obj80282d90, Obj80282d90Entry, Obj80282d90Value, Obj80284060, Obj80284150, Obj802841a0, Obj802848a0, Obj80284a40, Obj80284a40Child, Obj802856f0Node, Obj80285a40, Obj80285a40Handle, Obj80287360, Obj80287360Interface, Obj80287360Object, Obj80292890Object, Obj802972f0Callback, Obj802972f0Emitter, Obj802972f0Target, Obj8029eec0, Obj8029eec0Node, Obj8029f7e0, Obj8029f7e0Descriptor, Obj8029f7e0Material, Obj8029f7e0Selection, Obj802a2940Arg4, Obj802a2940Node, Obj802a4f70, Obj802ada70, Obj802ada70Child, Obj802adb50, Obj802adb50Entry, Obj802adb50Manager, Obj802b7d70, Obj802b8480, Obj802b84e0, Obj802b8540, Obj802b8b10, Obj802b8b30, Obj802b97c0, Obj802b99a0, Obj802b9a10, Obj802b9eb0, Obj802ba1d0, Obj802ba250, Obj802bad00, Obj802bad00Record, Obj802badf0, Obj802badf0Record, Obj802bb150, Obj802bb2a0, Obj802bb660, Obj802bc5d0, Obj802bcde0, Obj802bd840, Obj802be140, Obj802be180, Obj802be1e0, Obj802be1f0, Obj802be200, Obj802becd0, Obj802bf440, Obj802bf6c0, Obj802bf720, Obj802bf720Basis, Obj802cd4b0, Obj802cd4b0Record, Obj802dc3f0, ObjBuildEffectMatrix, ObjLaneP67RefreshOne, ObjLaneP67RefreshPair};
use crate::platform::{self, read_f32, read_u8, read_u16, read_u32, write_f32, write_u8, write_u16, write_u32, GuestLocal, call0, call1, call2, call3, call4, call5, call6, call7};

/// Stores two words and initialises the embedded list at `+0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802B8480`.
/// - Address: `0x802B8480`, extent `44` bytes, ending at `bclr 20,0` at
///   `0x802B84AC`; the next start is `0x802B84B0`.
/// - Table: slot `0` of `0x8034FC58` (word at `0x8034FC58`), role unknown.
/// - Observed: `stw r4,0x4(r3)` / `stw r5,0x8(r3)`; `addi r3,r3,12` then
///   `bl 0x801D6850` with `r4` still the second argument; `li r3,1` before the
///   epilogue.
///
/// # Arguments
/// * `this` - object being initialised.
/// * `a` - stored at `+0x04` and forwarded as the list initialiser's second
///   word.
/// * `b` - stored at `+0x08`.
///
/// # Returns
/// `1`.
///
/// # Safety
/// `this` must be writable through `+0x1B`: the list initialiser writes
/// `+0x00..+0x0F` of the record at `this + 0x0C`.
///
/// # Confidence
/// medium - the stores, the call and the constant return are literal; the list
/// layout and the meaning of the two words are inferred from the callee.
pub unsafe fn init_embedded_object_802b8480(this: usize, a: u32, b: u32) -> u32 {
    let obj802b8480 = Obj802b8480::at(this);
    obj802b8480.set_unk_4(a);
    obj802b8480.set_unk_8(b);
    platform::call2(0x801D_6850, this.wrapping_add(12) as u32, a);
    1
}

/// Stores two words and initialises the embedded structure at `+0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802B84E0`.
/// - Address: `0x802B84E0`, extent `44` bytes, ending at `bclr 20,0` at
///   `0x802B850C`; the next start is `0x802B8510`.
/// - Table: slot `0` of `0x8034FC40` (word at `0x8034FC40`), role unknown.
/// - Observed: the same wrapper as [`init_embedded_object_802b8480`] with `bl 0x801D6F20` as the
///   initialiser: `stw r4,0x4(r3)`, `stw r5,0x8(r3)`, `addi r3,r3,12`, then
///   `li r3,1`.
///
/// # Arguments
/// * `this` - object being initialised.
/// * `a` - stored at `+0x04` and forwarded to the initialiser.
/// * `b` - stored at `+0x08`.
///
/// # Returns
/// `1`.
///
/// # Safety
/// `this` must be a structure large enough for the object `0x801D6F20`
/// initialises at `+0x0C` (it writes through `+0x0C + 0x8A7`).
///
/// # Confidence
/// medium - every instruction is literal; the embedded object's type is
/// inferred from the initialiser's field offsets.
pub unsafe fn init_embedded_object_802b84e0(this: usize, a: u32, b: u32) -> u32 {
    let obj802b84e0 = Obj802b84e0::at(this);
    obj802b84e0.set_unk_4(a);
    obj802b84e0.set_unk_8(b);
    platform::call2(0x801D_6F20, this.wrapping_add(12) as u32, a);
    1
}

/// Stores two words and initialises the embedded structure at `+0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802B8540`.
/// - Address: `0x802B8540`, extent `44` bytes, ending at `bclr 20,0` at
///   `0x802B856C`; the next start is `0x802B8570`.
/// - Table: slot `0` of `0x8034FC28` (word at `0x8034FC28`), role unknown.
/// - Observed: the same wrapper as [`init_embedded_object_802b8480`] with `bl 0x801D7B00` as the
///   initialiser; it too reads only `r4` of the two forwarded words.
///
/// # Arguments
/// * `this` - object being initialised.
/// * `a` - stored at `+0x04` and forwarded to the initialiser.
/// * `b` - stored at `+0x08`.
///
/// # Returns
/// `1`.
///
/// # Safety
/// `this` must be a structure large enough for the object `0x801D7B00`
/// initialises at `+0x0C` (its writes reach `+0x0C + 0x9028`).
///
/// # Confidence
/// medium - the sequence is literal; the large embedded object's identity is
/// not established.
pub unsafe fn init_embedded_object_802b8540(this: usize, a: u32, b: u32) -> u32 {
    let obj802b8540 = Obj802b8540::at(this);
    obj802b8540.set_unk_4(a);
    obj802b8540.set_unk_8(b);
    platform::call2(0x801D_7B00, this.wrapping_add(12) as u32, a);
    1
}

/// Runs the three-stage teardown and conditionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802B97C0`.
/// - Address: `0x802B97C0`, extent `112` bytes, ending at `bclr 20,0` at
///   `0x802B9830`; three zero words follow.
/// - Table: slot `0` of `0x8034FD98` (word at `0x8034FD98`), role unknown.
/// - Observed: `cmpi r3,0` + `beq` guard the body; `stw 0x8035FD90,0x0(r3)`
///   installs the vtable; `bl 0x802B9010(this)`, `bl 0x801D4C10(*(this+0x10))`,
///   `bl 0x802B8C20(this, 0)`; a positive `r4` adds `bl 0x802B9280(this)`;
///   `mr r3,r30` returns `this`.
///
/// # Arguments
/// * `this` - object to tear down; may be null.
/// * `flags` - positive values also release the storage (`r4`).
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be an object with the `0x8035FD90` vtable and a live
/// word at `+0x10` that `0x801D4C10` may release.
///
/// # Confidence
/// high - the guards, vtable store, three calls, free guard and return are
/// literal; only the callees' roles are inferred.
pub unsafe fn release_object_802b97c0(this: usize, flags: i32) -> usize {
    let obj802b97c0 = Obj802b97c0::at(this);
    if this != 0 {
        obj802b97c0.set_vtable_ptr(0x8034_FD90);
        platform::call1(0x802B_9010, this as u32);
        platform::call1(0x801D_4C10, obj802b97c0.unk_10());
        platform::call2(0x802B_8C20, this as u32, 0);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Calls an optional SDA hook, then notifies the object and a child.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802B9910`.
/// - Address: `0x802B9910`, extent `132` bytes, ending at `bclr 20,0` at
///   `0x802B9994`; three zero words follow.
/// - Table: slot `5` of `0x8034FD98` (word at `0x8034FDAC`), role unknown.
/// - Observed: `lwz r12,-0x4848(r13)` (`0x8042AE38`) and a null test, then
///   `bcctr` with `r3 = this`; `bl 0x802B8F20(this)` (a `*(this+0x18)` getter)
///   saves `r31`; `lwz r12,0(r30)` / `lwz r12,8(r12)` / `r4 = -1` / `bcctr`
///   calls virtual slot `+0x08`; when `r31 != 0`, `lwz r12,0(r31)` /
///   `lwz r12,0x18(r12)` / `r4 = this` / `bcctr`.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x08` is called with `-1`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must carry a valid vtable; the SDA slot must be zero or a valid
/// function pointer; a non-null child returned by `0x802B8F20` must carry a
/// valid vtable.
///
/// # Confidence
/// medium - every load and call slot is literal; the hook's and both virtual
/// methods' roles are unknown.
pub unsafe fn destroy_and_free_in_parent_802b9910(this: usize) {
    let hook = read_u32(0x8042_AE38) as usize;
    if hook != 0 {
        platform::call1(hook, this as u32);
    }
    let child = platform::call1(0x802B_8F20, this as u32);
    let vtable = read_u32(this) as usize;
    platform::call2(read_u32(vtable + crate::game::vslot::EGG_HEAP_DTOR) as usize, this as u32, u32::MAX);
    if child != 0 {
        let child_vtable = read_u32(child as usize) as usize;
        platform::call2(
            read_u32(child_vtable + crate::game::vslot::EGG_HEAP_FREE) as usize,
            child,
            this as u32,
        );
    }
}

/// Forwards a window into an object to a virtual sink at `+0x20`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802B9A10`.
/// - Address: `0x802B9A10`, extent `112` bytes, ending at `bclr 20,0` at
///   `0x802B9A80`; three zero words follow.
/// - Table: slot `9` of `0x8034FD98` (word at `0x8034FDBC`), role unknown.
/// - Observed: `bl 0x801D5020(*(this+0x10))`, `addi r31,r3,0x38`; a
///   logical `r31 > 0x38` test and a null test on `*(this+0x18)` guard
///   `lwz r12,0(r3)` / `lwz r12,0x20(r12)` with `r4 = *(this+0x14)` and
///   `r5 = r31`; the hit path returns `r31`, the other paths `0`.
///
/// # Arguments
/// * `this` - object holding a window source at `+0x10`, a length at `+0x14`
///   and a sink at `+0x18`.
///
/// # Returns
/// `source_result + 0x38` when the sink accepted the window, otherwise `0`.
///
/// # Safety
/// `*(this+0x10)` must be a live object for `0x801D5020`; a non-null sink must
/// carry a valid vtable at `+0` with a method at `+0x20`.
///
/// # Confidence
/// medium - the extent, both guards and the three arguments are literal; the
/// window's meaning is inferred from the offsets.
pub unsafe fn forward_window_to_sink_802b9a10(this: usize) -> u32 {
    let obj802b9a10 = Obj802b9a10::at(this);
    let base = platform::call1(0x801D_5020, obj802b9a10.unk_10());
    let end = base.wrapping_add(0x38);
    if end > 0x38 {
        let sink = obj802b9a10.unk_18();
        if sink != 0 {
            let vtable = read_u32(sink as usize) as usize;
            platform::call3(
                read_u32(vtable + 0x20) as usize,
                sink,
                obj802b9a10.unk_14(),
                end,
            );
            return end;
        }
    }
    0
}

/// Runs the three-stage teardown and conditionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802B9EB0`.
/// - Address: `0x802B9EB0`, extent `112` bytes, ending at `bclr 20,0` at
///   `0x802B9F20`; three zero words follow.
/// - Table: slot `0` of `0x8034FDF8` (word at `0x8034FDF8`), role unknown.
/// - Observed: the same sequence as [`release_object_802b97c0`] but installing vtable
///   `0x8035FDF0`: null guard, `bl 0x802B9010(this)`,
///   `bl 0x801D4C10(*(this+0x10))`, `bl 0x802B8C20(this, 0)`, a positive
///   `r4` guard around `bl 0x802B9280(this)`, then `mr r3,r30`.
///
/// # Arguments
/// * `this` - object to tear down; may be null.
/// * `flags` - positive values also release the storage (`r4`).
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be an object with the `0x8035FDF0` vtable and a live
/// word at `+0x10` that `0x801D4C10` may release.
///
/// # Confidence
/// high - identical instruction sequence to [`release_object_802b97c0`] apart from the
/// vtable constant.
pub unsafe fn release_object_802b9eb0(this: usize, flags: i32) -> usize {
    let obj802b9eb0 = Obj802b9eb0::at(this);
    if this != 0 {
        obj802b9eb0.set_vtable_ptr(0x8034_FDF0);
        platform::call1(0x802B_9010, this as u32);
        platform::call1(0x801D_4C10, obj802b9eb0.unk_10());
        platform::call2(0x802B_8C20, this as u32, 0);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Calls an optional SDA hook, then notifies the object and a child.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BA0F0`.
/// - Address: `0x802BA0F0`, extent `132` bytes, ending at `bclr 20,0` at
///   `0x802BA174`; three zero words follow.
/// - Table: slot `5` of `0x8034FDF8` (word at `0x8034FE0C`), role unknown.
/// - Observed: the same sequence as [`destroy_and_free_in_parent_802b9910`]: a null-guarded
///   `bcctr` through `0x8042AE38`, the `0x802B8F20` getter, virtual slot
///   `+0x08` with `r4 = -1`, then virtual slot `+0x18` on the child with
///   `r4 = this`.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x08` is called with `-1`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must carry a valid vtable; the SDA slot must be zero or a valid
/// function pointer; a non-null child returned by `0x802B8F20` must carry a
/// valid vtable.
///
/// # Confidence
/// medium - identical instruction sequence to [`destroy_and_free_in_parent_802b9910`] at another table
/// slot; the virtual methods' roles remain unknown.
pub unsafe fn destroy_and_free_in_parent_802ba0f0(this: usize) {
    let hook = read_u32(0x8042_AE38) as usize;
    if hook != 0 {
        platform::call1(hook, this as u32);
    }
    let child = platform::call1(0x802B_8F20, this as u32);
    let vtable = read_u32(this) as usize;
    platform::call2(read_u32(vtable + crate::game::vslot::EGG_HEAP_DTOR) as usize, this as u32, u32::MAX);
    if child != 0 {
        let child_vtable = read_u32(child as usize) as usize;
        platform::call2(
            read_u32(child_vtable + crate::game::vslot::EGG_HEAP_FREE) as usize,
            child,
            this as u32,
        );
    }
}

/// Forwards a window into an object to a virtual sink at `+0x20`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BA1D0`.
/// - Address: `0x802BA1D0`, extent `112` bytes, ending at `bclr 20,0` at
///   `0x802BA240`; three zero words follow.
/// - Table: slot `9` of `0x8034FDF8` (word at `0x8034FE1C`), role unknown.
/// - Observed: the same sequence as [`forward_window_to_sink_802b9a10`]: `bl 0x801D5020` on
///   `*(this+0x10)`, `+0x38`, the `> 0x38` and sink-null guards, the
///   `+0x20` virtual call with `(sink, *(this+0x14), end)`, and the
///   `end`/`0` returns.
///
/// # Arguments
/// * `this` - object holding a window source at `+0x10`, a length at `+0x14`
///   and a sink at `+0x18`.
///
/// # Returns
/// `source_result + 0x38` when the sink accepted the window, otherwise `0`.
///
/// # Safety
/// `*(this+0x10)` must be a live object for `0x801D5020`; a non-null sink must
/// carry a valid vtable at `+0` with a method at `+0x20`.
///
/// # Confidence
/// medium - identical instruction sequence to [`forward_window_to_sink_802b9a10`] at another table
/// slot; the window's meaning remains inferred.
pub unsafe fn forward_window_to_sink_802ba1d0(this: usize) -> u32 {
    let obj802ba1d0 = Obj802ba1d0::at(this);
    let base = platform::call1(0x801D_5020, obj802ba1d0.unk_10());
    let end = base.wrapping_add(0x38);
    if end > 0x38 {
        let sink = obj802ba1d0.unk_18();
        if sink != 0 {
            let vtable = read_u32(sink as usize) as usize;
            platform::call3(
                read_u32(vtable + 0x20) as usize,
                sink,
                obj802ba1d0.unk_14(),
                end,
            );
            return end;
        }
    }
    0
}

/// Frees the object when the delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BB540`.
/// - Address: `0x802BB540`, extent `60` bytes, ending at `bclr 20,0` at
///   `0x802BB57C`; the next start is `0x802BB580`.
/// - Table: slot `6` of `0x8034FEE0` (word at `0x8034FEF8`), role unknown.
/// - Observed: `cmpi r3,0` + `beq` and `cmpi r4,0` + `bgt`-style test; only
///   a non-null `this` with `r4 > 0` reaches `bl 0x802B9280(this)`; `mr r3,r31`
///   returns `this`.
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `flags` - positive values release the storage (`r4`).
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be an allocation owned by `0x802B9280`'s allocator.
///
/// # Confidence
/// high - both guards, the single call and the return are literal.
pub unsafe fn free_object_if_flagged_802bb540(this: usize, flags: i32) -> usize {
    if this != 0 && flags > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Publishes an SDA byte record through a five-argument sampler, then frees.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BC5D0`.
/// - Address: `0x802BC5D0`, extent `148` bytes, ending at `bclr 20,0` at
///   `0x802BC664`; three zero words follow.
/// - Table: slot `0` of `0x8034FF68` (word at `0x8034FF68`), role unknown.
/// - Observed: `stw 0x8035FF60,0x0(r3)`; a `do`/`while` loop calls
///   `0x801C33F0` with `r3 = r13-0x481C` (`0x8042AE64`) and `r4..r7 = +1..+4`,
///   repeating while the byte at `+2` is zero; `bl 0x802B8F70(*(this+8), 0)`;
///   a positive `r4` adds `bl 0x802B9280(this)`; `mr r3,r29` returns `this`.
///
/// # Arguments
/// * `this` - object being torn down; may be null.
/// * `flags` - positive values also release the storage (`r4`).
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this` must carry the `0x8035FF60` vtable and a live word at `+0x08`;
/// `0x801C33F0` writes the five SDA bytes at `0x8042AE64..0x8042AE68`.
///
/// # Confidence
/// medium - the loop condition, call shape and free guard are literal; the
/// sampler's meaning and the SDA record's role are inferred.
pub unsafe fn release_object_after_sampling_802bc5d0(this: usize, flags: i32) -> usize {
    let obj802bc5d0 = Obj802bc5d0::at(this);
    if this != 0 {
        obj802bc5d0.set_vtable_ptr(0x8034_FF60);
        loop {
            platform::call5(
                0x801C_33F0,
                0x8042_AE64,
                0x8042_AE65,
                0x8042_AE66,
                0x8042_AE67,
                0x8042_AE68,
            );
            if read_u8(0x8042_AE66) != 0 {
                break;
            }
        }
        platform::call2(0x802B_8F70, obj802bc5d0.unk_8(), 0);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Releases a child allocation, then conditionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BD840`.
/// - Address: `0x802BD840`, extent `116` bytes, ending at `bclr 20,0` at
///   `0x802BD8B4`; three zero words follow.
/// - Table: slot `0` of `0x8034FFF0` (word at `0x8034FFF0`), role unknown.
/// - Observed: `stw 0x8035FFE8,0x0(r3)`; `lwz r0,0x8(r3)` and a null test,
///   then `bl 0x802B9290(child)` and `stw 0,0x8(r30)`; a positive `r4` adds
///   `bl 0x802B9280(this)`; `mr r3,r30` returns `this`.
///
/// # Arguments
/// * `this` - object to tear down; may be null.
/// * `flags` - positive values also release the storage (`r4`).
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must carry the `0x8035FFE8` vtable; a non-null word at
/// `+0x08` must be an allocation owned by `0x802B9290`'s allocator.
///
/// # Confidence
/// high - the vtable store, child guard, zero store, free guard and return are
/// literal.
pub unsafe fn release_child_object_802bd840(this: usize, flags: i32) -> usize {
    let obj802bd840 = Obj802bd840::at(this);
    if this != 0 {
        obj802bd840.set_vtable_ptr(0x8034_FFE8);
        let child = obj802bd840.unk_8();
        if child != 0 {
            platform::call1(0x802B_9290, child);
            obj802bd840.set_unk_8(0);
        }
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Resets a four-byte field and republishes it through a stack matrix.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BEC70`.
/// - Address: `0x802BEC70`, extent `72` bytes, ending at `bclr 20,0` at
///   `0x802BECB8`; three zero words follow.
/// - Table: slot `4` of `0x80350080` (word at `0x80350090`), role unknown.
/// - Observed: `li r4,0` + `bl 0x801C9940(this+4, 0)`;
///   `bl 0x802BE530(this+4, r1+8)`; `bl 0x801C99C0(r1+8, 0)`; the frame is
///   `0x40` and the matrix lives at `r1+8`.
///
/// # Arguments
/// * `this` - object whose field at `+0x04` is reset and re-read.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be writable at `+0x04`; the stack matrix is guest-local and
/// must stay put until the three calls return.
///
/// # Confidence
/// medium - the three calls and the `+0x04` slot are literal; the matrix
/// format and the field's meaning are inferred.
pub unsafe fn load_pos_nrm_matrices_802bec70(this: usize) {
    let matrix = GuestLocal::at_frame(8, [0u8; 0x30]);
    platform::call2(0x801C_9940, this.wrapping_add(4) as u32, 0);
    platform::call2(
        0x802B_E530,
        this.wrapping_add(4) as u32,
        matrix.as_ptr() as u32,
    );
    platform::call2(0x801C_99C0, matrix.as_ptr() as u32, 0);
}

/// Builds a transform from six fields and publishes it with mode `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BF6C0`.
/// - Address: `0x802BF6C0`, extent `72` bytes, ending at `bclr 20,0` at
///   `0x802BF708`; three zero words follow.
/// - Table: slot `10` of `0x803500E0` (word at `0x80350108`), role unknown.
/// - Observed: `mr r4,r3`, `addi r3,r1,8`, then `lfs f1..f4` from `+0x50`,
///   `+0x54`, `+0x58`, `+0x5C` and `lfs f5/f6` from `+0x48`/`+0x4C`;
///   `bl 0x801C1350(r1+8, f1..f6)`; `li r4,1` + `bl 0x801C9840(r1+8, 1)`.
///   The frame is `0x50`; the transform lives at `r1+8`.
///
/// # Arguments
/// * `this` - object holding the four aperture fields (`+0x50..+0x5C`) and
///   two depth fields (`+0x48`, `+0x4C`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be readable through `+0x5C`; the stack transform is guest-local
/// and must stay put until both calls return.
///
/// # Confidence
/// medium - every float load and both call shapes are literal; the meaning of
/// the six fields is inferred from the projection helper they feed.
pub unsafe fn build_and_install_matrix_802bf6c0(this: usize) {
    let obj802bf6c0 = Obj802bf6c0::at(this);
    let matrix = GuestLocal::at_frame(8, [0u8; 0x40]);
    let f1 = obj802bf6c0.unk_50();
    let f2 = obj802bf6c0.unk_54();
    let f3 = obj802bf6c0.unk_58();
    let f4 = obj802bf6c0.unk_5c();
    let f5 = obj802bf6c0.unk_48();
    let f6 = obj802bf6c0.unk_4c();
    let build = platform::guest_fn!(0x801C_1350, fn(u32, f32, f32, f32, f32, f32, f32));
    build(matrix.as_ptr() as u32, f1, f2, f3, f4, f5, f6);
    platform::call2(0x801C_9840, matrix.as_ptr() as u32, 1);
}

/// Scales a field pair by a projection factor and applies it to a target.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BFE20`.
/// - Address: `0x802BFE20`, extent `96` bytes, ending at `bclr 20,0` at
///   `0x802BFE80`; three zero words follow.
/// - Table: slot `8` of `0x803500E0` (word at `0x80350100`), role unknown.
/// - Observed: `bl 0x802BF060` yields the scale in `f1`; `f2 = +0x58`,
///   `f0 = +0x5C`, `f1 = +0x50`, `fmuls f3,f2,f4`, `fmuls f4,f0,f4`;
///   `r3 = r31` and `f2 = +0x54`, `f5 = +0x48`, `f6 = +0x4C` feed
///   `bl 0x80253C70(target, f1..f6)`.
///
/// # Arguments
/// * `this` - object holding the projection inputs at `+0x48..+0x5C`.
/// * `target` - destination passed through in `r4` and loaded into `r3` for
///   the final call.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be readable through `+0x5C`; `target` must be a live object for
/// `0x80253C70`.
///
/// # Confidence
/// medium - the load offsets and both calls are literal; the projection
/// factor's meaning is inferred from the callee.
pub unsafe fn apply_scaled_fields_802bfe20(this: usize, target: u32) {
    let obj802bf6c0 = Obj802bf6c0::at(this);
    let scale = platform::guest_fn!(0x802B_F060, fn() -> f32)();
    let f0 = obj802bf6c0.unk_5c();
    let f1 = obj802bf6c0.unk_50();
    let f3 = platform::fmuls(obj802bf6c0.unk_58() as f64, scale as f64);
    let f4 = platform::fmuls(f0 as f64, scale as f64);
    let f2 = obj802bf6c0.unk_54();
    let f5 = obj802bf6c0.unk_48();
    let f6 = obj802bf6c0.unk_4c();
    let apply = platform::guest_fn!(
        0x8025_3C70,
        fn(u32, f32, f32, f32, f32, f32, f32)
    );
    apply(target, f1, f2, f3, f4, f5, f6);
}
//
// # Phase 1.5 untabled bodies
//
// Lane P17 stages fifteen verified `main.dol` starts from
// `work/phase15/slices/s17.tsv` (`0x8026E0A0..0x802848A0`). They are reached
// only from the data words listed in each `# Original (untabled)` block, so
// they have no `functions.tsv` row and no ledger entry. Skips are recorded in
// `work/phase15/lane-P17.md`. The code below starts after this header and is
// independent of the promoted cluster above.

// ---------------------------------------------------------------------------
// Phase 1.5 lane P17 - slice s17 (0x8026E0A0..0x802848A0)
//
// Every entry below starts with `stwu r1` and is preceded by a `blr`, a branch
// or zero words; extents were measured by walking its listing to its own
// `bclr 20,0`. Skips are recorded in `work/phase15/lane-P17.md`.
// ---------------------------------------------------------------------------

/// Calls `addr` with no arguments and returns the `r3` result.
///
/// `platform::call0` discards its result, and these bodies need the manager
/// pointer it returns.
///
/// # Safety
/// Same as [`platform::call0`].
unsafe fn call0_u32(addr: usize) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn() -> u32);
    function()
}

/// Calls virtual slot `slot` of `object`'s vtable with `r3 = object`.
///
/// # Safety
/// `object` must be a live object whose first word is a vtable pointer.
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

/// Calls virtual slot `slot` of `object`'s vtable with `r3 = object`,
/// `r4 = a` and `r5 = b`.
///
/// # Safety
/// Same as [`vcall0`].
unsafe fn vcall2(object: u32, slot: u32, a: u32, b: u32) -> u32 {
    let vtable = platform::read_u32(object as usize);
    let method = platform::read_u32((vtable as u32).wrapping_add(slot as u32) as usize);
    platform::call3(method as usize, object, a, b)
}

/// Calls virtual slot `slot` of the secondary vtable word at
/// `object + table_word_offset`, with `r3 = object`.
///
/// # Safety
/// `object + table_word_offset` must hold a live vtable pointer.
unsafe fn vcall_at(object: u32, table_word_offset: u32, slot: u32) -> u32 {
    let vtable = RecVcallAtObject::at(object as usize).unk_0_by_1(table_word_offset as usize);
    let method = platform::read_u32((vtable as u32).wrapping_add(slot as u32) as usize);
    platform::call1(method as usize, object)
}

// ---------------------------------------------------------------------------
// 0x8026E0A0 - bounded read from the object's buffer
// ---------------------------------------------------------------------------

/// Copies at most the caller's byte count from the object's buffer at the
/// current cursor and returns the number of bytes copied.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026E0A0`; reached from the
///   data word at `0x8034EC44`.
/// - Address: `0x8026E0A0`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x8026E0F4`.
/// - Table: word at `0x8034EC44` (single pointer site in slice s17); role
///   inferred.
/// - Observed: `stwu r1,-0x10`; save `r31`; `r31 = r5`; `r6 = [this+0x1C]`
///   (cursor), `r0 = [this+0x18]` (end), `r0 = end - cursor`; `cmpl r5,r0`
///   and `ble` keeps `r5`, otherwise `r31 = r0`; `r3 = r4`, `r5 = r31`,
///   `r4 = cursor + [this+0x14]` (start); `bl 0x80004364`; return `r31`.
///
/// # Arguments
/// * `this` - reader with start/end/cursor words at `+0x14`/`+0x18`/`+0x1C`
///   (`r3`).
/// * `dst` - guest destination buffer (`r4`).
/// * `len` - requested byte count (`r5`).
///
/// # Returns
/// The number of bytes handed to `0x80004364`.
///
/// # Confidence
/// medium - the clamp, source address and call are literal; the reader role of
/// the three words comes from their use as start/end/cursor.
pub unsafe fn copy_clamped_bytes_8026e0a0(this: u32, dst: u32, len: u32) -> u32 {
    let obj8026e0a0 = Obj8026e0a0::at(this as usize);
    let start = obj8026e0a0.start();
    let end = obj8026e0a0.end();
    let cursor = obj8026e0a0.cursor();
    let available = end.wrapping_sub(cursor);
    let count = if len > available { available } else { len };
    platform::call3(
        0x8000_4364,
        dst,
        start.wrapping_add(cursor),
        count,
    );
    count
}

// ---------------------------------------------------------------------------
// 0x8026E1C0 - deleting destructor with no member body
// ---------------------------------------------------------------------------

/// Frees the object when the signed delete flag is positive and returns it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026E1C0`; reached from the
///   data word at `0x8034EC3C`.
/// - Address: `0x8026E1C0`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x8026E1FC`.
/// - Table: word at `0x8034EC3C` (single pointer site in slice s17); role
///   inferred (deleting-destructor slot).
/// - Observed: `stwu r1,-0x10`; `mflr r0`; `cmpi r3,0` and `beq` the epilogue;
///   `cmpi r4,0` and `ble` the epilogue; `bl 0x802B9280(this)`; epilogue
///   returns `r3 = this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted (`r3`).
/// * `deleting` - storage is released only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - both guards and the deallocator are literal; the slot role is
/// inferred.
pub unsafe fn free_if_flagged_8026e1c0(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8026F540 - attach a child element to its owner
// ---------------------------------------------------------------------------

/// Resolves the node returned by `0x8026DAA0`, finalises it through
/// `0x8026F480`, then stores the owner word at `+0xC4` and the owner's `+4`
/// word at `+0xCC`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026F540`; reached from the
///   data word at `0x8034EEFC`.
/// - Address: `0x8026F540`, extent `104` bytes, ending at the `bclr 20,0` at
///   `0x8026F5A4`.
/// - Table: word at `0x8034EEFC` (single pointer site in slice s17); role
///   inferred.
/// - Observed: `stwu r1,-0x10`; save `r31`/`r30`; `r31 = r4`, `r30 = r3`;
///   `r3 = this + 8`; `bl 0x8026DAA0`; on zero return `r3 = 0`; otherwise
///   `bl 0x8026F480` with the same `r4`; when the result is non-zero,
///   `stw r31,0xC4(r3)` and `[r30+4]` to `0xCC(r3)`; return the result.
///
/// # Arguments
/// * `this` - owner passed as `this + 8` to the lookup (`r3`).
/// * `arg4` - second word kept in `r4` for both calls and stored at `+0xC4`.
///
/// # Returns
/// The finalised node, or `0` when the lookup/finalise fails.
///
/// # Confidence
/// medium - the two calls, both stores and the null path are literal; the node
/// layout is inferred from the offsets.
pub unsafe fn attach_child_element_8026f540(this: u32, arg4: u32) -> u32 {
    let obj8026f540 = Obj8026f540::at(this as usize);
    let mut element = platform::call2(0x8026_DAA0, this.wrapping_add(8), arg4);
    if element != 0 {
        element = platform::call2(0x8026_F480, element, arg4);
    }
    if element != 0 {
        Obj8026f540Child::at(element as usize).set_owner(arg4);
        Obj8026f540Child::at(element as usize).set_unk_cc(obj8026f540.unk_4());
    }
    element
}

// ---------------------------------------------------------------------------
// 0x8026F5B0 - detach a child element
// ---------------------------------------------------------------------------

/// Clears the child's `+0xC4` owner word, calls its virtual `+0x08` slot with
/// `-1`, and removes it from the owner's list at `this + 8`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026F5B0`; reached from the
///   data word at `0x8034EF00`.
/// - Address: `0x8026F5B0`, extent `104` bytes, ending at the `bclr 20,0` at
///   `0x8026F614`.
/// - Table: word at `0x8034EF00` (single pointer site in slice s17); role
///   inferred.
/// - Observed: `stwu r1,-0x10`; save `r31`/`r30`; `r31 = r4`, `r30 = r3`;
///   `stw 0,0xC4(r4)`; when `r4 != 0`, load `r12 = [[r31]+8]`, `bcctr` with
///   `r3 = r31`, `r4 = -1`; then `r3 = r30 + 8`, `r4 = r31`,
///   `bl 0x8026DB00`.
///
/// # Arguments
/// * `this` - owner whose `+8` list drops the child (`r3`).
/// * `object` - child with a vtable at `+0x00`; null skips the calls (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the store, the virtual slot and the list call are literal; the
/// slot's meaning is inferred from the `-1` argument.
pub unsafe fn detach_child_element_8026f5b0(this: u32, object: u32) {
    let object_view = Obj8026f540Child::at(object as usize);
    object_view.set_owner(0);
    if object != 0 {
        vcall1(object, 0x08, 0xFFFF_FFFF);
        platform::call2(0x8026_DB00, this.wrapping_add(8), object);
    }
}

// ---------------------------------------------------------------------------
// 0x8026F650 - deleting destructor with no member body
// ---------------------------------------------------------------------------

/// Frees the object when the signed delete flag is positive and returns it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026F650`; reached from the
///   data word at `0x8034EEF8`.
/// - Address: `0x8026F650`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x8026F68C`.
/// - Table: word at `0x8034EEF8` (single pointer site in slice s17); role
///   inferred.
/// - Observed: `stwu r1,-0x10`; `mflr r0`; `cmpi r3,0` and `beq` the epilogue;
///   `cmpi r4,0` and `ble` the epilogue; `bl 0x802B9280(this)`; epilogue
///   returns `r3 = this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted (`r3`).
/// * `deleting` - storage is released only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - identical instruction sequence to [`free_if_flagged_8026e1c0`]; every guard and
/// call is literal.
pub unsafe fn free_if_flagged_8026f650(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8026F980 - construct a child object under the owner
// ---------------------------------------------------------------------------

/// Checks the owner's `+0x1D8` enable byte and the `0x178` minimum size, then
/// constructs the child at `object` with the `0x8035EF08` vtable and two
/// caller words.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026F980`; reached from the
///   data word at `0x8034EF80`.
/// - Address: `0x8026F980`, extent `184` bytes, ending at the `bclr 20,0` at
///   `0x8026FA34`.
/// - Table: word at `0x8034EF80` (single pointer site in slice s17); role
///   inferred.
/// - Observed: `stwu r1,-0x20`; save `r31`/`r30`/`r29`; `r8 = owner`,
///   `r29 = object`, `r30 = r6`, `r31 = r7`; `lbz [owner+0x1D8]` and `beq`
///   returns `0`; `cmpli size,0x178` and `blt` returns `0`; when `object != 0`,
///   `bl 0x8022AA60(object, owner+0x14C, 1, 0)`; store `0x8035EF08` at `+0`,
///   `r30` at `+0x170`, `r31` at `+0x174`; if `[object+4] != 0`,
///   `bl 0x8022B150(object, r30, 0)`; return `object`.
///
/// # Arguments
/// * `owner` - object whose `+0x1D8` byte gates construction (`r3`).
/// * `object` - child storage to initialise (`r4`).
/// * `size` - storage size, compared unsigned with `0x178` (`r5`).
/// * `arg6` - stored at `+0x170` and forwarded (`r6`).
/// * `arg7` - stored at `+0x174` (`r7`).
///
/// # Returns
/// `object` on success, `0` when the gates fail.
///
/// # Confidence
/// medium - the gates, constructor call, vtable literal and stores are literal;
/// the constructor's role is inferred from the vtable store.
pub unsafe fn construct_child_object_8026f980(
    owner: u32,
    object: u32,
    size: u32,
    arg6: u32,
    arg7: u32,
) -> u32 {
    let owner_view = Obj8026f980::at(owner as usize);
    let object_view = Obj8026f980Child::at(object as usize);
    if owner_view.enabled() == 0 {
        return 0;
    }
    if size < 0x178 {
        return 0;
    }
    if object != 0 {
        platform::call4(
            0x8022_AA60,
            object,
            owner.wrapping_add(0x14C),
            1,
            0,
        );
        object_view.set_vtable_ptr(0x8034_EF08);
        object_view.set_range_min(arg6);
        object_view.set_range_size(arg7);
        if object_view.unk_4() != 0 {
            platform::call3(0x8022_B150, object, arg6, 0);
        }
    }
    object
}

// ---------------------------------------------------------------------------
// 0x802715D0 - enable an entry under the sound manager
// ---------------------------------------------------------------------------

/// Takes and releases the manager lock around enabling the entry at
/// `this + 0xC0` and setting the `+0xCD` flag.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802715D0`; reached from the
///   data word at `0x8034EFA4`.
/// - Address: `0x802715D0`, extent `112` bytes, ending at the `bclr 20,0` at
///   `0x8027163C`.
/// - Table: word at `0x8034EFA4` (single pointer site in slice s17); role
///   inferred.
/// - Observed: `stwu r1,-0x10`; save `r31`/`r30`; `r30 = this`; `bl 0x8027B5F0`
///   then `bl 0x801B2E60(manager+0x354)`; `r31 = this` and, when `this != 0`,
///   `r31 = this + 0xC0`; `bl 0x8027B5F0`, `bl 0x8027BA20(manager, r31)`;
///   `stb 1,0xCD(this)`; `bl 0x8027B5F0`, `bl 0x801B2F40(manager+0x354)`;
///   `li r3,1`.
///
/// # Arguments
/// * `this` - entry whose `+0xC0` sub-object is enabled; null is accepted
///   (`r3`).
///
/// # Returns
/// `1`.
///
/// # Confidence
/// medium - the lock/unlock pair, payload address and flag store are literal;
/// the manager's meaning is inferred from the `+0x354` lock object.
pub unsafe fn enable_locked_entry_802715d0(this: u32) -> u32 {
    let obj802715d0 = Obj802715d0::at(this as usize);
    let manager = call0_u32(0x8027_B5F0);
    platform::call1(0x801B_2E60, manager.wrapping_add(0x354));
    let target = if this != 0 {
        this.wrapping_add(0xC0)
    } else {
        0
    };
    let manager = call0_u32(0x8027_B5F0);
    platform::call2(0x8027_BA20, manager, target);
    obj802715d0.set_entry_enabled(1);
    let manager = call0_u32(0x8027_B5F0);
    platform::call1(0x801B_2F40, manager.wrapping_add(0x354));
    1
}

// ---------------------------------------------------------------------------
// 0x80272440 - destructor that releases the base then optionally frees
// ---------------------------------------------------------------------------

/// Releases through `0x8027FD90`, then frees the object when the delete flag is
/// positive, and returns the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80272440`; reached from the
///   data word at `0x8034F040`.
/// - Address: `0x80272440`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x80272494`.
/// - Table: word at `0x8034F040` (single pointer site in slice s17); role
///   inferred.
/// - Observed: `stwu r1,-0x10`; save `r31`/`r30`; `r30 = this`, `r31 = r4`;
///   when `this != 0`, `r4 = 0`, `bl 0x8027FD90(this)`; `cmpi r31,0` and `ble`
///   skips `bl 0x802B9280(this)`; epilogue returns `this`.
///
/// # Arguments
/// * `this` - object to release; null is accepted (`r3`).
/// * `deleting` - storage is released only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - both gates and the two calls are literal; `0x8027FD90`'s purpose
/// is inferred.
pub unsafe fn release_base_and_free_80272440(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8027_FD90, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80275000 - deleting destructor with no member body
// ---------------------------------------------------------------------------

/// Frees the object when the signed delete flag is positive and returns it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80275000`; reached from the
///   data word at `0x8034F068`.
/// - Address: `0x80275000`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x8027503C`.
/// - Table: word at `0x8034F068` (single pointer site in slice s17); role
///   inferred.
/// - Observed: `stwu r1,-0x10`; `mflr r0`; `cmpi r3,0` and `beq` the epilogue;
///   `cmpi r4,0` and `ble` the epilogue; `bl 0x802B9280(this)`; epilogue
///   returns `r3 = this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted (`r3`).
/// * `deleting` - storage is released only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - identical instruction sequence to [`free_if_flagged_8026e1c0`]; every guard and
/// call is literal.
pub unsafe fn free_if_flagged_80275000(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x802752C0 - initialise a 0x40-byte record looked up through the owner
// ---------------------------------------------------------------------------

/// Looks up a record through `0x8026DAA0` and, on success, zero-initialises its
/// fields and sets the `0x1C`/`0x1D` flags.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802752C0`; reached from the
///   data word at `0x8034F0AC`.
/// - Address: `0x802752C0`, extent `108` bytes, ending at the `bclr 20,0` at
///   `0x80275328`.
/// - Table: word at `0x8034F0AC` (single pointer site in slice s17); role
///   inferred.
/// - Observed: `stwu r1,-0x10`; `cmpli r4,0x28` and `bne` returns `0`;
///   `r3 = this + 8`, `bl 0x8026DAA0`; on zero return `0`; then
///   `[rec+0x18]=0`, `[rec+0x1C]=1`, `[rec+0x1D]=0x80`, `[rec+0x1E]=0`,
///   `[rec+0x20]=0`, `[rec+0x24]=0`; return `rec`.
///
/// # Arguments
/// * `this` - owner whose `+8` lookup table is used (`r3`).
/// * `arg4` - selector, accepted only when `0x28` (`r4`).
///
/// # Returns
/// The record when the selector matches and the lookup succeeds, else `0`.
///
/// # Confidence
/// medium - the selector test, every store and the return paths are literal;
/// the record layout is inferred from the offsets.
pub unsafe fn init_lookup_record_802752c0(this: u32, arg4: u32) -> u32 {
    if arg4 != 0x28 {
        return 0;
    }
    let record = platform::call2(0x8026_DAA0, this.wrapping_add(8), arg4);
    let record_view = Obj802752c0::at(record as usize);
    if record == 0 {
        return 0;
    }
    record_view.set_unk_18(0);
    record_view.set_unk_1c(1);
    record_view.set_unk_1d(0x80);
    record_view.set_unk_1e(0);
    record_view.set_unk_20(0);
    record_view.set_unk_24(0);
    record
}

// ---------------------------------------------------------------------------
// 0x80275350 - destructor that releases the +0xC member
// ---------------------------------------------------------------------------

/// Releases the `this + 0xC` member through `0x80229030`, then frees the object
/// when the delete flag is positive, and returns the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80275350`; reached from the
///   data word at `0x8034F088`.
/// - Address: `0x80275350`, extent `96` bytes, ending at the `bclr 20,0` at
///   `0x802753AC`.
/// - Table: word at `0x8034F088` (single pointer site in slice s17); role
///   inferred.
/// - Observed: `stwu r1,-0x10`; save `r31`/`r30`; `r31 = r4`, `r30 = r3`;
///   when `this != 0`, `addic. r3,this,0xC` (the member null test) guards
///   `bl 0x80229030(member, 0)`; `cmpi r31,0` and `ble` skips
///   `bl 0x802B9280(this)`; epilogue returns `this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted (`r3`).
/// * `deleting` - storage is released only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - the member null test, both calls and the delete guard are literal;
/// the member at `+0xC` is inferred to be an owned object.
pub unsafe fn release_member_and_free_80275350(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        let member = this.wrapping_add(0x0C);
        if member != 0 {
            platform::call2(0x8022_9030, member, 0);
        }
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8027D330 - set the index byte and optional dirty flag
// ---------------------------------------------------------------------------

/// Stores the index byte at `+0x107`, sets `+0x109` when the value is
/// non-zero, then refreshes through `0x8027ED20` under the manager lock.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8027D330`; reached from the
///   data word at `0x8034F1B4`.
/// - Address: `0x8027D330`, extent `104` bytes, ending at the `bclr 20,0` at
///   `0x8027D394`.
/// - Table: word at `0x8034F1B4` (single pointer site in slice s17); role
///   inferred.
/// - Observed: `stwu r1,-0x10`; save `r31`/`r30`; `r31 = r4`, `r30 = this`;
///   `bl 0x8027B5F0`, `bl 0x801B2E60(manager+0x354)`; `stb r31,0x107(this)`;
///   when `r31 != 0` store `1` at `+0x109`; `bl 0x8027ED20(this, r31)`;
///   `bl 0x8027B5F0`, `bl 0x801B2F40(manager+0x354)`.
///
/// # Arguments
/// * `this` - entry receiving the index and flag (`r3`).
/// * `value` - byte stored at `+0x107`; non-zero also sets `+0x109` (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the stores, the conditional flag and the lock pair are literal; the
/// refresh call's role is inferred.
pub unsafe fn set_index_and_refresh_8027d330(this: u32, value: i32) {
    let obj8027d330 = Obj8027d330::at(this as usize);
    let manager = call0_u32(0x8027_B5F0);
    platform::call1(0x801B_2E60, manager.wrapping_add(0x354));
    obj8027d330.set_index(value as u8);
    if value != 0 {
        obj8027d330.set_unk_109(1);
    }
    platform::call2(0x8027_ED20, this, value as u32);
    let manager = call0_u32(0x8027_B5F0);
    platform::call1(0x801B_2F40, manager.wrapping_add(0x354));
}

// ---------------------------------------------------------------------------
// 0x8027F0A0 - mark the owner and dispatch the object's virtual slots
// ---------------------------------------------------------------------------

/// Sets the owner's `+0x105` byte, then walks the object's virtual slots
/// `+0x54`, `+0x28`, and `+0x4C`/`+0x48` depending on the slot results.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8027F0A0`; reached from the
///   data word at `0x8034F214`.
/// - Address: `0x8027F0A0`, extent `168` bytes, ending at the `bclr 20,0` at
///   `0x8027F144`.
/// - Table: word at `0x8034F214` (single pointer site in slice s17); role
///   inferred.
/// - Observed: `stwu r1,-0x10`; save `r31`; `r4 = [this+0x10]`, `stb 1,0x105`;
///   `r3 = [this+0x14]`; when non-zero call slot `+0x54` with `r4` still the
///   owner word; on non-zero call slot `+0x28`; on non-zero call slot `+0x4C`
///   with `r4 = 0`, `r5 = 0`, else slot `+0x48` (all with `r4 = owner`).
///
/// # Arguments
/// * `this` - controller holding the owner at `+0x10` and the object at `+0x14`
///   (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every slot offset, the `r4` pass-through and the `+0x105` store are
/// literal; the slot roles are inferred from the call order.
pub unsafe fn dispatch_virtual_slots_8027f0a0(this: u32) {
    let obj8027f0a0 = Obj8027f0a0::at(this as usize);
    let owner = obj8027f0a0.owner();
    let owner_view = Obj8027f0a0Owner::at(owner as usize);
    owner_view.set_unk_105(1);
    let object = obj8027f0a0.object();
    if object != 0 {
        if vcall1(object, 0x54, owner) != 0 {
            if vcall0(obj8027f0a0.object(), 0x28) != 0 {
                vcall2(obj8027f0a0.object(), 0x4C, 0, 0);
            } else {
                vcall0(obj8027f0a0.object(), 0x48);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80283E80 - deleting destructor with no member body
// ---------------------------------------------------------------------------

/// Frees the object when the signed delete flag is positive and returns it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80283E80`; reached from the
///   data word at `0x8034F2D8`.
/// - Address: `0x80283E80`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x80283EBC`.
/// - Table: word at `0x8034F2D8` (single pointer site in slice s17); role
///   inferred.
/// - Observed: `stwu r1,-0x10`; `mflr r0`; `cmpi r3,0` and `beq` the epilogue;
///   `cmpi r4,0` and `ble` the epilogue; `bl 0x802B9280(this)`; epilogue
///   returns `r3 = this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted (`r3`).
/// * `deleting` - storage is released only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - identical instruction sequence to [`free_if_flagged_8026e1c0`]; every guard and
/// call is literal.
pub unsafe fn free_if_flagged_80283e80(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x802848A0 - enable an entry under the sound manager
// ---------------------------------------------------------------------------

/// Takes and releases the manager lock around enabling the entry at
/// `this + 0xC0` and setting the `+0xCD` flag.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802848A0`; reached from the
///   data word at `0x8034F2DC`.
/// - Address: `0x802848A0`, extent `112` bytes, ending at the `bclr 20,0` at
///   `0x8028490C`.
/// - Table: word at `0x8034F2DC` (single pointer site in slice s17); role
///   inferred.
/// - Observed: `stwu r1,-0x10`; save `r31`/`r30`; `r30 = this`; `bl 0x8027B5F0`
///   then `bl 0x801B2E60(manager+0x354)`; `r31 = this` and, when `this != 0`,
///   `r31 = this + 0xC0`; `bl 0x8027B5F0`, `bl 0x8027BA20(manager, r31)`;
///   `stb 1,0xCD(this)`; `bl 0x8027B5F0`, `bl 0x801B2F40(manager+0x354)`;
///   `li r3,1`.
///
/// # Arguments
/// * `this` - entry whose `+0xC0` sub-object is enabled; null is accepted
///   (`r3`).
///
/// # Returns
/// `1`.
///
/// # Confidence
/// medium - identical instruction sequence to [`enable_locked_entry_802715d0`]; the lock pair,
/// payload address and flag store are literal.
pub unsafe fn enable_locked_entry_802848a0(this: u32) -> u32 {
    let obj802848a0 = Obj802848a0::at(this as usize);
    let manager = call0_u32(0x8027_B5F0);
    platform::call1(0x801B_2E60, manager.wrapping_add(0x354));
    let target = if this != 0 {
        this.wrapping_add(0xC0)
    } else {
        0
    };
    let manager = call0_u32(0x8027_B5F0);
    platform::call2(0x8027_BA20, manager, target);
    obj802848a0.set_unk_cd(1);
    let manager = call0_u32(0x8027_B5F0);
    platform::call1(0x801B_2F40, manager.wrapping_add(0x354));
    1
}
// ---------------------------------------------------------------------------
// Phase 1.5 lane P16 - slice s16 (0x8026A750..0x8026DEA0)
//
// These bodies are pointer-table targets with no functions.tsv row, so they
// are transcribed here rather than promoted. They keep their
// `# Original (untabled)` block, their `fn_<address>` names and no ledger row,
// `generated.rs` adapter or `#[no_mangle]` symbol. Eight of them
// (0x8026A750..0x8026BB60) sit in the class vtables documented in
// crate::resource::archive (0x8034EAF0, 0x8034EB40, 0x8034EB70): slot 0 is
// the deleting destructor, slot 1 the size/refresh writer and slot 3 the
// two-state property writer. The rest of each run is still untranslated.
// ---------------------------------------------------------------------------

/// Measures the `+0x2C` property block against the `+0x10` buffer and moves the
/// measured pair through it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026A750`.
/// - Address: `0x8026A750`, extent `180` bytes, ending at `bclr 20,0` at
///   `0x8026A800`.
/// - Table: slot `1` of `0x8034EAF8` (word at `0x8034EAFC`), in the six-method
///   class vtable whose header is `0x8034EAF0`; role inferred.
/// - Observed: `bl 0x801A8400(this+0x2C)` then `(result + 135) & ~0x1F`; the
///   `+0x10` word is dereferenced at `+0x1C` (`end - begin`) and the aligned
///   size must not exceed it; `bl 0x80265330(this+0x10, &r1+0xC, &r1+0x8)`,
///   `bl 0x801A8410(this+0x2C)`, `bl 0x80265390(this+0x10, r4, r5)`,
///   `bl 0x801A8400(this+0x2C)`, `stb 1,0xC(this)`, and a `neg`/`or`/`rlwinm
///   1,31,31` test returns whether the measured value was non-zero.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag, the `+0x10` buffer and the
///   `+0x2C` property block; no other incoming register is read.
///
/// # Returns
/// `1` when `0x801A8410` returned non-zero, otherwise `0`; `0` early when the
/// aligned requirement exceeds the buffer's remaining size.
///
/// # Safety
/// `this` must be live; `+0x2C` must be a property block understood by
/// `0x801A8400`/`0x801A8410`, and a non-null `+0x10` must point at a buffer
/// with a readable `+0x1C` end word.
///
/// # Confidence
/// medium - every call target, offset, alignment and the boolean test are
/// literal; the property system and the role of the returned bit are inferred.
pub unsafe fn init_effect_in_buffer_8026a750(this: usize) -> u32 {
    let obj8026a750 = Obj8026a750::at(this);
    let first = platform::call1(0x801A_8400, (this + 0x2C) as u32);
    let field = obj8026a750.buffer();
    let field_view = Obj8026a750Field::at(field as usize);
    let required = first.wrapping_add(135) & !0x1F;
    let available = if field == 0 {
        0
    } else {
        field_view.end().wrapping_sub(field)
    };
    if required > available {
        return 0;
    }
    let high = GuestLocal::at_frame_unwritten(0x0C, 0u32);
    let low = GuestLocal::at_frame_unwritten(0x08, 0u32);
    platform::call3(
        0x8026_5330,
        (this + 0x10) as u32,
        high.as_ptr() as u32,
        low.as_ptr() as u32,
    );
    let measured = platform::call1(0x801A_8410, (this + 0x2C) as u32);
    platform::call3(
        0x8026_5390,
        (this + 0x10) as u32,
        read_u32(high.as_ptr() as usize),
        read_u32(low.as_ptr() as usize),
    );
    platform::call1(0x801A_8400, (this + 0x2C) as u32);
    obj8026a750.set_unk_c(1);
    (measured != 0) as u32
}

/// Applies a three-word property record to the `+0x2C` block when the `+0x0C`
/// flag is set and `r8` is not `2`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026AA30`.
/// - Address: `0x8026AA30`, extent `88` bytes, ending at `bclr 20,0` at
///   `0x8026AA84`.
/// - Table: slot `3` of `0x8034EAF8` (word at `0x8034EB04`), in the
///   `0x8034EAF0` vtable; role inferred.
/// - Observed: `lbz r0,0xC(this)` and `cmpi r8,2` both return early; the three
///   words at `r5` are copied to `r1+8..+0x10`, then
///   `bl 0x801A88B0(&r1+8, this+0x2C)`.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag and the `+0x2C` property block.
/// * `_r4` - incoming `r4`; overwritten with `this` before it is read.
/// * `source` - `r5`, three-word record copied to the stack.
/// * `_r6`, `_r7` - unused incoming registers.
/// * `selector` - `r8`; the value `2` suppresses the update.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this + 0x2C` must be the property block `0x801A88B0` expects and
/// `source` must be readable for three words.
///
/// # Confidence
/// medium - both guards, the copy and the call target are literal; the meaning
/// of the `r8 == 2` selector is inferred.
pub unsafe fn process_effect_channels_8026aa30(
    this: usize,
    _r4: u32,
    source: usize,
    _r6: u32,
    _r7: u32,
    selector: i32,
) {
    let source_view = Obj8026aa30Source::at(source);
    let obj8026aa30 = Obj8026aa30::at(this);
    if obj8026aa30.enabled() == 0 {
        return;
    }
    if selector == 2 {
        return;
    }
    let buffer = GuestLocal::at_frame(0x08, [0u32; 3]);
    let base = buffer.as_ptr() as usize;
    let base_view = Obj8026aa30Base::at(base);
    base_view.set_unk_0(source_view.unk_0());
    base_view.set_unk_4(source_view.unk_4());
    base_view.set_unk_8(source_view.unk_8());
    platform::call2(0x801A_88B0, base as u32, (this + 0x2C) as u32);
}

/// Deleting destructor: installs vtable `0x8034EAF0`, runs its `+0x10` and
/// `+0x20` slots, and frees when the delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026AA90`.
/// - Address: `0x8026AA90`, extent `124` bytes, ending at `bclr 20,0` at
///   `0x8026AB08`.
/// - Table: slot `0` of `0x8034EAF8` (word at `0x8034EAF8`), the deleting
///   destructor of the vtable whose header is `0x8034EAF0`.
/// - Observed: `cmpi r3,0` guards the body; `stw 0x8034EAF0,0(r3)`; the literal
///   table's `+0x10` slot runs with `r3 = this`; then `lwz r12,0(this)` and its
///   `+0x20` slot run with `r3 = this`; a signed `ble` on `r4` skips
///   `bl 0x802B9280(this)`; `mr r3,this`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null.
/// * `flags` - `r4`; values above zero request the heap release.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be a live object of the class whose vtable is
/// `0x8034EAF0`, and a positive `flags` must denote a heap allocation
/// `0x802B9280` can release.
///
/// # Confidence
/// medium - the vtable word, both slots, the sign test and the free call are
/// literal; the class is identified only by the vtable it installs.
pub unsafe fn destroy_object_8026aa90(this: usize, flags: i32) -> u32 {
    if this != 0 {
        write_u32(this, 0x8034_EAF0);
        let first = Dat8034eaf0::at(0x8034_EAF0).unk_10() as usize;
        platform::call1(first, this as u32);
        let vtable = read_u32(this) as usize;
        let second = read_u32(vtable + crate::game::vslot::NW4R_SND_FX_CHORUS_RELEASE_WORK_BUFFER) as usize;
        platform::call1(second, this as u32);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Applies a property record to one of two blocks when the `+0x0C` flag is set
/// and the `r8` selector agrees with the `+0x10` state.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026AFD0`.
/// - Address: `0x8026AFD0`, extent `160` bytes, ending at `bclr 20,0` at
///   `0x8026B06C`.
/// - Table: slot `3` of `0x8034EB20` (word at `0x8034EB2C`), role unknown.
/// - Observed: `lbz r0,0xC(this)` guards; `(r8-2)` goes through
///   `cntlzw`/`rlwinm 27,5,31` to build `1` only when `r8 == 2`; a signed `cmp`
///   against the `+0x10` word must match; when the state is `1` four words are
///   copied to `r1+0x18` and `bl 0x801A93F0(&r1+0x18, this+0xD0)`; otherwise
///   three words go to `r1+8` and `bl 0x801A88B0(&r1+8, this+0x30)`.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag, the `+0x10` state and both
///   property blocks.
/// * `_r4` - incoming `r4`; overwritten with `this` before it is read.
/// * `source` - `r5`, three- or four-word record copied to the stack.
/// * `_r6`, `_r7` - unused incoming registers.
/// * `selector` - `r8`; `2` selects the four-word/`+0xD0` path.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `source` must be readable for the selected word count and the chosen
/// `+0x30`/`+0xD0` block must accept the callee.
///
/// # Confidence
/// medium - the selector idiom, equality gate, copy sizes and call targets are
/// literal; the property system's meaning is inferred.
pub unsafe fn process_effect_channels_8026afd0(
    this: usize,
    _r4: u32,
    source: usize,
    _r6: u32,
    _r7: u32,
    selector: i32,
) {
    let obj8026afd0 = Obj8026afd0::at(this);
    if obj8026afd0.unk_c() == 0 {
        return;
    }
    let state = obj8026afd0.state();
    let desired = if selector == 2 { 1 } else { 0 };
    if desired != state {
        return;
    }
    let buffer = GuestLocal::at_frame_unwritten(0x08, [0u32; 8]);
    let base = buffer.as_ptr() as usize;
    if state == 1 {
        for lane in 0..4 {
            Obj8026afd0Base::at(base).set_unk_10_by_4(lane, Obj8026afd0Source::at(source).unk_0_by_4(lane));
        }
        platform::call2(0x801A_93F0, (base + 0x10) as u32, (this + 0xD0) as u32);
    } else {
        for lane in 0..3 {
            Obj8026afd0Base::at(base).set_unk_0_by_4(lane, Obj8026afd0Source::at(source).unk_0_by_4(lane));
        }
        platform::call2(0x801A_88B0, base as u32, (this + 0x30) as u32);
    }
}

/// Applies a three-word property record to the `+0x30` block when the `+0x0C`
/// flag is set and `r8` is not `2`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026B560`.
/// - Address: `0x8026B560`, extent `88` bytes, ending at `bclr 20,0` at
///   `0x8026B5B4`.
/// - Table: slot `3` of `0x8034EB48` (word at `0x8034EB54`), in the
///   `0x8034EB40` vtable; role inferred.
/// - Observed: the same body as [`process_effect_channels_8026aa30`], with the property block at
///   `this+0x2C` and the call target `0x801A5C10`.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag and the `+0x2C` property block.
/// * `_r4` - incoming `r4`; overwritten with `this` before it is read.
/// * `source` - `r5`, three-word record copied to the stack.
/// * `_r6`, `_r7` - unused incoming registers.
/// * `selector` - `r8`; the value `2` suppresses the update.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same as [`process_effect_channels_8026aa30`].
///
/// # Confidence
/// medium - the body is literal and matches the `0x8026AA30` sibling apart from
/// the callee; the selector's meaning is inferred.
pub unsafe fn process_effect_channels_8026b560(
    this: usize,
    _r4: u32,
    source: usize,
    _r6: u32,
    _r7: u32,
    selector: i32,
) {
    let source_view = Obj8026b560Source::at(source);
    let obj8026aa30 = Obj8026aa30::at(this);
    if obj8026aa30.enabled() == 0 {
        return;
    }
    if selector == 2 {
        return;
    }
    let buffer = GuestLocal::at_frame(0x08, [0u32; 3]);
    let base = buffer.as_ptr() as usize;
    let base_view = Obj8026b560::at(base);
    base_view.set_unk_0(source_view.unk_0());
    base_view.set_unk_4(source_view.unk_4());
    base_view.set_unk_8(source_view.unk_8());
    platform::call2(0x801A_5C10, base as u32, (this + 0x2C) as u32);
}

/// Deleting destructor: installs vtable `0x8034EB40`, runs its `+0x10` and
/// `+0x20` slots, and frees when the delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026B5C0`.
/// - Address: `0x8026B5C0`, extent `124` bytes, ending at `bclr 20,0` at
///   `0x8026B638`.
/// - Table: slot `0` of `0x8034EB48` (word at `0x8034EB48`), the deleting
///   destructor of the vtable whose header is `0x8034EB40`.
/// - Observed: byte-identical to [`destroy_object_8026aa90`] apart from the installed
///   vtable word `0x8034EB40`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null.
/// * `flags` - `r4`; values above zero request the heap release.
///
/// # Returns
/// `this`.
///
/// # Safety
/// Same as [`destroy_object_8026aa90`], with the `0x8034EB40` vtable.
///
/// # Confidence
/// medium - the body is literal and matches the `0x8026AA90` sibling; the class
/// is identified only by its vtable.
pub unsafe fn destroy_object_8026b5c0(this: usize, flags: i32) -> u32 {
    if this != 0 {
        write_u32(this, 0x8034_EB40);
        let first = Dat8034eb40::at(0x8034_EB40).unk_10() as usize;
        platform::call1(first, this as u32);
        let vtable = read_u32(this) as usize;
        let second = read_u32(vtable + crate::game::vslot::NW4R_SND_FX_DELAY_RELEASE_WORK_BUFFER) as usize;
        platform::call1(second, this as u32);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Measures the `+0x2C` property block against the `+0x10` buffer and moves the
/// measured pair through it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026B240`.
/// - Address: `0x8026B240`, extent `180` bytes, ending at `bclr 20,0` at
///   `0x8026B2F0`.
/// - Table: slot `1` of `0x8034EB48` (word at `0x8034EB4C`), in the
///   `0x8034EB40` vtable; role inferred.
/// - Observed: the same body as [`init_effect_in_buffer_8026a750`], with the property block at
///   `this+0x2C` measured by `0x801A55C0`/`0x801A55F0` instead of
///   `0x801A8400`/`0x801A8410`.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag, the `+0x10` buffer and the
///   `+0x2C` property block.
///
/// # Returns
/// `1` when `0x801A55F0` returned non-zero, otherwise `0`; `0` early when the
/// aligned requirement exceeds the buffer's remaining size.
///
/// # Safety
/// Same as [`init_effect_in_buffer_8026a750`], with the `0x801A55C0`/`0x801A55F0` pair.
///
/// # Confidence
/// medium - the body is literal and matches the `0x8026A750` sibling apart from
/// the property callees; the property system is inferred.
pub unsafe fn init_effect_in_buffer_8026b240(this: usize) -> u32 {
    let obj8026a750 = Obj8026a750::at(this);
    let first = platform::call1(0x801A_55C0, (this + 0x2C) as u32);
    let field = obj8026a750.buffer();
    let field_view = Obj8026a750Field::at(field as usize);
    let required = first.wrapping_add(135) & !0x1F;
    let available = if field == 0 {
        0
    } else {
        field_view.end().wrapping_sub(field)
    };
    if required > available {
        return 0;
    }
    let high = GuestLocal::at_frame_unwritten(0x0C, 0u32);
    let low = GuestLocal::at_frame_unwritten(0x08, 0u32);
    platform::call3(
        0x8026_5330,
        (this + 0x10) as u32,
        high.as_ptr() as u32,
        low.as_ptr() as u32,
    );
    let measured = platform::call1(0x801A_55F0, (this + 0x2C) as u32);
    platform::call3(
        0x8026_5390,
        (this + 0x10) as u32,
        read_u32(high.as_ptr() as usize),
        read_u32(low.as_ptr() as usize),
    );
    platform::call1(0x801A_55C0, (this + 0x2C) as u32);
    obj8026a750.set_unk_c(1);
    (measured != 0) as u32
}

/// Applies a property record to one of two blocks when the `+0x0C` flag is set
/// and the `r8` selector agrees with the `+0x10` state.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026BB60`.
/// - Address: `0x8026BB60`, extent `160` bytes, ending at `bclr 20,0` at
///   `0x8026BBFC`.
/// - Table: slot `3` of `0x8034EB70` (word at `0x8034EB7C`), role unknown.
/// - Observed: the same selector/equality body as [`process_effect_channels_8026afd0`]; the
///   four-word path copies to `r1+0x18` and calls `0x801A6580(&r1+0x18,
///   this+0x88)`, the three-word path calls `0x801A5C10(&r1+8, this+0x30)`.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag, the `+0x10` state and both
///   property blocks.
/// * `_r4` - incoming `r4`; overwritten with `this` before it is read.
/// * `source` - `r5`, three- or four-word record copied to the stack.
/// * `_r6`, `_r7` - unused incoming registers.
/// * `selector` - `r8`; `2` selects the four-word/`+0x88` path.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same as [`process_effect_channels_8026afd0`], with the `+0x88` block in the four-word path.
///
/// # Confidence
/// medium - the selector idiom, equality gate, copy sizes and call targets are
/// literal; the property system's meaning is inferred.
pub unsafe fn apply_state_property_record_8026bb60(
    this: usize,
    _r4: u32,
    source: usize,
    _r6: u32,
    _r7: u32,
    selector: i32,
) {
    let obj8026afd0 = Obj8026afd0::at(this);
    if obj8026afd0.unk_c() == 0 {
        return;
    }
    let state = obj8026afd0.state();
    let desired = if selector == 2 { 1 } else { 0 };
    if desired != state {
        return;
    }
    let buffer = GuestLocal::at_frame_unwritten(0x08, [0u32; 8]);
    let base = buffer.as_ptr() as usize;
    if state == 1 {
        for lane in 0..4 {
            Obj8026bb60Base::at(base).set_unk_10_by_4(lane, Obj8026bb60Source::at(source).unk_0_by_4(lane));
        }
        platform::call2(0x801A_6580, (base + 0x10) as u32, (this + 0x88) as u32);
    } else {
        for lane in 0..3 {
            Obj8026bb60Base::at(base).set_unk_0_by_4(lane, Obj8026bb60Source::at(source).unk_0_by_4(lane));
        }
        platform::call2(0x801A_5C10, base as u32, (this + 0x30) as u32);
    }
}

/// Resolves two keyed records and returns the `+0x108` word plus the two
/// selected offsets.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026DEA0`.
/// - Address: `0x8026DEA0`, extent `176` bytes, ending at `bclr 20,0` at
///   `0x8026DF4C`.
/// - Table: slot `1` of `0x8034EC98` (word at `0x8034EC9C`), role unknown.
/// - Observed: `bl 0x80275840(this, r4, 0, &r1+8)`; the word at `r1+8` then
///   feeds `bl 0x80275800(this, key, &r1+0x28)`; the words at `r1+8`/`r1+0xC`
///   feed `bl 0x80275810(this, key, second, &r1+0x10)`; each non-zero return is
///   required; `lwz r0,0x2C(r1)` must be zero or the body returns `0`;
///   otherwise `r3 = *(this+0x108) + *(r1+0x30) + *(r1+0x14)`.
///
/// # Arguments
/// * `this` - object owning the `+0x108` base word.
/// * `key` - `r4`, forwarded to the three lookup helpers.
///
/// # Returns
/// `this->+0x108` plus the two resolved offsets, or `0` when a lookup fails or
/// the presence word at `r1+0x2C` is non-zero.
///
/// # Safety
/// `this` must be live and the three `0x802758xx` helpers must accept the
/// record shapes they are given; the stack outputs are guest memory.
///
/// # Confidence
/// medium - the call order, stack slots, guards and the final sum are literal;
/// the record format and the meaning of the key are inferred.
pub unsafe fn resolve_keyed_offsets_8026dea0(this: usize, key: u32) -> u32 {
    let obj8026dea0 = Obj8026dea0::at(this);
    let header = GuestLocal::at_frame_unwritten(0x08, [0u32; 2]);
    let inner = GuestLocal::at_frame_unwritten(0x28, [0u32; 3]);
    let third = GuestLocal::at_frame_unwritten(0x10, 0u32);
    let head = header.as_ptr() as usize;
    let head_view = Obj8026dea0Head::at(head);
    let inner_ptr = inner.as_ptr() as usize;
    let inner_ptr_view = Obj8026dea0InnerPtr::at(inner_ptr);
    let third_ptr = third.as_ptr() as usize;
    let third_ptr_view = Obj8026dea0ThirdPtr::at(third_ptr);
    if platform::call4(0x8027_5840, this as u32, key, 0, head as u32) == 0 {
        return 0;
    }
    if platform::call3(
        0x8027_5800,
        this as u32,
        head_view.unk_0(),
        inner_ptr as u32,
    ) == 0
    {
        return 0;
    }
    if platform::call4(
        0x8027_5810,
        this as u32,
        head_view.unk_0(),
        head_view.unk_4(),
        third_ptr as u32,
    ) == 0
    {
        return 0;
    }
    if inner_ptr_view.unk_4() != 0 {
        return 0;
    }
    obj8026dea0.unk_108()
        .wrapping_add(inner_ptr_view.unk_8())
        .wrapping_add(third_ptr_view.unk_4())
}

// ---------------------------------------------------------------------------
// Lane P18 (slice s18, `0x80284A40..0x802B7D70`)
// ---------------------------------------------------------------------------
// Candidate starts from `work/phase15/slices/s18.tsv`. Every function here has
// no `functions.tsv` row, so it carries `# Original (untabled)` and stays out of
// the ledger, `generated.rs` and `#[no_mangle]`. Bodies are placed by address
// range (`0x80260xxx..0x802EDxxx`).

/// Sets the low-byte flag at `+0xCE`, mirrors it into the `+0x114` child when
/// that child opts in, and bumps the child's `+0xD0` owner when the byte
/// changes.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80284A40`.
/// - Address: `0x80284A40`, extent `180` bytes, ending at the `bclr 20,0` at
///   `0x80284AF0`; three zero words follow.
/// - Table: slot `3` of the run at `0x8034F2D8` (word at `0x8034F2E4`), role
///   unknown.
/// - Observed: enters the `0x354` context with `0x801B2E60`; normalises the low
///   byte of `r4` through `neg`/`or`/`rlwinm 1,31,31` and `stb`s it at `+0xCE`;
///   when `+0x114` is non-null and its `+0x36` byte is set, compares `r4` with
///   `(+0x35 != 0)`, and on a mismatch stores the byte and calls
///   `0x80281460(*(child + 0xD0), r4)`; finally leaves the context with
///   `0x801B2F40`.
///
/// # Arguments
/// * `this` - object owning the `+0xCE` flag, the `+0x114` child and the
///   `+0x354` context (r3).
/// * `value` - r4; only its low byte is stored, and the full word is compared
///   with the child's normalised `+0x35` byte.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be live; a non-null `+0x114` child must carry readable `+0x35`
/// and `+0x36` bytes and a valid `+0xD0` owner for `0x80281460`.
///
/// # Confidence
/// medium - every branch, offset, store and call target is literal; the roles
/// of the `+0xCE`/`+0x35` flags and of the `+0xD0` owner are inferred.
pub unsafe fn set_flag_and_mirror_child_80284a40(this: usize, value: u32) {
    let obj80284a40 = Obj80284a40::at(this);
    let context = crate::platform::call1(0x8027_B5F0, this as u32).wrapping_add(0x354);
    crate::platform::call1(0x801B_2E60, context);
    obj80284a40.set_mirror_flag(((value & 0xFF) != 0) as u8);
    let child = obj80284a40.child() as usize;
    let flagged = child != 0 && Obj80284a40Child::at(child).opt_in() != 0;
    if flagged {
        let child = obj80284a40.child() as usize;
        let current = (Obj80284a40Child::at(child).unk_35() != 0) as u32;
        if value != current {
            Obj80284a40Child::at(child).set_unk_35(value as u8);
            let owner = Obj80284a40Child::at(child).owner();
            crate::platform::call2(0x8028_1460, owner, value);
        }
    }
    crate::platform::call1(0x801B_2F40, context);
}

/// Removes the `+0xCD` and `+0xCC` children when the object lies inside the
/// `+0xE8` range and tears the `+0x114` child down.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80284B20`.
/// - Address: `0x80284B20`, extent `344` bytes, ending at the `bclr 20,0` at
///   `0x80284C74`; two zero words follow.
/// - Table: slot `2` of the run at `0x8034F318` (word at `0x8034F320`), role
///   unknown.
/// - Observed: enters the `0x354` context, then returns after leaving it when
///   `+0xCC` is clear or when `r4 > *(+0xE8)` or `*(+0xE8) > r5`; otherwise
///   enters again, unlinks the `+0xC0` node from the `0x8027B5F0` manager
///   through `0x8027BA90` when `+0xCD` is set, unlinks the `+0xB4` node through
///   `0x80268C60`/`0x80268D80` when `+0xCC` is set, enters once more, calls
///   `0x802850F0(this)` and `0x802686A0(*+0x114)` when the child's `+0x36` byte
///   is set, releases a non-null `+0x114` with `0x80268C40`, stores zero there,
///   and leaves the context three times.
///
/// # Arguments
/// * `this` - object owning the two link flags, the range bound and the
///   `+0x114` child (r3).
/// * `lower` - r4; the low end of the accepted range.
/// * `upper` - r5; the high end of the accepted range.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be live; the linked nodes and the `+0x114` child must be objects
/// the named unlink/release helpers accept. The nested context enters and
/// leaves must balance as they do in the original.
///
/// # Confidence
/// medium - the guards, offsets, call targets and the three leave calls are
/// literal; the `+0xCC`/`+0xCD` flags and the range's meaning are inferred.
pub unsafe fn unlink_and_release_children_80284b20(this: usize, lower: u32, upper: u32) {
    let sound_thread = crate::platform::guest_fn!(0x8027_B5F0usize, fn() -> u32);
    let obj80284a40 = Obj80284a40::at(this);
    let context = sound_thread().wrapping_add(0x354);
    crate::platform::call1(0x801B_2E60, context);
    if obj80284a40.unk_cc() == 0 || !(lower..=upper).contains(&obj80284a40.range_value()) {
        let context = sound_thread().wrapping_add(0x354);
        crate::platform::call1(0x801B_2F40, context);
        return;
    }
    let context = sound_thread().wrapping_add(0x354);
    crate::platform::call1(0x801B_2E60, context);
    if obj80284a40.unk_cd() != 0 {
        let manager = sound_thread();
        crate::platform::call2(
            0x8027_BA90,
            manager,
            if this == 0 {
                0
            } else {
                (this as u32).wrapping_add(0xC0)
            },
        );
        obj80284a40.set_unk_cd(0);
    }
    if obj80284a40.unk_cc() != 0 {
        let head = crate::platform::guest_fn!(0x8026_8C60usize, fn() -> u32)();
        crate::platform::call2(
            0x8026_8D80,
            head,
            if this == 0 {
                0
            } else {
                (this as u32).wrapping_add(0xB4)
            },
        );
        obj80284a40.set_unk_cc(0);
    }
    let context = sound_thread().wrapping_add(0x354);
    crate::platform::call1(0x801B_2E60, context);
    let child = obj80284a40.child() as usize;
    if child != 0 && Obj80284a40Child::at(child).opt_in() != 0 {
        crate::platform::call1(0x8028_50F0, this as u32);
        crate::platform::call1(0x8026_86A0, obj80284a40.child());
    }
    let child = obj80284a40.child() as usize;
    if child != 0 {
        crate::platform::call1(0x8026_8C40, child as u32);
    }
    obj80284a40.set_child(0);
    let context = sound_thread().wrapping_add(0x354);
    crate::platform::call1(0x801B_2F40, context);
    let context = sound_thread().wrapping_add(0x354);
    crate::platform::call1(0x801B_2F40, context);
    let context = sound_thread().wrapping_add(0x354);
    crate::platform::call1(0x801B_2F40, context);
}

/// Walks the `+0x90` list and runs the `+0x1C` virtual slot on every element
/// before releasing it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802856F0`.
/// - Address: `0x802856F0`, extent `132` bytes, ending at the `bclr 20,0` at
///   `0x80285770`; two zero words follow.
/// - Table: slot `2` of the run at `0x8034F338` (word at `0x8034F340`), role
///   unknown; `0x80285780` is slot 0 of the same run.
/// - Observed: calls `0x80228FF0(list + 0x90, previous)` to get the next
///   element and stops when it returns zero; for each element calls
///   `0x802945E0`, runs the vtable at `*(element + 0x1C)` slot `+0x1C` with
///   `(element, r5)`, then calls `0x802946E0`.
///
/// # Arguments
/// * `_this` - r3; never read (the list base comes from r4).
/// * `list` - r4; the object whose `+0x90` list is walked.
/// * `context` - r5; forwarded unchanged in `r4` to the virtual call.
///
/// # Returns
/// Nothing; `r3` is left as the last `0x802946E0` result.
///
/// # Safety
/// `list + 0x90` must hold a valid list; every returned element must be live,
/// carry a vtable pointer at `+0x1C`, and accept the `+0x1C` slot call.
///
/// # Confidence
/// medium - the iteration idiom, offsets, slots and call targets are literal;
/// the list element type and the meaning of `context` are inferred.
pub unsafe fn run_list_node_handlers_802856f0(_this: usize, list: usize, context: u32) {
    let base = list + 0x90;
    let mut node = 0u32;
    loop {
        node = crate::platform::call2(0x8022_8FF0, base as u32, node);
        if node == 0 {
            break;
        }
        crate::platform::call1(0x8029_45E0, node);
        let vtable = Obj802856f0Node::at(node as usize).handler() as usize;
        let target = crate::platform::read_u32(vtable + 0x1C) as usize;
        crate::platform::call2(target, node, context);
        crate::platform::call1(0x8029_46E0, node);
    }
}

/// Finds the insertion point in the `+0x90` list by its `+0x89` byte and hands
/// the key to `0x80228E60`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80285780`.
/// - Address: `0x80285780`, extent `120` bytes, ending at the `bclr 20,0` at
///   `0x802857F4`; two zero words follow.
/// - Table: slot `0` of the run at `0x8034F338` (word at `0x8034F338`), role
///   unknown; `0x802856F0` is slot 2 of the same run.
/// - Observed: starts with `previous = 0`, calls
///   `0x80229010(list + 0x90, previous)`, stops on a null result or when the
///   candidate's `+0x89` byte is `<=` the key's `+0x89` byte, otherwise repeats
///   with the candidate as `previous`; then calls `0x80228FF0(list + 0x90)`
///   and `0x80228E60(list + 0x90, result, key)`.
///
/// # Arguments
/// * `_this` - r3; never read.
/// * `list` - r4; the object whose `+0x90` list is searched.
/// * `key` - r5; its `+0x89` byte is the sort key and the whole pointer is
///   forwarded to the insertion helper.
///
/// # Returns
/// Nothing; `r3` is left as the last call's result.
///
/// # Safety
/// `list + 0x90` must be a valid list and `key` readable at `+0x89`.
///
/// # Confidence
/// medium - the search, comparison direction and three call targets are
/// literal; the list's ordering rule and the key type are inferred.
pub unsafe fn insert_sorted_node_80285780(_this: usize, list: usize, key: usize) {
    let key_view = Obj802856f0Node::at(key);
    let base = list + 0x90;
    let mut previous = 0u32;
    loop {
        let candidate = crate::platform::call2(0x8022_9010, base as u32, previous);
        let candidate_view = Obj802856f0Node::at(candidate as usize);
        previous = candidate;
        if candidate == 0 {
            break;
        }
        if candidate_view.sort_key()
            <= key_view.sort_key()
        {
            break;
        }
    }
    let head = crate::platform::call2(0x8022_8FF0, base as u32, previous);
    crate::platform::call3(0x8022_8E60, base as u32, head, key as u32);
}

/// Deleting destructor that only releases the allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8029F420`.
/// - Address: `0x8029F420`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x8029F45C`; the next start follows at `0x8029F460`.
/// - Table: slot `0` of the isolated word at `0x8034F6E0`'s run (word at
///   `0x8034F6E8`), role unknown.
/// - Observed: `cmpi r3,0` plus `beq` guard the body, `cmpi r4,0` plus
///   `bc 4,1` skip the release for `r4 <= 0`, and `bl 0x802B9280(this)` frees
///   it; `mr r3,r31` returns the saved `this`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null (r3).
/// * `flags` - r4; only a positive value requests the heap release.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A positive `flags` on a non-null `this` must denote an allocation owned by
/// `0x802B9280`'s allocator.
///
/// # Confidence
/// high - the two guards, the free call and the saved return are literal.
pub unsafe fn free_if_flagged_8029f420(this: usize, flags: i32) -> u32 {
    if this != 0 && flags > 0 {
        crate::platform::call1(0x802B_9280, this as u32);
    }
    this as u32
}

/// Deleting destructor that only releases the allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A2290`.
/// - Address: `0x802A2290`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x802A22CC`; the next start follows at `0x802A22D0`.
/// - Table: slot `0` of the word run at `0x8034F728` (word at `0x8034F728`),
///   role unknown.
/// - Observed: byte-identical to [`free_if_flagged_8029f420`]: null guard, positive-`r4`
///   release through `0x802B9280`, return of `r31`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null (r3).
/// * `flags` - r4; only a positive value requests the release.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// Same as [`free_if_flagged_8029f420`].
///
/// # Confidence
/// high - literal copy of the `0x8029F420` body at a different table word.
pub unsafe fn free_if_flagged_802a2290(this: usize, flags: i32) -> u32 {
    if this != 0 && flags > 0 {
        crate::platform::call1(0x802B_9280, this as u32);
    }
    this as u32
}

/// Deleting destructor that only releases the allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A28C0`.
/// - Address: `0x802A28C0`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x802A28FC`; the next start follows at `0x802A2900`.
/// - Table: slot `0` of the word run at `0x8034F740` (word at `0x8034F740`),
///   role unknown.
/// - Observed: byte-identical to [`free_if_flagged_8029f420`]: null guard, positive-`r4`
///   release through `0x802B9280`, return of `r31`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null (r3).
/// * `flags` - r4; only a positive value requests the release.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// Same as [`free_if_flagged_8029f420`].
///
/// # Confidence
/// high - literal copy of the `0x8029F420` body at a different table word.
pub unsafe fn free_if_flagged_802a28c0(this: usize, flags: i32) -> u32 {
    if this != 0 && flags > 0 {
        crate::platform::call1(0x802B_9280, this as u32);
    }
    this as u32
}

/// Deleting destructor that only releases the allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A2D60`.
/// - Address: `0x802A2D60`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x802A2D9C`; the next start follows at `0x802A2DA0`.
/// - Table: slot `0` of the word run at `0x8034F758` (word at `0x8034F758`),
///   role unknown.
/// - Observed: byte-identical to [`free_if_flagged_8029f420`]: null guard, positive-`r4`
///   release through `0x802B9280`, return of `r31`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null (r3).
/// * `flags` - r4; only a positive value requests the release.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// Same as [`free_if_flagged_8029f420`].
///
/// # Confidence
/// high - literal copy of the `0x8029F420` body at a different table word.
pub unsafe fn free_if_flagged_802a2d60(this: usize, flags: i32) -> u32 {
    if this != 0 && flags > 0 {
        crate::platform::call1(0x802B_9280, this as u32);
    }
    this as u32
}

/// Deleting destructor that only releases the allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A6430`.
/// - Address: `0x802A6430`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x802A646C`; the next start follows at `0x802A6470`.
/// - Table: slot `0` of the word run at `0x8034F770` (word at `0x8034F770`),
///   role unknown.
/// - Observed: byte-identical to [`free_if_flagged_8029f420`]: null guard, positive-`r4`
///   release through `0x802B9280`, return of `r31`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null (r3).
/// * `flags` - r4; only a positive value requests the release.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// Same as [`free_if_flagged_8029f420`].
///
/// # Confidence
/// high - literal copy of the `0x8029F420` body at a different table word.
pub unsafe fn free_if_flagged_802a6430(this: usize, flags: i32) -> u32 {
    if this != 0 && flags > 0 {
        crate::platform::call1(0x802B_9280, this as u32);
    }
    this as u32
}

/// Deleting destructor that only releases the allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802AB450`.
/// - Address: `0x802AB450`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x802AB48C`; the next start follows at `0x802AB490`.
/// - Table: slot `0` of the word run at `0x8034F790` (word at `0x8034F790`),
///   role unknown.
/// - Observed: byte-identical to [`free_if_flagged_8029f420`]: null guard, positive-`r4`
///   release through `0x802B9280`, return of `r31`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null (r3).
/// * `flags` - r4; only a positive value requests the release.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// Same as [`free_if_flagged_8029f420`].
///
/// # Confidence
/// high - literal copy of the `0x8029F420` body at a different table word.
pub unsafe fn free_if_flagged_802ab450(this: usize, flags: i32) -> u32 {
    if this != 0 && flags > 0 {
        crate::platform::call1(0x802B_9280, this as u32);
    }
    this as u32
}

/// Deleting destructor: runs `0x802AB680` and then releases the allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802B1CD0`.
/// - Address: `0x802B1CD0`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x802B1D24`; one zero word follows.
/// - Table: slot `0` of the word run at `0x8034FA88` (word at `0x8034FA88`),
///   role unknown.
/// - Observed: a null `r3` skips everything; otherwise
///   `0x802AB680(this, 0)` runs, a positive `r4` calls `0x802B9280(this)`, and
///   `mr r3,r30` returns the saved `this`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null (r3).
/// * `flags` - r4; only a positive value requests the release.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be an object `0x802AB680` accepts, and a positive
/// `flags` must denote a heap allocation.
///
/// # Confidence
/// medium - the guards, both call targets and the return are literal; the
/// destructor's class is unidentified.
pub unsafe fn teardown_and_free_802b1cd0(this: usize, flags: i32) -> u32 {
    if this != 0 {
        crate::platform::call2(0x802A_B680, this as u32, 0);
        if flags > 0 {
            crate::platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Converts `r4` through `0x801CA680` and forwards the result to the object's
/// `+0x20` virtual slot.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802B7CB0`.
/// - Address: `0x802B7CB0`, extent `72` bytes, ending at the `bclr 20,0` at
///   `0x802B7CF4`; one zero word follows.
/// - Table: slot `1` of the run at `0x8034FBE8` (word at `0x8034FBEC`), role
///   unknown.
/// - Observed: `r3 = 0x801CA680(r4)`; then reads the vtable word at `*(this)`,
///   loads slot `+0x20`, sets `r3 = this`, `r4 = result` and `bcctr`; the
///   epilogue returns the slot's `r3`.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` is called (r3).
/// * `value` - r4; converted by `0x801CA680` before the virtual call.
///
/// # Returns
/// The virtual method's `r3`.
///
/// # Safety
/// `this` must carry a valid vtable whose `+0x20` entry accepts `(this, int)`.
///
/// # Confidence
/// medium - the call order, vtable offset, slot and argument registers are
/// literal; the converter's and the slot's roles are inferred.
pub unsafe fn forward_converted_value_802b7cb0(this: usize, value: usize) -> u32 {
    let converted = crate::platform::call1(0x801C_A680, value as u32);
    let vtable = crate::platform::read_u32(this) as usize;
    let target = crate::platform::read_u32(vtable + crate::game::vslot::EGG_DVD_FILE_OPEN_BY_ENTRY_NUM) as usize;
    crate::platform::call2(target, this as u32, converted)
}

/// Runs the `0x802B7EB0` callback while holding the `+0x08` context and
/// reports the `0x802B7E50` status.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802B7D70`.
/// - Address: `0x802B7D70`, extent `196` bytes, ending at the `bclr 20,0` at
///   `0x802B7E30`; three zero words follow.
/// - Table: slot `3` of the run at `0x8034FBE8` (word at `0x8034FBF4`), role
///   unknown.
/// - Observed: enters `this + 8` with `0x801B2E60`; if `+0xC4` is non-zero,
///   leaves and returns `-1`; otherwise stores `0x801B4B30()` at `+0xC4`, calls
///   `0x801CAA30(this + 0x3C, r4, r5, r6, 0x802B7EB0, 2)`, and, when that
///   returns non-zero, `0x802B7E50(this)` becomes the result; clears `+0xC4`,
///   leaves the context and returns the status (or `-1`).
///
/// # Arguments
/// * `this` - lock owner with the `+0x08` context, the `+0xC4` guard and the
///   `+0x3C` job block (r3).
/// * `arg4`, `arg5`, `arg6` - r4, r5, r6; forwarded to the job.
///
/// # Returns
/// `-1` when the job is already running (or the job call returns zero), else
/// the `0x802B7E50` status.
///
/// # Safety
/// `this` must be live; the `+0x3C` job block and the guest callback
/// `0x802B7EB0` must be valid, and the context enters/leaves must balance.
///
/// # Confidence
/// medium - all offsets, registers, call targets and the `-1` default are
/// literal; the callback's and the job's roles are inferred.
pub unsafe fn run_locked_job_802b7d70(this: usize, arg4: u32, arg5: u32, arg6: u32) -> u32 {
    let obj802b7d70 = Obj802b7d70::at(this);
    crate::platform::call1(0x801B_2E60, (this + 8) as u32);
    if obj802b7d70.active_token() != 0 {
        crate::platform::call1(0x801B_2F40, (this + 8) as u32);
        return 0xFFFF_FFFF;
    }
    let token = crate::platform::call1(0x801B_4B30, 0);
    obj802b7d70.set_active_token(token);
    let started = crate::platform::call6(
        0x801C_AA30,
        (this + 0x3C) as u32,
        arg4,
        arg5,
        arg6,
        0x802B_7EB0,
        2,
    );
    let mut status = 0xFFFF_FFFFu32;
    if started != 0 {
        status = crate::platform::call1(0x802B_7E50, this as u32);
    }
    obj802b7d70.set_active_token(0);
    crate::platform::call1(0x801B_2F40, (this + 8) as u32);
    status
}

// ===========================================================================
// Lane P34 (leaf slice `l11`) - 9 four-byte leaves in
// `0x802673F0..0x802BA190`
// ===========================================================================
//
// 9 pointer-table targets whose whole body is one `blr`
// (`0x4E800020`). Each start was re-read from `work/dol/main.elf`: the word
// after it is zero, so the extent is exactly four bytes, and the preceding
// word is `blr`, a branch or zero. No argument was invented.
// ---------------------------------------------------------------------------
// 0x802673F0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802673F0`.
/// - Address: `0x802673F0`, extent `4` bytes, the single word `blr` at
///   `0x802673F0`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x8034EA0C` in slice `l11`, role unknown.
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
pub unsafe fn noop_802673f0() {}

// ---------------------------------------------------------------------------
// 0x8026A660 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026A660`.
/// - Address: `0x8026A660`, extent `4` bytes, the single word `blr` at
///   `0x8026A660`; the preceding word is zero and the following word is zero.
/// - Table: pointer words at `0x8034EB08`, `0x8034EB58`, `0x8034EBA8` and `0x8034EBF8` in slice `l11`, role unknown.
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
pub unsafe fn noop_8026a660() {}

// ---------------------------------------------------------------------------
// 0x8026E230 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026E230`.
/// - Address: `0x8026E230`, extent `4` bytes, the single word `blr` at
///   `0x8026E230`; the preceding word is zero and the following word is zero.
/// - Table: pointer words at `0x8034EFE0` and `0x8034F318` in slice `l11`, role unknown.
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
pub unsafe fn noop_8026e230() {}

// ---------------------------------------------------------------------------
// 0x80272370 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80272370`.
/// - Address: `0x80272370`, extent `4` bytes, the single word `blr` at
///   `0x80272370`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x8034EFF0` in slice `l11`, role unknown.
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
pub unsafe fn noop_80272370() {}

// ---------------------------------------------------------------------------
// 0x8027F090 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8027F090`.
/// - Address: `0x8027F090`, extent `4` bytes, the single word `blr` at
///   `0x8027F090`; the preceding word is another `blr` (the neighbouring body's epilogue) and the following word is zero.
/// - Table: pointer word at `0x8034F210` in slice `l11`, role unknown.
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
pub unsafe fn noop_8027f090() {}

// ---------------------------------------------------------------------------
// 0x80282EE0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80282EE0`.
/// - Address: `0x80282EE0`, extent `4` bytes, the single word `blr` at
///   `0x80282EE0`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x8034F280` in slice `l11`, role unknown.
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
pub unsafe fn noop_80282ee0() {}

// ---------------------------------------------------------------------------
// 0x802B1D30 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802B1D30`.
/// - Address: `0x802B1D30`, extent `4` bytes, the single word `blr` at
///   `0x802B1D30`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x8034FA98` in slice `l11`, role unknown.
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
pub unsafe fn noop_802b1d30() {}

// ---------------------------------------------------------------------------
// 0x802B99B0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802B99B0`.
/// - Address: `0x802B99B0`, extent `4` bytes, the single word `blr` at
///   `0x802B99B0`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x8034FDA8` in slice `l11`, role unknown.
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
pub unsafe fn noop_802b99b0() {}

// ---------------------------------------------------------------------------
// 0x802BA190 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BA190`.
/// - Address: `0x802BA190`, extent `4` bytes, the single word `blr` at
///   `0x802BA190`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x8034FE08` in slice `l11`, role unknown.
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
pub unsafe fn noop_802ba190() {}

// ===========================================================================
// Lane P35 (leaf slice `l12`) - 12 four-byte leaves in
// `0x802BADC0..0x802BFF10`
// ===========================================================================
//
// 12 pointer-table targets whose whole body is one `blr`
// (`0x4E800020`). Each start was re-read from `work/dol/main.elf`: the word
// after it is zero, so the extent is exactly four bytes, and the preceding
// word is `blr` or zero. No argument was invented.
// ---------------------------------------------------------------------------
// 0x802BADC0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BADC0`.
/// - Address: `0x802BADC0`, extent `4` bytes, the single word `blr` at
///   `0x802BADC0`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of the six-word pointer run at `0x8034FEC0` (word at
///   `0x8034FEC4`), role unknown.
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
pub unsafe fn noop_802badc0() {}

// ---------------------------------------------------------------------------
// 0x802BADD0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BADD0`.
/// - Address: `0x802BADD0`, extent `4` bytes, the single word `blr` at
///   `0x802BADD0`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of the six-word pointer run at `0x8034FEC0` (word at
///   `0x8034FEC8`), role unknown.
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
pub unsafe fn noop_802badd0() {}

// ---------------------------------------------------------------------------
// 0x802BADE0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BADE0`.
/// - Address: `0x802BADE0`, extent `4` bytes, the single word `blr` at
///   `0x802BADE0`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the six-word pointer run at `0x8034FEC0` (word at
///   `0x8034FECC`), role unknown.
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
pub unsafe fn noop_802bade0() {}

// ---------------------------------------------------------------------------
// 0x802BE2E0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BE2E0`.
/// - Address: `0x802BE2E0`, extent `4` bytes, the single word `blr` at
///   `0x802BE2E0`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the five-word pointer run at `0x8034FFF0` (word at
///   `0x8034FFFC`), role unknown.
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
pub unsafe fn noop_802be2e0() {}

// ---------------------------------------------------------------------------
// 0x802BE3C0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BE3C0`.
/// - Address: `0x802BE3C0`, extent `4` bytes, the single word `blr` at
///   `0x802BE3C0`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the five-word pointer run at `0x8035000C` (word at
///   `0x80350018`), role unknown.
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
pub unsafe fn noop_802be3c0() {}

// ---------------------------------------------------------------------------
// 0x802BEC60 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BEC60`.
/// - Address: `0x802BEC60`, extent `4` bytes, the single word `blr` at
///   `0x802BEC60`; the preceding word is zero and the following word is zero.
/// - Table: slot `8` of the ten-word pointer run at `0x80350080` (word at
///   `0x803500A0`), role unknown.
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
pub unsafe fn noop_802bec60() {}

// ---------------------------------------------------------------------------
// 0x802BECC0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BECC0`.
/// - Address: `0x802BECC0`, extent `4` bytes, the single word `blr` at
///   `0x802BECC0`; the preceding word is zero and the following word is zero.
/// - Table: slot `5` of the ten-word pointer run at `0x80350080` (word at
///   `0x80350094`), role unknown.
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
pub unsafe fn noop_802becc0() {}

// ---------------------------------------------------------------------------
// 0x802BF710 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BF710`.
/// - Address: `0x802BF710`, extent `4` bytes, the single word `blr` at
///   `0x802BF710`; the preceding word is zero and the following word is zero.
/// - Table: slot `9` of the eleven-word pointer run at `0x803500E0` (word at
///   `0x80350104`), role unknown.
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
pub unsafe fn noop_802bf710() {}

// ---------------------------------------------------------------------------
// 0x802BF7E0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BF7E0`.
/// - Address: `0x802BF7E0`, extent `4` bytes, the single word `blr` at
///   `0x802BF7E0`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the ten-word pointer run at `0x803500B0` (word at
///   `0x803500BC`), role unknown.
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
pub unsafe fn noop_802bf7e0() {}

// ---------------------------------------------------------------------------
// 0x802BFD30 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BFD30`.
/// - Address: `0x802BFD30`, extent `4` bytes, the single word `blr` at
///   `0x802BFD30`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: slot `9` of the ten-word pointer run at `0x803500B0` (word at
///   `0x803500D4`), role unknown.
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
pub unsafe fn noop_802bfd30() {}

// ---------------------------------------------------------------------------
// 0x802BFEF0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BFEF0`.
/// - Address: `0x802BFEF0`, extent `4` bytes, the single word `blr` at
///   `0x802BFEF0`; the preceding word is zero and the following word is zero.
/// - Table: slot `7` of the ten-word pointer run at `0x803500B0` (word at
///   `0x803500CC`), role unknown.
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
pub unsafe fn noop_802bfef0() {}

// ---------------------------------------------------------------------------
// 0x802BFF10 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BFF10`.
/// - Address: `0x802BFF10`, extent `4` bytes, the single word `blr` at
///   `0x802BFF10`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of the eleven-word pointer run at `0x803500E0` (word at
///   `0x803500E8`), role unknown.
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
pub unsafe fn noop_802bff10() {}

// ---------------------------------------------------------------------------
// 0x80275340 - empty leaf (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80275340`.
/// - Address: `0x80275340`, extent `4` bytes, the single word `blr` at
///   `0x80275340`; the preceding word is `b 0x8026DB00` at `0x8027533C` and
///   the following words are zero up to the next start at `0x80275350`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r22.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. The function at `0x80275330` returns or tail-branches
///   and never falls through here, so this is a standalone slot rather than
///   that function's epilogue.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` and the neighbouring words are
/// a branch and zero, as the entry rule requires.
pub unsafe fn noop_80275340() {}

// ---------------------------------------------------------------------------
// 0x80277AA8 - empty leaf (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80277AA8`.
/// - Address: `0x80277AA8`, extent `4` bytes, the single word `blr` at
///   `0x80277AA8`; the preceding word is `b 0x802756B0` at `0x80277AA4` and the
///   following word is zero before the next start at `0x80277AB0`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r22.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. `0x80277AA0` is the previous function's empty return
///   and `0x80277AA4` is a `b` tail stub, so this word is a separate slot.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` and the neighbouring words are
/// a branch and zero, as the entry rule requires.
pub unsafe fn noop_80277aa8() {}

// ---------------------------------------------------------------------------
// 0x80285A40 - release three effect handles, then re-arm two lists
// ---------------------------------------------------------------------------

/// Releases three handles at `+0xF4`, `+0xF8` and `+0xBC`, then re-initialises
/// two embedded lists and marks the argument object released.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80285A40`.
/// - Address: `0x80285A40`, extent `256` bytes, ending at `bclr 20,0` at
///   `0x80285B40`; the next start is `0x80285B50`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r22.
/// - Observed: `lwz r5,0xF4(r4)` then `lwz r0,0x10(r5)` /
///   `addic. r0,r0,-1` / `stw` (one refcount decrement); when the count reaches
///   zero and `0xC(r5) == 2`, `lwz r12,0x1C(r5)` / `lwz r12,8(r12)` /
///   `bcctr 20,0` calls the interface slot with `r3 = r5`. The same release
///   runs for `+0xF8` and then `+0xBC`; `+0xF8` is cleared with
///   `li r0,0`/`stw r0,0xF8(r31)` after the block. Finally
///   `bl 0x80228F80` with `(r30+0x24, r31)`, `bl 0x80228DF0` with
///   `(r30+0x30, r31)`, `li r0,3`/`stw r0,0xC(r31)` and `li r3,1`.
///
/// # Arguments
/// * `this` - owner (`r3`/`r30`); its `+0x24` and `+0x30` lists are reset.
/// * `object` - handle holder (`r4`/`r31`); its `+0xF4`, `+0xF8` and `+0xBC`
///   words are the released handles and `+0x0C` is set to `3`.
///
/// # Returns
/// `1`.
///
/// # Safety
/// `object` must be readable and writable through `+0xF8`; each non-null
/// handle must be a live interface object whose word at `+0x1C` points to a
/// dispatch table with a slot at `+0x08`. The `+0xBC` handle is dereferenced
/// without a null test, exactly as in the original.
///
/// # Confidence
/// medium - every branch, refcount decrement, dispatch slot and store is
/// literal; the handle layout and the list initialisers' argument order are
/// inferred from the two calls.
pub unsafe fn release_handles_and_recycle_80285a40(this: usize, object: usize) -> u32 {
    let object_view = Obj80285a40::at(object);
    let first = object_view.unk_f4() as usize;
    let first_view = Obj80285a40Handle::at(first);
    if first != 0 {
        let count = first_view.ref_count().wrapping_sub(1);
        first_view.set_ref_count(count);
        if count == 0 && first_view.release_kind() == 2 {
            let vtable = first_view.vtable_ptr() as usize;
            let slot = read_u32(vtable + 0x08) as usize;
            platform::call1(slot, first as u32);
        }
    }

    let second = object_view.unk_f8() as usize;
    let second_view = Obj80285a40Handle::at(second);
    if second != 0 {
        let count = second_view.ref_count().wrapping_sub(1);
        second_view.set_ref_count(count);
        if count == 0 && second_view.release_kind() == 2 {
            let vtable = second_view.vtable_ptr() as usize;
            let slot = read_u32(vtable + 0x08) as usize;
            platform::call1(slot, second as u32);
        }
        object_view.set_unk_f8(0);
    }

    let third = object_view.unk_bc() as usize;
    let third_view = Obj80285a40Handle::at(third);
    let count = third_view.ref_count().wrapping_sub(1);
    third_view.set_ref_count(count);
    if count == 0 && third_view.release_kind() == 2 {
        let vtable = third_view.vtable_ptr() as usize;
        let slot = read_u32(vtable + 0x08) as usize;
        platform::call1(slot, third as u32);
    }

    platform::call2(0x8022_8F80, (this + 0x24) as u32, object as u32);
    platform::call2(0x8022_8DF0, (this + 0x30) as u32, object as u32);
    object_view.set_state(3);
    1
}

// ---------------------------------------------------------------------------
// 0x80287360 - release two handles and finish a state
// ---------------------------------------------------------------------------

/// Dispatches the interface at `this+0xBC`, releases the handle at
/// `object+0x20`, re-initialises two embedded lists and sets the state to `3`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80287360`.
/// - Address: `0x80287360`, extent `168` bytes, ending at `bclr 20,0` at
///   `0x80287404`; the next start is `0x80287410`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r22.
/// - Observed: `lwz r5,0xBC(r3)` / `lwz r3,0x9C(r5)` / `mr r4,r5` /
///   `mr r5,r31` / `lwz r12,0(r3)` / `lwz r12,0xC(r12)` / `bcctr 20,0` calls
///   the interface at `this+0xBC` with `(r3,r4,r5) = (inner, interface, object)`.
///   `lwz r3,0x20(r31)` then decrements `+0x10`; at zero with `+0x0C == 2`
///   the `+0x1C` interface slot `+0x08` runs with `r3` = that handle.
///   `bl 0x80228F80` with `(r30+0xC0, r31)`, `bl 0x80228DF0` with
///   `(r30+0xCC, r31)`, then `li r0,3`/`stw r0,0xC(r31)` and `li r3,1`.
///
/// # Arguments
/// * `this` - owner (`r3`/`r30`); its `+0xBC` interface and `+0xC0`/`+0xCC`
///   lists are used.
/// * `object` - state holder (`r4`/`r31`); the handle at `+0x20` is released
///   and `+0x0C` is set to `3`.
///
/// # Returns
/// `1`.
///
/// # Safety
/// `this+0xBC` and `object+0x20` must be live interface pointers whose
/// `+0x1C` word (for `object+0x20`) and `+0x00` word (for the first call) are
/// valid dispatch tables. `object` must be writable through `+0x0C`.
///
/// # Confidence
/// medium - the dispatch slots, refcount decrement, calls and state store are
/// literal; the three call signatures are read from the register writes.
pub unsafe fn release_handle_and_recycle_80287360(this: usize, object: usize) -> u32 {
    let obj80287360 = Obj80287360::at(this);
    let object_view = Obj80287360Object::at(object);
    let interface = obj80287360.interface() as usize;
    let interface_view = Obj80287360Interface::at(interface);
    let inner = interface_view.unk_9c() as usize;
    let vtable = read_u32(inner) as usize;
    let slot = read_u32(vtable + 0x0c) as usize;
    platform::call3(slot, inner as u32, interface as u32, object as u32);

    let handle = object_view.handle() as usize;
    let handle_view = Obj80285a40Handle::at(handle);
    let count = handle_view.ref_count().wrapping_sub(1);
    handle_view.set_ref_count(count);
    if count == 0 && handle_view.release_kind() == 2 {
        let vtable = handle_view.vtable_ptr() as usize;
        let slot = read_u32(vtable + 0x08) as usize;
        platform::call1(slot, handle as u32);
    }

    platform::call2(0x8022_8F80, (this + 0xc0) as u32, object as u32);
    platform::call2(0x8022_8DF0, (this + 0xcc) as u32, object as u32);
    object_view.set_unk_c(3);
    1
}

// ---------------------------------------------------------------------------
// 0x80292890 - release one handle and finish a state
// ---------------------------------------------------------------------------

/// Releases the handle at `object+0xC8`, re-initialises two embedded lists and
/// sets the state to `3`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80292890`.
/// - Address: `0x80292890`, extent `140` bytes, ending at `bclr 20,0` at
///   `0x80292918`; the next start is `0x80292920`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r22.
/// - Observed: `lwz r5,0xC8(r4)`, one `lwz r0,0x10(r5)` /
///   `addic. r0,r0,-1` / `stw r0,0x10(r5)` decrement; at zero with
///   `0xC(r5) == 2`, `lwz r12,0x1C(r5)`/`lwz r12,8(r12)`/`bcctr 20,0` calls
///   with `r3 = r5`. Then `bl 0x80228F80` with `(r30+0x38, r31)`,
///   `bl 0x80228DF0` with `(r30+0x44, r31)`, `li r0,3`/`stw r0,0xC(r31)`,
///   `li r3,1`.
///
/// # Arguments
/// * `this` - owner (`r3`/`r30`); its `+0x38` and `+0x44` lists are reset.
/// * `object` - state holder (`r4`/`r31`); its `+0xC8` handle is released and
///   `+0x0C` is set to `3`.
///
/// # Returns
/// `1`.
///
/// # Safety
/// `object+0xC8` is dereferenced without a null test and must be a live
/// interface object whose `+0x1C` word names a table with a slot at `+0x08`;
/// `object` must be writable through `+0x0C`.
///
/// # Confidence
/// medium - every load, decrement, dispatch slot and store is literal; the
/// handle layout is inferred from the release block.
pub unsafe fn release_handle_and_relist_80292890(this: usize, object: usize) -> u32 {
    let object_view = Obj80292890Object::at(object);
    let handle = object_view.handle() as usize;
    let handle_view = Obj80285a40Handle::at(handle);
    let count = handle_view.ref_count().wrapping_sub(1);
    handle_view.set_ref_count(count);
    if count == 0 && handle_view.release_kind() == 2 {
        let vtable = handle_view.vtable_ptr() as usize;
        let slot = read_u32(vtable + 0x08) as usize;
        platform::call1(slot, handle as u32);
    }

    platform::call2(0x8022_8F80, (this + 0x38) as u32, object as u32);
    platform::call2(0x8022_8DF0, (this + 0x44) as u32, object as u32);
    object_view.set_state(3);
    1
}

// ---------------------------------------------------------------------------
// 0x8029D338 - empty leaf (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8029D338`.
/// - Address: `0x8029D338`, extent `4` bytes, the single word `blr` at
///   `0x8029D338`; the preceding word is `b 0x8029E5B0` at `0x8029D334` and
///   the following word is zero before the next start at `0x8029D340`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r22.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. The neighbouring `0x8029D328` is the default return
///   arm of the dispatcher at `0x8029D300`, but this word follows an
///   unconditional `b` and is not reachable from that arm.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` and the neighbouring words are
/// a branch and zero, as the entry rule requires.
pub unsafe fn noop_8029d338() {}

// ---------------------------------------------------------------------------
// 0x8029EEC0 - normalise the difference of two 3-vectors
// ---------------------------------------------------------------------------

/// Subtracts the vector at `points+0xB8` from the one at `points+0xAC`,
/// normalises the difference, and falls back to `fallback+0x98` when it is
/// degenerate.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8029EEC0`.
/// - Address: `0x8029EEC0`, extent `212` bytes, ending at `bclr 20,0` at
///   `0x8029EF94`; the next start is `0x8029EFA0`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r22.
/// - Observed: `psq_l f3,0xAC(r5)` / `psq_l f2,0xB8(r5)` / `ps_sub`, then
///   `psq_l 0xB4(...,1)` / `psq_l 0xC0(...,1)` / `ps_sub` give the three
///   component differences, stored at `out+0`, `+4`, `+8` with `stfs`.
///   `psq_l f1,4(r3)` / `psq_l f2,0(r3),1` / `ps_mul` / `ps_madd` /
///   `ps_sum0` produce `x*x + y*y + z*z`; `lfs f0,0xFFFFBED4(r2)` is
///   `1.1920929e-7` (`0x8042EF54`). `fcmpo` + `bc 4,0` takes the normalising
///   arm when the length is at least that epsilon: `bl 0x80237BA0` gives the
///   reciprocal square root and three `ps_muls0`/`stfs` scale the components.
///   Otherwise three `lfs`/`stfs` copy `fallback+0x98`, `+0x9C`, `+0xA0`.
///
/// # Arguments
/// * `out` - three-float destination (`r3`/`r30`).
/// * `fallback` - object whose `+0x98..+0xA0` triple is the degenerate
///   fallback (`r4`/`r31`).
/// * `points` - object holding the two source triples at `+0xAC..+0xB4` and
///   `+0xB8..+0xC0` (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `out` must be writable for 12 bytes, `points` readable through `+0xC0` and
/// `fallback` readable through `+0xA0`. `0x80237BA0` requires a positive
/// length; the guard skips it only for lengths below the threshold.
///
/// # Confidence
/// medium - the loads, paired subtract, squared-length chain, epsilon compare,
/// reciprocal square root and stores are literal; the three arguments and the
/// vector layout are inferred from the offsets.
pub unsafe fn normalise_vector_difference_8029eec0(out: usize, fallback: usize, points: usize) {
    let out_view = Vec3 { addr: out as u32 };
    let points_view = Obj8029eec0Node::at(points);
    let fallback_view = Obj8029eec0::at(fallback);
    let x = points_view.position() - points_view.unk_b8();
    let y = points_view.unk_b0() - points_view.unk_bc();
    let z = points_view.unk_b4() - points_view.unk_c0();
    out_view.set_x(x);
    out_view.set_y(y);
    out_view.set_z(z);

    let y2 = platform::fmuls(y as f64, y as f64);
    let z2 = platform::fmuls(z as f64, z as f64);
    let xy = platform::fmadds(x as f64, x as f64, y2 as f64);
    let length2 = platform::fadds(xy as f64, z2 as f64);
    if !(length2 < read_f32(0x8042_EF54)) {
        let rsqrt = crate::platform::guest_fn!(0x8023_7BA0usize, fn(f32) -> f32);
        let scale = rsqrt(length2);
        out_view.set_x(platform::fmuls(x as f64, scale as f64));
        out_view.set_y(platform::fmuls(y as f64, scale as f64));
        out_view.set_z(platform::fmuls(z as f64, scale as f64));
    } else {
        out_view.set_x(fallback_view.fallback_dir());
        out_view.set_y(fallback_view.unk_9c());
        out_view.set_z(fallback_view.unk_a0());
    }
}

// ---------------------------------------------------------------------------
// 0x8029EFA0 - normalise the difference of two 3-vectors (owner source)
// ---------------------------------------------------------------------------

/// Subtracts the vector at `owner+0xA4` from the one at `points+0xAC`,
/// normalises the difference, and falls back to `owner+0x98` when it is
/// degenerate.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8029EFA0`.
/// - Address: `0x8029EFA0`, extent `184` bytes, ending at `bclr 20,0` at
///   `0x8029F058`; the next start is `0x8029F060`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r22.
/// - Observed: `psq_l f2,0xAC(r5)` / `psq_l f1,0xA4(r4)` / `ps_sub` and
///   `psq_l f2,0xB4(r5),1` / `psq_l f1,0xAC(r4),1` / `ps_sub`, stored at
///   `out+0`/`+4`/`+8`; `psq_l f3,0(r3),1` keeps the x lane while
///   `psq_l f1,4(r3)` feeds `ps_mul`/`ps_madd`/`ps_sum0`. The length is
///   compared with `1.1920929e-7` from `0xFFFFBED4(r2)` (`0x8042EF54`);
///   `bl 0x80237BA0` and three `ps_muls0` stores normalise it, else
///   `owner+0x98..+0xA0` is copied.
///
/// # Arguments
/// * `out` - three-float destination (`r3`/`r30`).
/// * `owner` - object whose `+0xA4..+0xAC` is the second source and whose
///   `+0x98..+0xA0` triple is the fallback (`r4`/`r31`).
/// * `points` - object holding the first source triple at `+0xAC..+0xB4`
///   (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `out` must be writable for 12 bytes, `points` readable through `+0xB4`,
/// `owner` readable through `+0xAC` (both its source and fallback triples).
///
/// # Confidence
/// medium - the paired subtracts, squared-length chain, compare, reciprocal
/// square root and stores are literal; the argument roles and vector layout
/// are inferred from the offsets.
pub unsafe fn normalise_vector_difference_8029efa0(out: usize, owner: usize, points: usize) {
    let out_view = Vec3 { addr: out as u32 };
    let points_view = Obj8029eec0Node::at(points);
    let owner_view = Obj8029eec0::at(owner);
    let x = points_view.position() - owner_view.unk_a4();
    let y = points_view.unk_b0() - owner_view.unk_a8();
    let z = points_view.unk_b4() - owner_view.unk_ac();
    out_view.set_x(x);
    out_view.set_y(y);
    out_view.set_z(z);

    let y2 = platform::fmuls(y as f64, y as f64);
    let z2 = platform::fmuls(z as f64, z as f64);
    let xy = platform::fmadds(x as f64, x as f64, y2 as f64);
    let length2 = platform::fadds(xy as f64, z2 as f64);
    if !(length2 < read_f32(0x8042_EF54)) {
        let rsqrt = crate::platform::guest_fn!(0x8023_7BA0usize, fn(f32) -> f32);
        let scale = rsqrt(length2);
        out_view.set_x(platform::fmuls(x as f64, scale as f64));
        out_view.set_y(platform::fmuls(y as f64, scale as f64));
        out_view.set_z(platform::fmuls(z as f64, scale as f64));
    } else {
        out_view.set_x(owner_view.fallback_dir());
        out_view.set_y(owner_view.unk_9c());
        out_view.set_z(owner_view.unk_a0());
    }
}

// ---------------------------------------------------------------------------
// 0x8029F080 - normalise against the first list node with state 1
// ---------------------------------------------------------------------------

/// Walks the node list rooted at `points+offset`, subtracts either that node's
/// or the caller's triple, and normalises the difference.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8029F080`.
/// - Address: `0x8029F080`, extent `276` bytes, ending at `bclr 20,0` at
///   `0x8029F194`; the next start is `0x8029F1A0`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r22.
/// - Observed: `lwz r6,0(r4)` / `lhz r0,0x42(r6)` / `lwzx r7,r5,r0` starts
///   the walk; the loop reloads the `+0x42` halfword and does
///   `lwzx r7,r7,r0` while `r7 != 0` and `0xC(r7) != 1`. With a node it
///   subtracts `node+0xAC..0xB4` from `points+0xAC..0xB4`; otherwise it
///   subtracts `r4+0xA4`, `+0xA8`, `+0xAC` from the same `points` triple.
///   `ps_mul`/`ps_madd`/`ps_sum0` build the squared length, which is compared
///   with `0xFFFFBED4(r2)` (`0x8042EF54`, `1.1920929e-7`); `bl 0x80237BA0`
///   and three `ps_muls0` stores normalise it, else `r31+0x98..+0xA0` is
///   copied.
///
/// # Arguments
/// * `out` - three-float destination (`r3`/`r30`).
/// * `owner` - object whose word at `+0` is the descriptor, whose `+0xA4`,
///   `+0xA8`, `+0xAC` are the no-node source, and whose `+0x98..+0xA0` is the
///   fallback (`r4`/`r31`).
/// * `points` - object whose `+0xAC..+0xB4` is the first source and whose word
///   at the descriptor's `+0x42` offset roots the node chain (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `out` must be writable for 12 bytes; `owner` must be readable through
/// `+0xAC`; `points` must be readable through `+0xB4` and the node chain must
/// be null-terminated. Each node reached must be readable at `+0x0C`,
/// `+0xAC..+0xB4` and its own stride word.
///
/// # Confidence
/// medium - the walk, both subtract arms, the squared-length chain and the
/// normalise/fallback split are literal; the node record layout and the
/// `+0x42` stride are inferred from the accesses.
pub unsafe fn normalise_list_direction_8029f080(out: usize, owner: usize, points: usize) {
    let out_view = Vec3 { addr: out as u32 };
    let owner_view = Obj8029eec0::at(owner);
    let points_view = Obj8029eec0Node::at(points);
    let descriptor = owner_view.unk_0() as usize;
    let descriptor_view = Obj8029f7e0Descriptor::at(descriptor);
    let stride = descriptor_view.stride() as usize;
    let mut node = read_u32(points.wrapping_add(stride)) as usize;
    while node != 0 && Obj8029eec0Node::at(node).state() != 1 {
        let step = descriptor_view.stride() as usize;
        node = read_u32(node.wrapping_add(step)) as usize;
    }

    let (x, y, z) = if node != 0 {
        (
            Obj8029eec0Node::at(node).position() - points_view.position(),
            Obj8029eec0Node::at(node).unk_b0() - points_view.unk_b0(),
            Obj8029eec0Node::at(node).unk_b4() - points_view.unk_b4(),
        )
    } else {
        (
            points_view.position() - owner_view.unk_a4(),
            points_view.unk_b0() - owner_view.unk_a8(),
            points_view.unk_b4() - owner_view.unk_ac(),
        )
    };
    out_view.set_x(x);
    out_view.set_y(y);
    out_view.set_z(z);

    let y2 = platform::fmuls(y as f64, y as f64);
    let z2 = platform::fmuls(z as f64, z as f64);
    let xy = platform::fmadds(x as f64, x as f64, y2 as f64);
    let length2 = platform::fadds(xy as f64, z2 as f64);
    if !(length2 < read_f32(0x8042_EF54)) {
        let rsqrt = crate::platform::guest_fn!(0x8023_7BA0usize, fn(f32) -> f32);
        let scale = rsqrt(length2);
        out_view.set_x(platform::fmuls(x as f64, scale as f64));
        out_view.set_y(platform::fmuls(y as f64, scale as f64));
        out_view.set_z(platform::fmuls(z as f64, scale as f64));
    } else {
        out_view.set_x(owner_view.fallback_dir());
        out_view.set_y(owner_view.unk_9c());
        out_view.set_z(owner_view.unk_a0());
    }
}

// ---------------------------------------------------------------------------
// 0x802A1830 - copy a three-float triple
// ---------------------------------------------------------------------------

/// Copies the three floats at `source+0xB0` to `destination+0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A1830`.
/// - Address: `0x802A1830`, extent `48` bytes, ending at `bclr 20,0` at
///   `0x802A185C`; the next start is `0x802A1860`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r22.
/// - Observed: `stwu r1,-0x20(r1)` with no `mflr`; `lfs f2,0xB0(r4)` /
///   `lfs f1,0xB4(r4)` / `lfs f0,0xB8(r4)`, the same three `stfs` into the
///   dead stack slots `r1+8/+0xC/+0x10`, then `stfs` to `0(r3)`, `4(r3)`,
///   `8(r3)`, `addi r1,r1,32`, `blr`. There is no call and no return value.
///
/// # Arguments
/// * `destination` - three-float destination (`r3`).
/// * `source` - object whose `+0xB0..+0xB8` triple is copied (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `destination` must be writable for 12 bytes and `source` readable through
/// `+0xB8`. The stack stores are dead and are not reproduced.
///
/// # Confidence
/// high - the three loads, three stores and leaf return are literal; only the
/// dead stack copy is omitted.
pub unsafe fn copy_vector_b0_802a1830(destination: usize, source: usize) {
    let destination_view = Obj802a1830::at(destination);
    let source_view = Obj8029eec0Node::at(source);
    let x = source_view.unk_b0();
    let y = source_view.unk_b4();
    let z = source_view.unk_b8();
    destination_view.set_unk_0(x);
    destination_view.set_unk_4(y);
    destination_view.set_unk_8(z);
}

// ---------------------------------------------------------------------------
// 0x802A5B90 - normalise against the first list node with state 1
// ---------------------------------------------------------------------------

/// Walks the node list rooted at `points+offset`, subtracts either that node's
/// or the caller's triple, and normalises the difference (second epsilon
/// window).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A5B90`.
/// - Address: `0x802A5B90`, extent `280` bytes, ending at `bclr 20,0` at
///   `0x802A5CA8`; the next start is `0x802A5CB0`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r22.
/// - Observed: `lwz r7,0(r4)` / `lhz r0,0x42(r7)` / `add r6,r5,r0` /
///   `lwz r6,4(r6)` starts the walk; the loop adds the `+0x42` halfword and
///   loads `4(r6)` while `r6 != 0` and `0xC(r6) != 1`. With a node it
///   subtracts `node+0xAC..0xB4` from `points+0xAC..0xB4`; otherwise it
///   subtracts `r4+0xA4`, `+0xA8`, `+0xAC` from the `points` triple. The
///   squared length is compared with `0xFFFFBF78(r2)` (`0x8042EFF8`,
///   `1.1920929e-7`); `bl 0x80237BA0` plus `ps_muls0` stores normalise it,
///   else `r31+0x98..+0xA0` is copied.
///
/// # Arguments
/// * `out` - three-float destination (`r3`/`r30`).
/// * `owner` - object whose word at `+0` is the descriptor, whose `+0xA4`,
///   `+0xA8`, `+0xAC` are the no-node source, and whose `+0x98..+0xA0` is the
///   fallback (`r4`/`r31`).
/// * `points` - object whose `+0xAC..+0xB4` is the first source and whose word
///   at the descriptor's `+0x42` offset roots the node chain (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `out` must be writable for 12 bytes; `owner` must be readable through
/// `+0xAC`; `points` must be readable through `+0xB4` and the node chain must
/// be null-terminated. Each node reached must be readable at `+0x0C`,
/// `+0x04`, `+0xAC..+0xB4`.
///
/// # Confidence
/// medium - the walk, both subtract arms, the squared-length chain and the
/// normalise/fallback split are literal; the node record layout and the
/// `+0x42` stride are inferred from the accesses.
pub unsafe fn normalise_list_direction_802a5b90(out: usize, owner: usize, points: usize) {
    let out_view = Vec3 { addr: out as u32 };
    let owner_view = Obj8029eec0::at(owner);
    let points_view = Obj8029eec0Node::at(points);
    let descriptor = owner_view.unk_0() as usize;
    let descriptor_view = Obj8029f7e0Descriptor::at(descriptor);
    let stride = descriptor_view.stride() as usize;
    let mut node = read_u32(points.wrapping_add(stride).wrapping_add(0x04)) as usize;
    while node != 0 && Obj8029eec0Node::at(node).state() != 1 {
        let step = descriptor_view.stride() as usize;
        node = read_u32(node.wrapping_add(step).wrapping_add(0x04)) as usize;
    }

    let (x, y, z) = if node != 0 {
        (
            points_view.position() - Obj8029eec0Node::at(node).position(),
            points_view.unk_b0() - Obj8029eec0Node::at(node).unk_b0(),
            points_view.unk_b4() - Obj8029eec0Node::at(node).unk_b4(),
        )
    } else {
        (
            points_view.position() - owner_view.unk_a4(),
            points_view.unk_b0() - owner_view.unk_a8(),
            points_view.unk_b4() - owner_view.unk_ac(),
        )
    };
    out_view.set_x(x);
    out_view.set_y(y);
    out_view.set_z(z);

    let y2 = platform::fmuls(y as f64, y as f64);
    let z2 = platform::fmuls(z as f64, z as f64);
    let xy = platform::fmadds(x as f64, x as f64, y2 as f64);
    let length2 = platform::fadds(xy as f64, z2 as f64);
    if !(length2 < read_f32(0x8042_EFF8)) {
        let rsqrt = crate::platform::guest_fn!(0x8023_7BA0usize, fn(f32) -> f32);
        let scale = rsqrt(length2);
        out_view.set_x(platform::fmuls(x as f64, scale as f64));
        out_view.set_y(platform::fmuls(y as f64, scale as f64));
        out_view.set_z(platform::fmuls(z as f64, scale as f64));
    } else {
        out_view.set_x(owner_view.fallback_dir());
        out_view.set_y(owner_view.unk_9c());
        out_view.set_z(owner_view.unk_a0());
    }
}

// ===========================================================================
// Lane P55 (refslices/r21) - three unreferenced `blr` leaves and one
// unreferenced `stwu` body in `0x802695BC..0x80271D20`
// ===========================================================================
//
// `scan-text.mjs` found these starts in executable `.text` that no data word
// in `main.dol` names. The three `blr` starts were re-read from
// `work/dol/main.elf`: each body is exactly one `blr` (`0x4E800020`), the
// preceding word is a tail branch and the next body follows immediately after
// the padding. The `stwu` start at `0x80271D20` is the real find: a 268-byte
// sequence-control step that the `refslices/r21` scan had no owner for.
//
// The other `stwu` start in the slice (`0x8026E2B0`) is a large mixed
// decoder/parser body and is left for a later pass; see
// `work/phase15/lane-P55.md`.

/// `0x8027B5F0` - returns the sequence-manager singleton (no arguments).
const SEQ_MANAGER: usize = 0x8027_B5F0;

/// `0x801B2E60` - takes the sequence mutex at `manager + 0x354`.
const MUTEX_LOCK: usize = 0x801B_2E60;

/// `0x801B2F40` - releases the sequence mutex at `manager + 0x354`.
const MUTEX_UNLOCK: usize = 0x801B_2F40;

/// `0x802720A0` - drains the control object until its clock runs out.
const FUN_802720A0: usize = 0x8027_20A0;

/// `0x80271E30` - fast-forwards the control object by a step count.
const FUN_80271E30: usize = 0x8027_1E30;

/// `0x80273560` - refreshes one track's voices from its envelopes.
const FUN_80273560: usize = 0x8027_3560;

/// `r2 - 0x468C` -> `0x8042E9F4`: the small-data clock base that
/// [`nw4r_snd_seq_player_update_tick`] calls `base`; [`step_sequence_tracks_80271d20`] compares the control
/// object's `+0xE0` play clock against it.
const SDA2_CLOCK_BASE: usize = 0x8042_E9F4;

/// Takes the sequence mutex at `manager + 0x354`.
///
/// # Safety
/// `0x8027B5F0` must return a live sequence manager.
unsafe fn lock_seq_mutex() {
    let manager = call0_u32(SEQ_MANAGER);
    platform::call1(MUTEX_LOCK, manager.wrapping_add(0x354));
}

/// Releases the sequence mutex at `manager + 0x354`.
///
/// # Safety
/// Every call must match an earlier [`lock_seq_mutex`] on the same manager.
unsafe fn unlock_seq_mutex() {
    let manager = call0_u32(SEQ_MANAGER);
    platform::call1(MUTEX_UNLOCK, manager.wrapping_add(0x354));
}

// ---------------------------------------------------------------------------
// 0x802695BC - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802695BC`.
/// - Address: `0x802695BC`, extent `4` bytes, the single word `blr` at
///   `0x802695BC`; the preceding word is the `b 0x8022A440` at `0x802695B8`,
///   and the next body starts `lwz r3,0x74(r3)` at `0x802695C0`.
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
pub unsafe fn noop_802695bc() {}

// ---------------------------------------------------------------------------
// 0x8026FEBC - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026FEBC`.
/// - Address: `0x8026FEBC`, extent `4` bytes, the single word `blr` at
///   `0x8026FEBC`; the preceding word is the `b 0x8022B150` at `0x8026FEB8`,
///   and the next body starts `lwz r3,0x174(r3)` at `0x8026FEC0`.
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
pub unsafe fn noop_8026febc() {}

// ---------------------------------------------------------------------------
// 0x80270400 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80270400`.
/// - Address: `0x80270400`, extent `4` bytes, the single word `blr` at
///   `0x80270400`; the preceding word is the `b 0x801E1E20` at `0x802703FC`,
///   and three zero words follow, then `stwu r1,-0x40(r1)` at `0x80270410`.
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
pub unsafe fn noop_80270400() {}

// ---------------------------------------------------------------------------
// 0x80271D20 - one sequence-control clock step (drain or fast-forward)
// ---------------------------------------------------------------------------

/// Applies one control-object step: drains or fast-forwards, then refreshes
/// every live track.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80271D20`.
/// - Address: `0x80271D20`, extent `268` bytes, ending at the `bclr 20,0` at
///   `0x80271E28`; one zero word follows and the next body starts at
///   `0x80271E30` ([`crate::audio::seq::nw4r_snd_seq_player_update_tick`]).
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r21.tsv`); its only direct reference is the four-byte tail
///   thunk at `0x8026E200` (`b 0x80271D20`).
/// - Observed: lock the sequence mutex (`0x8027B5F0()` + `0x354`), then
///   return through a matching unlock when byte `+0xCC` is zero and again when
///   `+0xCD` is zero. Otherwise: when the word at `+0xDC` is non-zero, or the
///   single at `+0xE0` is greater than the `r2-0x468C` constant, call
///   `0x802720A0(this)`; else when byte `+0xCE` is zero, call
///   `0x80271E30(this, 3)`. Then take the mutex again, walk the 16 track
///   pointers at `+0x100 + i*4` and call `0x80273560(track)` for each
///   non-null one, and release the mutex twice. Every `bc 4,` guard branches
///   when its condition is false, so each zero test falls into the early
///   return, the same shape `0x80271820` uses for `+0xCC`.
///
/// # Arguments
/// * `this` - `r3`, the sequence-control object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live control object: `+0x100..+0x13C` must be readable
/// track words, and the `0x8027B5F0` manager must be initialised.
///
/// # Confidence
/// medium - every branch, offset, call and mutex pair is literal; the
/// small-data clock base is read at run time, and the field roles are the ones
/// `nw4r_snd_seq_player_skip`, `nw4r_snd_seq_player_stop` and `nw4r_snd_seq_player_update_tick` already established for
/// the same object.
pub unsafe fn step_sequence_tracks_80271d20(this: usize) {
    let obj80271d20 = Obj80271d20::at(this);
    lock_seq_mutex();

    if obj80271d20.unk_cc() == 0 {
        unlock_seq_mutex();
        return;
    }

    if obj80271d20.unk_cd() == 0 {
        unlock_seq_mutex();
        return;
    }

    if obj80271d20.unk_dc() != 0 || obj80271d20.unk_e0() > read_f32(SDA2_CLOCK_BASE) {
        platform::call1(FUN_802720A0, this as u32);
    } else if obj80271d20.unk_ce() == 0 {
        platform::call2(FUN_80271E30, this as u32, 3);
    }

    lock_seq_mutex();

    let mut slot = 0usize;
    while slot < 16 {
        let track = Obj80271d20::at(this).unk_100_by_4(slot);
        if track != 0 {
            platform::call1(FUN_80273560, track);
        }
        slot += 1;
    }

    unlock_seq_mutex();
    unlock_seq_mutex();
}

// ---------------------------------------------------------------------------
// 0x802DDEEC - empty leaf (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802DDEEC`.
/// - Address: `0x802DDEEC`, extent `4` bytes, the single word `blr` at
///   `0x802DDEEC`; the preceding word is `b 0x802DDEA8` at `0x802DDEE8` and
///   the following word is the `stwu r1,-0x70(r1)` prologue of the tabled
///   `two_exp` at `0x802DDEF0`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r24.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. The preceding `b` loops back inside `str2dec`
///   (`0x802DDE04..0x802DDEEC`), so this is the unreachable slot immediately
///   before the next tabled function; it is still the only word at this
///   address and no branch or data word targets it.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the 4-byte body is exactly one `blr`, but the preceding branch
/// re-enters the previous body instead of leaving it, so a reviewer may prefer
/// to treat this word as that body's dead epilogue.
pub unsafe fn noop_802ddeec() {}

// ---------------------------------------------------------------------------
// 0x802E9394 - empty leaf (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802E9394`.
/// - Address: `0x802E9394`, extent `4` bytes, the single word `blr` at
///   `0x802E9394`; the preceding word is the tail branch `b 0x802E8E54` at
///   `0x802E9390` (inside `init_metro_trk`) and the following word is
///   `addi r1,r1,-4` at `0x802E9398`, the tabled `init_metro_trk_bba`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r24.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. The preceding `b` leaves the previous body for
///   `0x802E8E54`, so the walk stops before this word, and no branch or data
///   word targets it.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the preceding instruction is
/// the tail branch of the preceding body, and nothing references the address.
pub unsafe fn noop_802e9394() {}

// ---------------------------------------------------------------------------
// 0x802E9428 - empty leaf (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802E9428`.
/// - Address: `0x802E9428`, extent `4` bytes, the single word `blr` at
///   `0x802E9428`; the preceding word is the tail branch `b 0x802E8E54` at
///   `0x802E9424` (inside `init_metro_trk_bba`) and the following word is
///   `b 0x802E9874` at `0x802E942C`, the tabled `enable_metro_trkinterrupts`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r24.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. The preceding `b` leaves the previous body for
///   `0x802E8E54`, and no branch or data word targets this address.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the preceding instruction is
/// the tail branch of the preceding body, and nothing references the address.
pub unsafe fn noop_802e9428() {}

// ---------------------------------------------------------------------------
// 0x802EA9B0 - empty leaf (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802EA9B0`.
/// - Address: `0x802EA9B0`, extent `4` bytes, the single word `blr` at
///   `0x802EA9B0`; the preceding word is the tail branch `b 0x802E90B8` at
///   `0x802EA9AC` (inside `trkreset_buffer`) and the following word is
///   `cmpli cr0,4,r4,0x880` at `0x802EA9B4`, the tabled `trk_set_buffer_position`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r24.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. The preceding `b` leaves the previous body for
///   `0x802E90B8`, and no branch or data word targets this address.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the preceding instruction is
/// the tail branch of the preceding body, and nothing references the address.
pub unsafe fn noop_802ea9b0() {}

// ===========================================================================
// Lane P57 (refslices/r23) - eight unreferenced `stwu` bodies and seven
// unreferenced `blr` leaves in `0x802A6200..0x802DD0DC`
// ===========================================================================
//
// `scan-text.mjs` found these starts in executable `.text` that no data word
// in `main.dol` names. Each `stwu` start is preceded by a `blr`, an
// unconditional branch or zero words; each `blr` start is preceded by the
// previous function's own terminator so it cannot be that function's
// fall-through epilogue. The neighbours that are *not* functions - loop-exit
// returns and switch arms - are listed with their preceding branches in
// `work/phase15/lane-P57.md`.

/// `r2 - 0x4088` -> `0x8042EFF8`: the `1.1920929e-7` vector epsilon the
/// `0x802A62xx` pair compares a squared length against.
const VEC_EPSILON_62: usize = 0x8042_EFF8;

/// `r2 - 0x4060` -> `0x8042F020`: the same `1.1920929e-7` value from the other
/// small-data cell, used by the `0x802AAB..` pair.
const VEC_EPSILON_AB: usize = 0x8042_F020;

/// Squared length exactly as `ps_mul` / fused `ps_madd` / `ps_sum0` compute it:
/// `[y*y, z*z]`, then `x*x + y*y`, then `+ z*z`.
fn vector_square_length(v: &[f32; 3]) -> f32 {
    let yy = platform::fmuls(v[1] as f64, v[1] as f64) as f64;
    let zz = platform::fmuls(v[2] as f64, v[2] as f64) as f64;
    platform::fadds(platform::fmadds(v[0] as f64, v[0] as f64, yy) as f64, zz)
}

/// In-place normalisation of a three-float vector: below `epsilon` the
/// `fallback` triple replaces it, otherwise `0x80237BA0` supplies the
/// reciprocal square root and each component is scaled (`ps_muls0`).
///
/// # Safety
/// The `fallback` triple must already have been read from guest memory by the
/// caller; `v` itself is a local copy.
unsafe fn vector_normalize3(v: &mut [f32; 3], epsilon: f32, fallback: [f32; 3]) {
    let length2 = vector_square_length(v);
    if !(length2 < epsilon) {
        let rsqrt = crate::platform::guest_fn!(0x8023_7BA0usize, fn(f32) -> f32);
        let scale = rsqrt(length2);
        v[0] = platform::fmuls(v[0] as f64, scale as f64);
        v[1] = platform::fmuls(v[1] as f64, scale as f64);
        v[2] = platform::fmuls(v[2] as f64, scale as f64);
    } else {
        *v = fallback;
    }
}

/// Builds `points - node` (or `points - owner+0xA4`), normalises it and writes
/// the direction at `out`, falling back to `owner+0x98..+0xA0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802AABB0`.
/// - Address: `0x802AABB0`, extent `284` bytes, ending at the `bclr 20,0` at
///   `0x802AACC8`; one zero word separates it from `0x802AACD0`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: `lwz r7,0(r4)` / `lhz r0,0x42(r7)` / `add r6,r5,r0` /
///   `lwz r6,4(r6)` starts the node walk and each step adds the same `+0x42`
///   halfword before loading `4(r6)`, while `r6 != 0` and `lwz 0xC(r6) != 1`.
///   With a node the vector is `points+0xAC..+0xB4` minus `node+0xAC..+0xB4`;
///   otherwise it is the same `points` triple minus `owner+0xA4`, `+0xA8`,
///   `+0xAC`. `ps_mul`/`ps_madd`/`ps_sum0` build the squared length, `fcmpo`
///   compares it with `0x8042F020` (`1.1920929e-7`), and `bl 0x80237BA0` plus
///   `ps_muls0` scale the three stored words; below the epsilon
///   `owner+0x98..+0xA0` is copied instead.
///
/// # Arguments
/// * `out` - three-float destination (`r3`/`r30`).
/// * `owner` - object whose word at `+0` is the descriptor, whose `+0xA4`,
///   `+0xA8`, `+0xAC` are the no-node source and whose `+0x98..+0xA0` is the
///   fallback (`r4`/`r31`).
/// * `points` - object whose `+0xAC..+0xB4` is the first source and whose
///   descriptor-strided word roots the node chain (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `out` must be writable for 12 bytes; the node chain must be null-terminated
/// and every node readable at `+0x0C`, `+0x04` and `+0xAC..+0xB4`.
///
/// # Confidence
/// medium - the walk, both subtract arms, the epsilon, the normalise call and
/// the fallback copy are literal; the objects' roles are inferred from the
/// offsets.
pub unsafe fn normalise_list_direction_802aabb0(out: usize, owner: usize, points: usize) {
    let out_view = Vec3 { addr: out as u32 };
    let owner_view = Obj8029eec0::at(owner);
    let points_view = Obj8029eec0Node::at(points);
    let descriptor = owner_view.unk_0() as usize;
    let descriptor_view = Obj8029f7e0Descriptor::at(descriptor);
    let stride = descriptor_view.stride() as usize;
    let mut node = read_u32(points.wrapping_add(stride).wrapping_add(0x04)) as usize;
    while node != 0 && Obj8029eec0Node::at(node).state() != 1 {
        let step = descriptor_view.stride() as usize;
        node = read_u32(node.wrapping_add(step).wrapping_add(0x04)) as usize;
    }

    let (x, y, z) = if node != 0 {
        (
            points_view.position() - Obj8029eec0Node::at(node).position(),
            points_view.unk_b0() - Obj8029eec0Node::at(node).unk_b0(),
            points_view.unk_b4() - Obj8029eec0Node::at(node).unk_b4(),
        )
    } else {
        (
            points_view.position() - owner_view.unk_a4(),
            points_view.unk_b0() - owner_view.unk_a8(),
            points_view.unk_b4() - owner_view.unk_ac(),
        )
    };
    out_view.set_x(x);
    out_view.set_y(y);
    out_view.set_z(z);

    let mut vector = [out_view.x(), out_view.y(), out_view.z()];
    vector_normalize3(
        &mut vector,
        read_f32(VEC_EPSILON_AB),
        [
            owner_view.fallback_dir(),
            owner_view.unk_9c(),
            owner_view.unk_a0(),
        ],
    );
    out_view.set_x(vector[0]);
    out_view.set_y(vector[1]);
    out_view.set_z(vector[2]);
}

/// Combines two list descendants into one normalised direction at `out`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A6200`.
/// - Address: `0x802A6200`, extent `552` bytes, ending at the `bclr 20,0` at
///   `0x802A6424`; two zero words precede `0x802A6430`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: `lwz r6,0(r4)` / `lhz r3,0x42(r6)` roots two walks from
///   `points+stride` (advancing by `stride`) and `points+stride+4` (advancing
///   by `stride+4`), both stopping when the word at `+0x0C` is `1`. The first
///   triple is `node+0xAC..+0xB4 - points+0xAC..+0xB4` (all zero when the walk
///   is null); the second is `node2+0xAC..+0xB4 - points+0xAC..+0xB4`, or
///   `owner+0xA4`, `+0xA8`, `+0xAC` minus the `points` triple when `node2` is
///   null. Both are normalised against `0x8042EFF8`; `out` is their difference,
///   normalised again with `owner+0x98..+0xA0` as the fallback.
///
/// # Arguments
/// * `out` - three-float destination (`r3`/`r30`).
/// * `owner` - object whose word at `+0` is the descriptor, whose `+0xA4`,
///   `+0xA8`, `+0xAC` feed the second walk's no-node arm and whose
///   `+0x98..+0xA0` is the final fallback (`r4`/`r31`).
/// * `points` - object whose `+0xAC..+0xB4` is subtracted and whose
///   descriptor-strided words root the two walks (`r5`/`r27`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `out` must be writable for 12 bytes; both node chains must be
/// null-terminated and every node readable at `+0x0C`, `+0x04`, `+0xAC..+0xB4`.
///
/// # Confidence
/// medium - both walks, every subtract arm, the epsilon and the normalise
/// ladder are literal; the objects' roles are inferred from the offsets.
pub unsafe fn combine_node_directions_802a6200(out: usize, owner: usize, points: usize) {
    let out_view = Vec3 { addr: out as u32 };
    let owner_view = Obj8029eec0::at(owner);
    let points_view = Obj8029eec0Node::at(points);
    let descriptor = owner_view.unk_0() as usize;
    let descriptor_view = Obj8029f7e0Descriptor::at(descriptor);
    let stride = descriptor_view.stride() as usize;

    let mut first = read_u32(points.wrapping_add(stride)) as usize;
    while first != 0 && Obj8029eec0Node::at(first).state() != 1 {
        let step = descriptor_view.stride() as usize;
        first = read_u32(first.wrapping_add(step)) as usize;
    }
    let mut second = read_u32(points.wrapping_add(stride).wrapping_add(0x04)) as usize;
    while second != 0 && Obj8029eec0Node::at(second).state() != 1 {
        let step = descriptor_view.stride() as usize;
        second = read_u32(second.wrapping_add(step).wrapping_add(0x04)) as usize;
    }

    let mut from_first = [0.0f32; 3];
    if first != 0 {
        from_first = [
            Obj8029eec0Node::at(first).position() - points_view.position(),
            Obj8029eec0Node::at(first).unk_b0() - points_view.unk_b0(),
            Obj8029eec0Node::at(first).unk_b4() - points_view.unk_b4(),
        ];
        let unscaled = from_first;
        vector_normalize3(&mut from_first, read_f32(VEC_EPSILON_62), unscaled);
    }

    let mut from_second = if second != 0 {
        [
            Obj8029eec0Node::at(second).position() - points_view.position(),
            Obj8029eec0Node::at(second).unk_b0() - points_view.unk_b0(),
            Obj8029eec0Node::at(second).unk_b4() - points_view.unk_b4(),
        ]
    } else {
        [
            owner_view.unk_a4() - points_view.position(),
            owner_view.unk_a8() - points_view.unk_b0(),
            owner_view.unk_ac() - points_view.unk_b4(),
        ]
    };
    let unscaled = from_second;
    vector_normalize3(&mut from_second, read_f32(VEC_EPSILON_62), unscaled);

    let mut direction = [
        from_first[0] - from_second[0],
        from_first[1] - from_second[1],
        from_first[2] - from_second[2],
    ];
    out_view.set_x(direction[0]);
    out_view.set_y(direction[1]);
    out_view.set_z(direction[2]);
    vector_normalize3(
        &mut direction,
        read_f32(VEC_EPSILON_62),
        [
            owner_view.fallback_dir(),
            owner_view.unk_9c(),
            owner_view.unk_a0(),
        ],
    );
    out_view.set_x(direction[0]);
    out_view.set_y(direction[1]);
    out_view.set_z(direction[2]);
}

/// Byte-identical twin of [`combine_node_directions_802a6200`] at a second start.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802AB220`.
/// - Address: `0x802AB220`, extent `552` bytes, ending at the `bclr 20,0` at
///   `0x802AB444`; two zero words precede `0x802AB450`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: every instruction word equals the [`combine_node_directions_802a6200`] body apart
///   from the two `bl` displacements (same two walks, same subtract arms,
///   same `ps_mul`/`ps_madd`/`ps_sum0` and `0x80237BA0` ladder, epsilon at
///   `0x8042F020`).
///
/// # Arguments
/// * `out` - three-float destination (`r3`).
/// * `owner` - descriptor holder and fallback source (`r4`).
/// * `points` - subtracted position and walk root (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same as [`combine_node_directions_802a6200`].
///
/// # Confidence
/// medium - instruction-for-instruction equal to [`combine_node_directions_802a6200`]; only the
/// objects' roles are inferred.
pub unsafe fn combine_node_directions_802ab220(out: usize, owner: usize, points: usize) {
    let out_view = Vec3 { addr: out as u32 };
    let owner_view = Obj8029eec0::at(owner);
    let points_view = Obj8029eec0Node::at(points);
    let descriptor = owner_view.unk_0() as usize;
    let descriptor_view = Obj8029f7e0Descriptor::at(descriptor);
    let stride = descriptor_view.stride() as usize;

    let mut first = read_u32(points.wrapping_add(stride)) as usize;
    while first != 0 && Obj8029eec0Node::at(first).state() != 1 {
        let step = descriptor_view.stride() as usize;
        first = read_u32(first.wrapping_add(step)) as usize;
    }
    let mut second = read_u32(points.wrapping_add(stride).wrapping_add(0x04)) as usize;
    while second != 0 && Obj8029eec0Node::at(second).state() != 1 {
        let step = descriptor_view.stride() as usize;
        second = read_u32(second.wrapping_add(step).wrapping_add(0x04)) as usize;
    }

    let mut from_first = [0.0f32; 3];
    if first != 0 {
        from_first = [
            Obj8029eec0Node::at(first).position() - points_view.position(),
            Obj8029eec0Node::at(first).unk_b0() - points_view.unk_b0(),
            Obj8029eec0Node::at(first).unk_b4() - points_view.unk_b4(),
        ];
        let unscaled = from_first;
        vector_normalize3(&mut from_first, read_f32(VEC_EPSILON_AB), unscaled);
    }

    let mut from_second = if second != 0 {
        [
            Obj8029eec0Node::at(second).position() - points_view.position(),
            Obj8029eec0Node::at(second).unk_b0() - points_view.unk_b0(),
            Obj8029eec0Node::at(second).unk_b4() - points_view.unk_b4(),
        ]
    } else {
        [
            owner_view.unk_a4() - points_view.position(),
            owner_view.unk_a8() - points_view.unk_b0(),
            owner_view.unk_ac() - points_view.unk_b4(),
        ]
    };
    let unscaled = from_second;
    vector_normalize3(&mut from_second, read_f32(VEC_EPSILON_AB), unscaled);

    let mut direction = [
        from_first[0] - from_second[0],
        from_first[1] - from_second[1],
        from_first[2] - from_second[2],
    ];
    out_view.set_x(direction[0]);
    out_view.set_y(direction[1]);
    out_view.set_z(direction[2]);
    vector_normalize3(
        &mut direction,
        read_f32(VEC_EPSILON_AB),
        [
            owner_view.fallback_dir(),
            owner_view.unk_9c(),
            owner_view.unk_a0(),
        ],
    );
    out_view.set_x(direction[0]);
    out_view.set_y(direction[1]);
    out_view.set_z(direction[2]);
}

/// Combines the two descendants' normalised directions, zeroing either arm
/// when its walk or normalise step fails.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802AACD0`.
/// - Address: `0x802AACD0`, extent `632` bytes, ending at the `bclr 20,0` at
///   `0x802AAF44`; two zero words precede `0x802AAF50`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: the two walks are [`combine_node_directions_802a6200`]'s (`points+stride` and
///   `points+stride+4`), but a null walk leaves its vector at zero instead of
///   subtracting `owner+0xA4`, and a failed normalise zeroes the arm's stack
///   triple (`0x2C..0x34` or `0x20..0x28`). `out` is `first - second`,
///   normalised against `0x8042F020` with `owner+0x98..+0xA0` as fallback.
///
/// # Arguments
/// * `out` - three-float destination (`r3`/`r30`).
/// * `owner` - object whose word at `+0` is the descriptor and whose
///   `+0x98..+0xA0` is the final fallback (`r4`/`r31`).
/// * `points` - object whose `+0xAC..+0xB4` is subtracted and whose
///   descriptor-strided words root both walks (`r5`/`r27`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `out` must be writable for 12 bytes; both node chains must be
/// null-terminated and every node readable at `+0x0C`, `+0x04`, `+0xAC..+0xB4`.
///
/// # Confidence
/// medium - both walks, the zero arms, the epsilon and the normalise ladder
/// are literal; the objects' roles are inferred from the offsets.
pub unsafe fn combine_node_directions_802aacd0(out: usize, owner: usize, points: usize) {
    let out_view = Vec3 { addr: out as u32 };
    let owner_view = Obj8029eec0::at(owner);
    let points_view = Obj8029eec0Node::at(points);
    let descriptor = owner_view.unk_0() as usize;
    let descriptor_view = Obj8029f7e0Descriptor::at(descriptor);
    let stride = descriptor_view.stride() as usize;

    let mut first = read_u32(points.wrapping_add(stride)) as usize;
    while first != 0 && Obj8029eec0Node::at(first).state() != 1 {
        let step = descriptor_view.stride() as usize;
        first = read_u32(first.wrapping_add(step)) as usize;
    }
    let mut second = read_u32(points.wrapping_add(stride).wrapping_add(0x04)) as usize;
    while second != 0 && Obj8029eec0Node::at(second).state() != 1 {
        let step = descriptor_view.stride() as usize;
        second = read_u32(second.wrapping_add(step).wrapping_add(0x04)) as usize;
    }

    let mut from_first = [0.0f32; 3];
    if first != 0 {
        from_first = [
            Obj8029eec0Node::at(first).position() - points_view.position(),
            Obj8029eec0Node::at(first).unk_b0() - points_view.unk_b0(),
            Obj8029eec0Node::at(first).unk_b4() - points_view.unk_b4(),
        ];
        vector_normalize3(&mut from_first, read_f32(VEC_EPSILON_AB), [0.0; 3]);
    }

    let mut from_second = [0.0f32; 3];
    if second != 0 {
        from_second = [
            Obj8029eec0Node::at(second).position() - points_view.position(),
            Obj8029eec0Node::at(second).unk_b0() - points_view.unk_b0(),
            Obj8029eec0Node::at(second).unk_b4() - points_view.unk_b4(),
        ];
        vector_normalize3(&mut from_second, read_f32(VEC_EPSILON_AB), [0.0; 3]);
    }

    let mut direction = [
        from_first[0] - from_second[0],
        from_first[1] - from_second[1],
        from_first[2] - from_second[2],
    ];
    vector_normalize3(
        &mut direction,
        read_f32(VEC_EPSILON_AB),
        [
            owner_view.fallback_dir(),
            owner_view.unk_9c(),
            owner_view.unk_a0(),
        ],
    );
    out_view.set_x(direction[0]);
    out_view.set_y(direction[1]);
    out_view.set_z(direction[2]);
}

/// Like [`combine_node_directions_802aacd0`], but each walk restarts from a descriptor-owned node
/// when its strided root is null.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802AAF50`.
/// - Address: `0x802AAF50`, extent `712` bytes, ending at the `bclr 20,0` at
///   `0x802AB214`; two zero words precede `0x802AB220`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: the first walk starts at `points+stride`; if that word is null
///   the body reloads `descriptor+0x3C` and walks that with the same
///   `stride+4` step. The second starts at `points+stride+4` and falls back to
///   `descriptor+0x38`. Both normalise as in [`combine_node_directions_802aacd0`] (zero on failure,
///   epsilon `0x8042F020`); `out` is `first - second`, normalised with
///   `owner+0x98..+0xA0` as the fallback.
///
/// # Arguments
/// * `out` - three-float destination (`r3`/`r29`).
/// * `owner` - object whose word at `+0` is the descriptor and whose
///   `+0x98..+0xA0` is the final fallback (`r4`/`r30`).
/// * `points` - object whose `+0xAC..+0xB4` is subtracted and whose
///   descriptor-strided words root both walks (`r5`/`r31`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `out` must be writable for 12 bytes; all four chains must be
/// null-terminated and every node readable at `+0x0C`, `+0x04`, `+0xAC..+0xB4`.
///
/// # Confidence
/// medium - both walks, the two descriptor fallbacks, the epsilon and the
/// normalise ladder are literal; the objects' roles are inferred.
pub unsafe fn combine_node_directions_802aaf50(out: usize, owner: usize, points: usize) {
    let out_view = Vec3 { addr: out as u32 };
    let owner_view = Obj8029eec0::at(owner);
    let points_view = Obj8029eec0Node::at(points);
    let descriptor = owner_view.unk_0() as usize;
    let descriptor_view = Obj8029f7e0Descriptor::at(descriptor);
    let stride = descriptor_view.stride() as usize;

    let mut first = read_u32(points.wrapping_add(stride)) as usize;
    while first != 0 && Obj8029eec0Node::at(first).state() != 1 {
        let step = descriptor_view.stride() as usize;
        first = read_u32(first.wrapping_add(step)) as usize;
    }
    if first == 0 {
        first = descriptor_view.first_root() as usize;
        while first != 0 && Obj8029eec0Node::at(first).state() != 1 {
            let step = descriptor_view.stride() as usize;
            first = read_u32(first.wrapping_add(step)) as usize;
        }
    }

    let mut second = read_u32(points.wrapping_add(stride).wrapping_add(0x04)) as usize;
    while second != 0 && Obj8029eec0Node::at(second).state() != 1 {
        let step = descriptor_view.stride() as usize;
        second = read_u32(second.wrapping_add(step).wrapping_add(0x04)) as usize;
    }
    if second == 0 {
        second = descriptor_view.second_root() as usize;
        while second != 0 && Obj8029eec0Node::at(second).state() != 1 {
            let step = descriptor_view.stride() as usize;
            second = read_u32(second.wrapping_add(step).wrapping_add(0x04)) as usize;
        }
    }

    let mut from_first = [0.0f32; 3];
    if first != 0 {
        from_first = [
            Obj8029eec0Node::at(first).position() - points_view.position(),
            Obj8029eec0Node::at(first).unk_b0() - points_view.unk_b0(),
            Obj8029eec0Node::at(first).unk_b4() - points_view.unk_b4(),
        ];
        vector_normalize3(&mut from_first, read_f32(VEC_EPSILON_AB), [0.0; 3]);
    }

    let mut from_second = [0.0f32; 3];
    if second != 0 {
        from_second = [
            Obj8029eec0Node::at(second).position() - points_view.position(),
            Obj8029eec0Node::at(second).unk_b0() - points_view.unk_b0(),
            Obj8029eec0Node::at(second).unk_b4() - points_view.unk_b4(),
        ];
        vector_normalize3(&mut from_second, read_f32(VEC_EPSILON_AB), [0.0; 3]);
    }

    let mut direction = [
        from_first[0] - from_second[0],
        from_first[1] - from_second[1],
        from_first[2] - from_second[2],
    ];
    vector_normalize3(
        &mut direction,
        read_f32(VEC_EPSILON_AB),
        [
            owner_view.fallback_dir(),
            owner_view.unk_9c(),
            owner_view.unk_a0(),
        ],
    );
    out_view.set_x(direction[0]);
    out_view.set_y(direction[1]);
    out_view.set_z(direction[2]);
}

/// `0x8019FA00` - U8 archive member-index lookup (path string).
const ARC_FIND_INDEX: usize = 0x8019_FA00;

/// `0x8019FEA0` - U8 archive chdir (requires a directory node).
const ARC_SET_CURRENT_DIR: usize = 0x8019_FEA0;

/// `0x8019F9B0` - U8 archive file-info block by index.
const ARC_FILE_INFO_BY_INDEX: usize = 0x8019_F9B0;

/// `0x8019FE50` - U8 archive data pointer from a file-info block.
const ARC_FILE_DATA: usize = 0x8019_FE50;

/// `0x8019FE80` - U8 archive file size from a file-info block.
const ARC_FILE_INFO_SIZE: usize = 0x8019_FE80;

/// `0x8019FE90` - no-op U8 close.
const ARC_FILE_CLOSE: usize = 0x8019_FE90;

/// `0x802B6410` - recursive U8 4CC member scan.
const ARC_SCAN_4CC: usize = 0x802B_6410;

/// `r13 - 0x5B74` -> `0x80429B0C`: the SDA1 `".."` path that restores the
/// archive's parent directory after the lookup.
const ARC_PARENT_DIR: u32 = 0x8042_9B0C;

/// Resolves a U8 member by a 4CC word (or by the caller's path when that word
/// is zero), reports its size and returns its data pointer.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802B64E0`.
/// - Address: `0x802B64E0`, extent `320` bytes, ending at the `bclr 20,0` at
///   `0x802B661C`; the next body starts immediately at `0x802B6620`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: `0x802DCD70` is the `__savegprlr_26` stub, so `r3..r7` are
///   live-in; `r31` starts at `-1`. `bl 0x8019FA00(handle, path)` and then
///   `bl 0x8019FEA0(handle, path)` gate the body (a `-1` or `0` result skips
///   to the return). When the 4CC `r5` is zero, `bl 0x802B6410(handle, r6)`
///   yields the index; otherwise the four big-endian bytes of `r5` plus a NUL
///   are written to `r1+8`, looked up by the same `0x8019FA00`/`0x8019FEA0`
///   pair, and `bl 0x8019FA00(handle, r6)` yields the index. Both arms then
///   `bl 0x8019FEA0(handle, "..")`. A `-1` index returns `0`; else
///   `bl 0x8019F9B0(handle, index, r1+0x10)`, `bl 0x8019FE50(info)` is the
///   result, `bl 0x8019FE80(info)` is stored at `r7` when non-null, and
///   `bl 0x8019FE90()` closes.
///
/// # Arguments
/// * `handle` - U8 archive handle (`r3`/`r26`).
/// * `path` - first member name or path string (`r4`/`r27`).
/// * `code` - 4CC selector; zero uses `other` as the name directly
///   (`r5`/`r28`).
/// * `other` - second name or path (`r6`/`r29`).
/// * `size_out` - optional word that receives the member size (`r7`/`r30`).
///
/// # Returns
/// The member's data pointer, or `0` when a lookup or chdir failed.
///
/// # Safety
/// `handle` must be a live U8 handle for all six archive calls; `path` and
/// `other` must be readable NUL-terminated guest strings, and `size_out` must
/// be null or writable for one word.
///
/// # Confidence
/// medium - every call, register, byte order and branch is literal; the
/// lookup's purpose is inferred from the already-translated archive helpers.
pub unsafe fn lookup_member_data_802b64e0(
    handle: usize,
    path: u32,
    code: u32,
    other: u32,
    size_out: usize,
) -> u32 {
    let mut index = u32::MAX;
    if platform::call2(ARC_FIND_INDEX, handle as u32, path) != u32::MAX
        && platform::call2(ARC_SET_CURRENT_DIR, handle as u32, path) != 0
    {
        if code == 0 {
            index = platform::call2(ARC_SCAN_4CC, handle as u32, other);
            platform::call2(ARC_SET_CURRENT_DIR, handle as u32, ARC_PARENT_DIR);
        } else {
            let mut bytes = [0u8; 8];
            bytes[..4].copy_from_slice(&code.to_be_bytes());
            let name = GuestLocal::at_frame(8, bytes);
            let name_addr = name.as_ptr() as u32;
            if platform::call2(ARC_FIND_INDEX, handle as u32, name_addr) != u32::MAX
                && platform::call2(ARC_SET_CURRENT_DIR, handle as u32, name_addr) != 0
            {
                index = platform::call2(ARC_FIND_INDEX, handle as u32, other);
                platform::call2(ARC_SET_CURRENT_DIR, handle as u32, ARC_PARENT_DIR);
            }
            platform::call2(ARC_SET_CURRENT_DIR, handle as u32, ARC_PARENT_DIR);
        }
    }
    if index == u32::MAX {
        return 0;
    }

    let info = GuestLocal::at_frame(0x10, [0u32; 4]);
    let info_addr = info.as_ptr() as u32;
    platform::call3(ARC_FILE_INFO_BY_INDEX, handle as u32, index, info_addr);
    let data = platform::call1(ARC_FILE_DATA, info_addr);
    if size_out != 0 {
        platform::write_u32(size_out, platform::call1(ARC_FILE_INFO_SIZE, info_addr));
    }
    platform::call1(ARC_FILE_CLOSE, info_addr);
    data
}

/// Narrows four floats to integers and floats on a target object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802C0150`.
/// - Address: `0x802C0150`, extent `236` bytes, ending at the `bclr 20,0` at
///   `0x802C0238`; one zero word precedes `0x802C0240`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: `lfs` reads `+0x00`, `+0x04`, `+0x10` and `+0x14` of `r3`;
///   each value goes through `bl 0x802DCC4C` (MWCC `f32` to integer) and the
///   four results become `r4..r7` of `bl 0x80253D20(r4_original, ...)`
///   (which stores words at `+0xF4..+0x100`). The four floats follow in
///   `f1..f4` to `bl 0x80253D60(r4_original, ...)` (which stores narrowed
///   floats at `+0xDC..+0xE8`).
///
/// # Arguments
/// * `source` - object whose `+0x00`, `+0x04`, `+0x10`, `+0x14` are read
///   (`r3`).
/// * `target` - forwarded in `r3` to both stores (`r4`/`r28`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `source` must be readable through `+0x14`; `target` must satisfy the two
/// callees' holder contracts (their first word must point at a live object).
///
/// # Confidence
/// medium - the four offsets, conversion helper, call targets and argument
/// order are literal; the field meanings are inferred from the callees.
pub unsafe fn store_converted_floats_802c0150(source: usize, target: usize) {
    let source_view = Obj802c0150::at(source);
    let first = source_view.unk_0();
    let second = source_view.unk_4();
    let third = source_view.unk_10();
    let fourth = source_view.unk_14();

    let convert = crate::platform::guest_fn!(0x802D_CC4Cusize, fn(f32) -> u32);
    let store_words = crate::platform::guest_fn!(0x8025_3D20usize, fn(usize, u32, u32, u32, u32));
    store_words(
        target,
        convert(first),
        convert(second),
        convert(third),
        convert(fourth),
    );

    let store_floats =
        crate::platform::guest_fn!(0x8025_3D60usize, fn(usize, f32, f32, f32, f32));
    store_floats(target, first, second, third, fourth);
}

/// Applies two integer masks and copies a three-float position.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802DC3F0`.
/// - Address: `0x802DC3F0`, extent `132` bytes, ending at the `bclr 20,0` at
///   `0x802DC470`; three zero words precede `0x802DC480`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: `r28 = r3`, `r29 = r4`, `r30 = r5`, `r31 = r6`. The body calls
///   `bl 0x802DC5D0(this, 0x1000, r6)` (bit set/clear on `+4`/`+8`) and
///   `bl 0x802DC620(this, 0x2000, r5, r6)` (mask/value/mode), then copies
///   `lfs` from `r4+0x00`, `+0x04`, `+0x08` to `stfs` at `this+0x80`, `+0x84`,
///   `+0x88`.
///
/// # Arguments
/// * `this` - target object (`r3`/`r28`).
/// * `position` - three floats to copy (`r4`/`r29`).
/// * `value` - `r5`/`r30`, the value forwarded to the second mask helper.
/// * `mode` - `r6`/`r31`, the mode word both helpers read.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be readable/writable at `+4`, `+8` and `+0x80..+0x88`;
/// `position` must be readable for 12 bytes.
///
/// # Confidence
/// high - the two calls, both masks, all four registers and the three float
/// stores are literal.
pub unsafe fn set_mask_and_position_802dc3f0(this: usize, position: usize, value: u32, mode: u32) {
    let position_view = Obj802dc3f0Position::at(position);
    let obj802dc3f0 = Obj802dc3f0::at(this);
    platform::call3(0x802D_C5D0, this as u32, 0x1000_0000, mode);
    platform::call4(0x802D_C620, this as u32, 0x2000_0000, value, mode);
    obj802dc3f0.set_unk_80(position_view.unk_0());
    obj802dc3f0.set_unk_84(position_view.unk_4());
    obj802dc3f0.set_unk_88(position_view.unk_8());
}

// ---------------------------------------------------------------------------
// 0x802B9D20 - empty leaf (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802B9D20`.
/// - Address: `0x802B9D20`, extent `4` bytes, the single word `blr` at
///   `0x802B9D20`; the preceding word is `b 0x801D5310` at `0x802B9D1C` and
///   three zero words separate it from the next start at `0x802B9D30`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. The previous body ends in an unconditional tail
///   branch, so this is a standalone slot, not its epilogue.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` and the neighbouring words are a
/// tail branch and zero.
pub unsafe fn noop_802b9d20() {}

// ---------------------------------------------------------------------------
// 0x802BC990 - empty leaf (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BC990`.
/// - Address: `0x802BC990`, extent `4` bytes, the single word `blr` at
///   `0x802BC990`; the preceding word is `b 0x802BDF70` at `0x802BC98C` and
///   three zero words separate it from the next start at `0x802BC9A0`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. The preceding body (`0x802BC980`, a ledgered U8
///   helper) tail-branches, and the same 16-byte `code / blr+zero`
///   alternation continues at `0x802BC9A0`..`0x802BC9D8`, so this is one of
///   the class's empty virtual slots.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the preceding word is a tail
/// branch and the padded slot ends before the next function.
pub unsafe fn noop_802bc990() {}

// ---------------------------------------------------------------------------
// 0x802BC9B0 - empty leaf (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BC9B0`.
/// - Address: `0x802BC9B0`, extent `4` bytes, the single word `blr` at
///   `0x802BC9B0`; the preceding word is `b 0x802BDFC0` at `0x802BC9AC` and
///   three zero words separate it from the next start at `0x802BC9C0`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. It is the second empty slot of the same alternating
///   16-byte pattern as [`noop_802bc990`].
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the preceding word is a tail
/// branch and the padded slot ends before the next function.
pub unsafe fn noop_802bc9b0() {}

// ---------------------------------------------------------------------------
// 0x802BC9D0 - empty leaf (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BC9D0`.
/// - Address: `0x802BC9D0`, extent `4` bytes, the single word `blr` at
///   `0x802BC9D0`; the preceding word is `b 0x802BDDF0` at `0x802BC9CC` and
///   three zero words separate it from the next start at `0x802BC9E0`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. It closes the same alternating 16-byte pattern as
///   [`noop_802bc990`] and [`noop_802bc9b0`].
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the preceding word is a tail
/// branch and the padded slot ends before the next function.
pub unsafe fn noop_802bc9d0() {}

// ---------------------------------------------------------------------------
// 0x802CEAEC - empty leaf (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802CEAEC`.
/// - Address: `0x802CEAEC`, extent `4` bytes, the single word `blr` at
///   `0x802CEAEC`; the preceding word is `b 0x802C3020` at `0x802CEAE8` and
///   the next start follows immediately at `0x802CEAF0`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. The previous body tail-branches, so this four-byte
///   leaf is a separate slot rather than its return.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` preceded by an unconditional
/// branch.
pub unsafe fn noop_802ceaec() {}

// ---------------------------------------------------------------------------
// 0x802D6670 - empty leaf (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802D6670`.
/// - Address: `0x802D6670`, extent `4` bytes, the single word `blr` at
///   `0x802D6670`; the preceding word is `b 0x80278AB0` at `0x802D666C` and
///   three zero words separate it from the next start at `0x802D6680`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. The previous body tail-branches, so this is a
///   standalone slot.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` and the neighbouring words are a
/// tail branch and zero.
pub unsafe fn noop_802d6670() {}

// ---------------------------------------------------------------------------
// 0x802D6A5C - empty leaf (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802D6A5C`.
/// - Address: `0x802D6A5C`, extent `4` bytes, the single word `blr` at
///   `0x802D6A5C`; the preceding word is `b 0x802D68E0` at `0x802D6A58` and
///   the next start follows immediately at `0x802D6A60`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice r23.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. The previous body tail-branches, so this four-byte
///   leaf is a separate slot rather than its return.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr` preceded by an unconditional
/// branch.
pub unsafe fn noop_802d6a5c() {}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P68 - data-referenced `stwu` starts from slice u2/u09
//
// Every entry below was checked against `work/dol/main.elf`: the first word
// is `stwu r1`, and the word before it is `blr`, a tail branch or zero.
// Extents were walked to each body's own `bclr 20,0`. Skips are recorded in
// `work/phase15/lane-P68.md`.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 0x8027F1A0 - detach a voice entry and decrement its owner's usage count
// ---------------------------------------------------------------------------

/// Unlinks a voice entry from its owner, notifies it with virtual `+0x08`,
/// drops it from the owner's `+0x180` list and decrements `owner+0x148`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8027F1A0`.
/// - Address: `0x8027F1A0`, extent `208` bytes, ending at the `bclr 20,0` at
///   `0x8027F26C`.
/// - Table: slot `1` of `0x8034F1F0` (word at `0x8034F1F4`), a voice-entry
///   destructor, role inferred from the neighbouring `nw4r_snd_strm_player_strm_data_load_task_cancel`.
/// - Observed: `stwu r1,-0x20`; `call7 0x8027D960(owner, +0x14, +0x1C,
///   +0x18, +0x20, +0x24, byte +0x28)`; on a zero result `stb 1,0x104(owner)`;
///   `bl 0x801B1140`; `0x80229190(owner+0x174, this+0x2C)`; when `this != 0`
///   slot `+0x08` with `-1` and `0x8026DB00(owner+0x180, this)`; read
///   `owner+0x148`, store one less, `0x801B1180(token, old)`.
///
/// # Arguments
/// * `this` - voice entry; its `+0x10` word is the owner (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every call, store and the counter decrement are literal; the role
/// of the `0x8027D960` result comes from the `nw4r_snd_strm_player_strm_data_load_task_cancel` twin.
pub unsafe fn detach_entry_8027f1a0(this: u32) {
    let obj8027f1a0 = Obj8027f1a0::at(this as usize);
    let owner = obj8027f1a0.unk_10();
    let owner_view = Obj8027f1a0Owner::at(owner as usize);
    let result = platform::call7(
        0x8027_D960,
        owner,
        obj8027f1a0.unk_14(),
        obj8027f1a0.unk_1c(),
        obj8027f1a0.unk_18(),
        obj8027f1a0.unk_20(),
        obj8027f1a0.unk_24(),
        obj8027f1a0.unk_28() as u32,
    );
    if result == 0 {
        owner_view.set_unk_104(1);
    }

    let token = call0_u32(0x801B_1140);
    platform::call2(
        0x8022_9190,
        owner.wrapping_add(0x174),
        this.wrapping_add(0x2C),
    );
    if this != 0 {
        vcall1(this, 0x08, 0xFFFF_FFFF);
        platform::call2(0x8026_DB00, owner.wrapping_add(0x180), this);
    }

    let count = owner_view.active_count();
    owner_view.set_active_count(count.wrapping_sub(1));
    platform::call2(0x801B_1180, token, count);
}

// ---------------------------------------------------------------------------
// 0x8027F300 - mark the owner and dispatch the object's virtual slots
// ---------------------------------------------------------------------------

/// Sets the owner's `+0x105` byte, then walks the object's virtual slots
/// `+0x54`, `+0x28`, and `+0x4C`/`+0x48` depending on the slot results.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8027F300`.
/// - Address: `0x8027F300`, extent `168` bytes, ending at the `bclr 20,0` at
///   `0x8027F3A4`.
/// - Table: slot `3` of `0x8034F1F0` (word at `0x8034F1FC`), role inferred.
/// - Observed: `stwu r1,-0x10`; save `r31`; `r4 = [this+0x10]`, `stb 1,0x105`;
///   `r3 = [this+0x14]`; when non-zero call slot `+0x54` with `r4` still the
///   owner word; on non-zero call slot `+0x28`; on non-zero call slot `+0x4C`
///   with `r4 = 0`, `r5 = 0`, else slot `+0x48` (all with `r4 = owner`).
///
/// # Arguments
/// * `this` - controller holding the owner at `+0x10` and the object at
///   `+0x14` (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every slot offset, the `r4` pass-through and the `+0x105` store
/// are literal; the slot roles are inferred from the call order. This is the
/// same dispatch as the neighbouring `dispatch_virtual_slots_8027f0a0`.
pub unsafe fn dispatch_virtual_slots_8027f300(this: u32) {
    let obj8027f0a0 = Obj8027f0a0::at(this as usize);
    let owner = obj8027f0a0.owner();
    let owner_view = Obj8027f0a0Owner::at(owner as usize);
    owner_view.set_unk_105(1);
    let object = obj8027f0a0.object();
    if object != 0 {
        if vcall1(object, 0x54, owner) != 0 {
            if vcall0(obj8027f0a0.object(), 0x28) != 0 {
                vcall2(obj8027f0a0.object(), 0x4C, 0, 0);
            } else {
                vcall0(obj8027f0a0.object(), 0x48);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80280730 - deleting destructor over a two-by-four child array
// ---------------------------------------------------------------------------

/// Installs vtable `0x8035F274`, releases the two-by-four child pointers at
/// `+0x0C`, and frees the object when the delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80280730`.
/// - Address: `0x80280730`, extent `172` bytes, ending at the `bclr 20,0` at
///   `0x802807D8`.
/// - Table: slot `0` of `0x8034F27C` (word at `0x8034F27C`), a deleting
///   destructor, role inferred from the vtable store and free.
/// - Observed: `stwu r1,-0x30`; `_savegpr_24`; when `this != 0` store
///   `0x8035F274` at `+0x08`; two outer iterations of sixteen bytes and four
///   inner words: `child = [this + outer*16 + inner*4 + 0x0C]`; when non-zero
///   `bl 0x80264AE0` then `0x80264F90(result, child)`; when `r4 > 0`
///   `0x802B9280(this)`; return `this`.
///
/// # Arguments
/// * `this` - object with the child table at `+0x0C` (`r3`).
/// * `deleting` - storage is freed only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - the vtable, both loops, the free guard and the return are literal;
/// the child-table meaning is inferred from the vtable slot.
pub unsafe fn release_child_array_80280730(this: u32, deleting: i32) -> u32 {
    let obj80280730 = Obj80280730::at(this as usize);
    if this != 0 {
        obj80280730.set_vtable_ptr(0x8034_F274);
        let mut outer = 0u32;
        while outer < 2 {
            let mut inner = 0u32;
            while inner < 4 {
                let slot = this.wrapping_add(outer * 0x10 + inner * 4 + 0x0C);
                let child = platform::read_u32(slot as usize);
                if child != 0 {
                    let owner = call0_u32(0x8026_4AE0);
                    platform::call2(0x8026_4F90, owner, child);
                }
                inner += 1;
            }
            outer += 1;
        }
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80284000 - deleting destructor with no member body
// ---------------------------------------------------------------------------

/// Frees the object when the signed delete flag is positive and returns it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80284000`.
/// - Address: `0x80284000`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x8028403C`.
/// - Table: slot `1` of `0x8034F2A0` (word at `0x8034F2A4`), a deleting
///   destructor, role inferred.
/// - Observed: `stwu r1,-0x10`; `mflr r0`; `cmpi r3,0` and `beq` the epilogue;
///   `cmpi r4,0` and `ble` the epilogue; `bl 0x802B9280(this)`; epilogue
///   returns `r3 = this`.
///
/// # Arguments
/// * `this` - object to destroy; null is accepted (`r3`).
/// * `deleting` - storage is released only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the guards, the free and the return are literal and identical to
/// `free_if_flagged_80283e80`.
pub unsafe fn free_if_flagged_80284000(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80284060 - reinsert an entry into its owner's priority list
// ---------------------------------------------------------------------------

/// Reinserts the entry at `this + 0xF0` into the list under
/// `owner = [this + 0x22C]`, ordered by the `byte +0x98 + word +0x50` clamp.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80284060`.
/// - Address: `0x80284060`, extent `228` bytes, ending at the `bclr 20,0` at
///   `0x80284140`.
/// - Table: slot `9` of `0x8034F2A0` (word at `0x8034F2C4`), role inferred.
/// - Observed: `stwu r1,-0x20`; `priority = clamp(byte[this+0x98] +
///   word[this+0x50], 0, 0x7F)` via `cmpi/srawi/andc`; `owner =
///   [this+0x22C]`; lock `owner+0x10` with `0x801B2E60`;
///   `0x80229190(owner+4, this+0xF0)`; walk from `[owner+8]` while the node is
///   not `owner+8`, clamping its `-0x58` byte plus `-0xA0` word, and stop at
///   the first greater priority; store the node in `r1+8` and call
///   `0x80229160(owner+4, &slot, this+0xF0)`; unlock with `0x801B2F40`.
///
/// # Arguments
/// * `this` - entry with the priority fields and owner pointer (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the clamp idiom, every list offset and both lock calls are
/// literal; the ordering role matches `nw4r_snd_strm_player_strm_data_load_task_cancel`/`reinsert_by_priority` in
/// `src/audio/seq.rs`.
pub unsafe fn reinsert_by_priority_80284060(this: u32) {
    let obj80284060 = Obj80284060::at(this as usize);
    let raw = (obj80284060.unk_98() as i32)
        .wrapping_add(obj80284060.unk_50() as i32);
    let priority = if raw > 0x7F {
        0x7F
    } else {
        (raw & !(raw >> 31)) as u32
    };

    let owner = obj80284060.owner();
    let lock = owner.wrapping_add(0x10);
    platform::call1(0x801B_2E60, lock);
    platform::call2(
        0x8022_9190,
        owner.wrapping_add(0x04),
        this.wrapping_add(0xF0),
    );

    let sentinel = owner.wrapping_add(0x08);
    let mut node = platform::read_u32(sentinel as usize);
    while node != sentinel {
        let raw = (platform::read_u8(node.wrapping_sub(0x58) as usize) as i32)
            .wrapping_add(platform::read_u32(node.wrapping_sub(0xA0) as usize) as i32);
        let node_priority = if raw > 0x7F {
            0x7F
        } else {
            (raw & !(raw >> 31)) as u32
        };
        if priority < node_priority {
            break;
        }
        node = platform::read_u32(node as usize);
    }

    let slot = GuestLocal::new(node);
    platform::call3(
        0x8022_9160,
        owner.wrapping_add(0x04),
        slot.as_ptr() as u32,
        this.wrapping_add(0xF0),
    );
    platform::call1(0x801B_2F40, lock);
}

// ---------------------------------------------------------------------------
// 0x8029B0F0 - lazily build and return one of seven singletons
// ---------------------------------------------------------------------------

/// Initialises the seven singletons on first use, then returns the one
/// selected by `index` (out of range falls back to the first).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8029B0F0`.
/// - Address: `0x8029B0F0`, extent `416` bytes, ending at the `bclr 20,0` at
///   `0x8029B28C`.
/// - Table: slot `0` of `0x8034F6C0` (word at `0x8034F6C0`), role inferred.
/// - Observed: seven `lbz r13-N` / `extsb.` guards at `0x8042ADB0..0x8042ADB6`
///   around `0x8029D2C0(0x80423190)`, `0x8029F460(0x80423270)`,
///   `0x802A18A0(0x80423350)`, `0x802A22D0(0x80423430)`,
///   `0x802A2900(0x80423510)`, `0x802A2DA0(0x804235F0)` and
///   `0x802A6470(0x804236D0)`, each followed by a store of `1`; then a compare
///   chain on `r4` (`3/4/2/1/0/5/6`) returning the matching global, default
///   `0x80423190`.
///
/// # Arguments
/// * `index` - singleton selector (`r4`); `r3` is not read.
///
/// # Returns
/// The address of the selected singleton.
///
/// # Confidence
/// medium - the guards, init calls and compare chain are literal; that the
/// globals are singletons is inferred from the one-shot guard bytes.
pub unsafe fn get_global_by_index_8029b0f0(_this: u32, index: u32) -> u32 {
    if platform::read_u8(0x8042_ADB0) == 0 {
        platform::call1(0x8029_D2C0, 0x8042_3190);
        platform::write_u8(0x8042_ADB0, 1);
    }
    if platform::read_u8(0x8042_ADB1) == 0 {
        platform::call1(0x8029_F460, 0x8042_3270);
        platform::write_u8(0x8042_ADB1, 1);
    }
    if platform::read_u8(0x8042_ADB2) == 0 {
        platform::call1(0x802A_18A0, 0x8042_3350);
        platform::write_u8(0x8042_ADB2, 1);
    }
    if platform::read_u8(0x8042_ADB3) == 0 {
        platform::call1(0x802A_22D0, 0x8042_3430);
        platform::write_u8(0x8042_ADB3, 1);
    }
    if platform::read_u8(0x8042_ADB4) == 0 {
        platform::call1(0x802A_2900, 0x8042_3510);
        platform::write_u8(0x8042_ADB4, 1);
    }
    if platform::read_u8(0x8042_ADB5) == 0 {
        platform::call1(0x802A_2DA0, 0x8042_35F0);
        platform::write_u8(0x8042_ADB5, 1);
    }
    if platform::read_u8(0x8042_ADB6) == 0 {
        platform::call1(0x802A_6470, 0x8042_36D0);
        platform::write_u8(0x8042_ADB6, 1);
    }

    match index {
        3 => 0x8042_3190,
        4 => 0x8042_3270,
        2 => 0x8042_3350,
        1 => 0x8042_3430,
        0 => 0x8042_3510,
        5 => 0x8042_35F0,
        6 => 0x8042_36D0,
        _ => 0x8042_3190,
    }
}

// ---------------------------------------------------------------------------
// 0x8029F7E0 - material setup followed by the descriptor's draw path
// ---------------------------------------------------------------------------

/// Applies a material's channel setup and the fixed GX state block, then draws
/// through `0x8029F900` or `0x802A1090` depending on the descriptor's
/// `+0x14E` mode bits.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8029F7E0`.
/// - Address: `0x8029F7E0`, extent `268` bytes, ending at the `bclr 20,0` at
///   `0x8029F8E8`.
/// - Table: slot `1` of `0x8034F708` (word at `0x8034F70C`), role inferred.
/// - Observed: `stwu r1,-0x20`; `0x8029B340(this, descriptor,
///   [descriptor+0x24]+0x9C, param_2)`; `0x801C5820(0,1,1)`;
///   `0x801C4780(0xD,0x80429AC0,2)`; `0x801C4070()`;
///   `0x801C37C0(9,1)`; when `byte[this+0xD0] != 0` `0x801C37C0(0xD,2)`;
///   `0x801C40B0(0,9,1,4,0)`; `0x801C40B0(0,0xD,1,0,0)`;
///   `0x801C9A60(0)`; `mode = [descriptor+0x24]+0x14E` byte `& 3`; if `mode ==
///   1` call `0x8029F900(this, param_2, descriptor)`, else
///   `0x802A1090(this, param_2, descriptor)`.
///
/// # Arguments
/// * `this` - GX state object (`r3`).
/// * `param_2` - forwarded to `0x8029B340` and the draw path (`r4`).
/// * `descriptor` - material descriptor (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every call and the mode mask are literal; the setter identities
/// match the already-transcribed `nw4r_ef_draw_directional_strategy_init_graphics` and `nw4r_ef_draw_directional_strategy_draw_directional` twins.
pub unsafe fn apply_material_and_draw_8029f7e0(this: u32, param_2: u32, descriptor: u32) {
    let descriptor_view = Obj8029f7e0Descriptor::at(descriptor as usize);
    let obj8029f7e0 = Obj8029f7e0::at(this as usize);
    let selection = descriptor_view.material().wrapping_add(0x9C);
    platform::call4(0x8029_B340, this, descriptor, selection, param_2);

    platform::call3(0x801C_5820, 0, 1, 1);
    platform::call3(0x801C_4780, 0x0D, 0x8042_9AC0, 2);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    if obj8029f7e0.unk_d0() != 0 {
        platform::call2(0x801C_37C0, 0x0D, 2);
    }
    platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
    platform::call5(0x801C_40B0, 0, 0x0D, 1, 0, 0);
    platform::call1(0x801C_9A60, 0);

    let mode = platform::read_u8(
        descriptor_view.material() as usize + 0x14E,
    ) & 0x03;
    if mode == 1 {
        platform::call3(0x802A_1090, this, param_2, descriptor);
    } else {
        platform::call3(0x8029_F900, this, param_2, descriptor);
    }
}

// ---------------------------------------------------------------------------
// 0x802AC670 - deleting destructor for the list header at `+0x0C`
// ---------------------------------------------------------------------------

/// Installs vtable `0x8035F868`, empties the list at `+0x0C` (freeing every
/// node), resets the header and frees the object when the flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802AC670`.
/// - Address: `0x802AC670`, extent `172` bytes, ending at the `bclr 20,0` at
///   `0x802AC718`.
/// - Table: slot `0` of `0x8034F870` (word at `0x8034F870`), a deleting
///   destructor, role inferred.
/// - Observed: `stwu r1,-0x30`; `_savegpr_27`; when `this != 0` read
///   `node = [this+0x10]`, store `0x8035F868` at `+0x00`; while
///   `node != this+0x10`: save it, advance to `[node]`, call
///   `0x802290C0(this+0xC, &node)`, and when non-zero `0x801D5550` with the
///   heap word `[0x8042ADC8]`; then `0x80229030(this+0xC, 0)`; when `r4 > 0`
///   `0x802B9280(this)`; return `this`.
///
/// # Arguments
/// * `this` - list owner with the header at `+0x0C` (`r3`).
/// * `deleting` - storage is freed only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - the vtable, the unlink/free loop and both guards are literal; that
/// `+0x0C` is an intrusive list header follows the `nw4r_lyt_group_container_dtor` twin.
pub unsafe fn destroy_list_header_802ac670(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        let sentinel = this.wrapping_add(0x10);
        let mut node = platform::read_u32(sentinel as usize);
        // observed 0x802AC694: `lis r4,0x8035` + `addi r4,r4,-1944` =
        // 0x8034F868 (not 0x8035F868).
        platform::write_u32(this as usize, 0x8034_F868);

        while node != sentinel {
            let current = node;
            node = platform::read_u32(current as usize);
            let slot = GuestLocal::new(current);
            platform::call2(
                0x8022_90C0,
                this.wrapping_add(0x0C),
                slot.as_ptr() as u32,
            );
            if current != 0 {
                platform::call2(
                    0x801D_5550,
                    platform::read_u32(0x8042_ADC8),
                    current,
                );
            }
        }

        platform::call2(0x8022_9030, this.wrapping_add(0x0C), 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x802ADA70 - deleting destructor for a text/material object
// ---------------------------------------------------------------------------

/// Installs vtable `0x8035F8B8`, releases the `+0x28` child, destroys the
/// `+0xD8` array and the `+0xE8` container, and frees the object when the flag
/// is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802ADA70`.
/// - Address: `0x802ADA70`, extent `216` bytes, ending at the `bclr 20,0` at
///   `0x802ADB44`.
/// - Table: slot `0` of `0x8034F8C0` (word at `0x8034F8C0`), a deleting
///   destructor, role inferred.
/// - Observed: `stwu r1,-0x20`; when `this != 0` read `child = [this+0x28]`,
///   store `0x8035F8B8` at `+0x00`; when the child is non-zero and its `+0x59`
///   byte is zero call slot `+0x08` with `-1`, free it through
///   `0x801D5550([0x8042ADC8], child)` and clear `+0x28`;
///   `0x802B6860(this+0xE8)`; `0x802DCA98(this+0xD8, 0x800075D0, 4, 4)`;
///   `0x802AB680(this, 0)`; when `r4 > 0` `0x802B9280(this)`; return `this`.
///
/// # Arguments
/// * `this` - text/material object (`r3`).
/// * `deleting` - storage is freed only while this is positive (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - vtable, child path, array teardown and free are literal; the
/// `+0x28` child and array roles follow the `0x802AD920` constructor twin.
pub unsafe fn destroy_child_and_arrays_802ada70(this: u32, deleting: i32) -> u32 {
    let obj802ada70 = Obj802ada70::at(this as usize);
    if this != 0 {
        let child = obj802ada70.child();
        let child_view = Obj802ada70Child::at(child as usize);
        obj802ada70.set_vtable_ptr(0x8034_F8B8);

        if child != 0 && child_view.unk_59() == 0 {
            vcall1(child, 0x08, 0xFFFF_FFFF);
            platform::call2(
                0x801D_5550,
                platform::read_u32(0x8042_ADC8),
                child,
            );
            obj802ada70.set_child(0);
        }

        platform::call1(0x802B_6860, this.wrapping_add(0xE8));
        platform::call4(
            0x802D_CA98,
            this.wrapping_add(0xD8),
            0x8000_75D0,
            4,
            4,
        );
        platform::call2(0x802A_B680, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x802ADDA0 - update the window slot selected by the object's index
// ---------------------------------------------------------------------------

/// Probes the window object selected by `+0xB9`, applies its layout byte, and
/// sends a six-argument update record built from the `0x802AC340` pair.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802ADDA0`.
/// - Address: `0x802ADDA0`, extent `220` bytes, ending at the `bclr 20,0` at
///   `0x802ADE78`.
/// - Table: slot `4` of `0x8034F8C0` (word at `0x8034F8D0`), role inferred.
/// - Observed: `stwu r1,-0x20`; when `[this+0x28] == 0` return; slot `+0x70`
///   with `this`; `index = byte[this+0xB9]`; `handle =
///   0x802B6AE0(this+0xD8, index)`; `slot = 0x802B6B90(handle via virtual
///   +0x0C with r5 = index, byte[this+0xE9])`; the virtual result selects
///   `this+0xD8` or `0`; `0x802AC340(this)` returns two words into `r1+8`;
///   `0x802B71E0(r1+8, this+0x4C, byte +0xE9, [this+0xEC], source,
///   byte +0xB9)`.
///
/// # Arguments
/// * `this` - window object with the slot table at `+0xD8` (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the call order, offsets, argument registers and stack pair are
/// literal; the slot/record roles are inferred from the surrounding
/// `0x802B6xxx` helpers.
pub unsafe fn draw_pane_quad_802adda0(this: u32) {
    let obj802ada70 = Obj802ada70::at(this as usize);
    if obj802ada70.child() == 0 {
        return;
    }

    vcall0(this, 0x70);

    let index = obj802ada70.window_index();
    let handle = platform::call2(0x802B_6AE0, this.wrapping_add(0xD8), index as u32);
    let object = obj802ada70.child();
    let virtual_result = vcall2(object, 0x0C, handle, index as u32);

    let mode = obj802ada70.unk_e9();
    platform::call2(0x802B_6B90, virtual_result, mode as u32);

    let source = if virtual_result != 0 {
        this.wrapping_add(0xD8)
    } else {
        0
    };
    let extra = obj802ada70.unk_ec();
    // Inlined `0x802AC340` (the tabled `nw4r_lyt_pane_get_vtx_pos` twin): it returns the two
    // float words in `r3`/`r4`, which `call1` cannot capture without the
    // guest-memory feature.
    let mode_byte = obj802ada70.layout();
    let remainder = mode_byte % 3;
    let quotient = mode_byte / 3;
    let first = if remainder == 1 {
        -obj802ada70.unk_4c() * 0.5
    } else if remainder == 2 {
        -obj802ada70.unk_4c()
    } else {
        0.0
    };
    let second = if quotient == 1 {
        obj802ada70.unk_50() * 0.5
    } else if quotient == 2 {
        obj802ada70.unk_50()
    } else {
        0.0
    };
    let mut slot_pair = GuestLocal::new([first.to_bits(), second.to_bits()]);

    platform::call6(
        0x802B_71E0,
        slot_pair.as_mut_ptr() as u32,
        this.wrapping_add(0x4C),
        mode as u32,
        extra,
        source,
        obj802ada70.window_index() as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x802BAD00 - one-shot scene-graph update with a completion wait
// ---------------------------------------------------------------------------

/// Runs the object's one-shot update, waits until the manager record is
/// complete, then advances the `+0x10` counter.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BAD00`.
/// - Address: `0x802BAD00`, extent `184` bytes, ending at the `bclr 20,0` at
///   `0x802BADB4`.
/// - Table: slot `0` of `0x8034FEC0` (word at `0x8034FEC0`), role inferred.
/// - Observed: `stwu r1,-0x10`; `0x801C4EA0()`; when bit 1 of `byte[this]` is
///   clear read `record = vcall0([0x8042AE48], 0x14)` and, when
///   `byte[record+0xC] == 1`, compare `0x801B5FA0() - [this+0x20]` with
///   `[0x8042AE50]`; call `0x801BCCF0()` when the bit is set or the elapsed
///   time is greater; then loop while
///   `[vcall0([0x8042AE48],0x14)+4] == 0`, calling `0x801BCCF0` each time;
///   `0x802BAED0(this)`; `0x802BAF70(this)`; `[this+0x10] += 1`.
///
/// # Arguments
/// * `this` - update object with the timestamp slot at `+0x20` (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the bit test, time compare, wait loop and both calls are literal;
/// the manager record's role is inferred from the shared `0x8042AE48` slot.
pub unsafe fn run_update_and_wait_802bad00(this: u32) {
    let obj802bad00 = Obj802bad00::at(this as usize);
    platform::call0(0x801C_4EA0);

    let flag = obj802bad00.unk_0() & 0x02;
    let mut run = flag != 0;
    if flag == 0 {
        let manager = platform::read_u32(0x8042_AE48);
        let record = vcall0(manager, 0x14);
        if Obj802bad00Record::at(record as usize).unk_c() == 1 {
            let elapsed = call0_u32(0x801B_5FA0)
                .wrapping_sub(obj802bad00.timestamp());
            run = elapsed > platform::read_u32(0x8042_AE50);
        }
    }
    if run {
        platform::call0(0x801B_CCF0);
    }

    loop {
        let manager = platform::read_u32(0x8042_AE48);
        let record = vcall0(manager, 0x14);
        if Obj802bad00Record::at(record as usize).unk_4() != 0 {
            break;
        }
        platform::call0(0x801B_CCF0);
    }

    platform::call1(0x802B_AED0, this);
    platform::call1(0x802B_AF70, this);
    let count = obj802bad00.update_count();
    obj802bad00.set_update_count(count.wrapping_add(1));
}

// ---------------------------------------------------------------------------
// 0x802BADF0 - periodic alternation of the manager's bit flag
// ---------------------------------------------------------------------------

/// Refreshes the `+0x20` timestamp and, once the `+0x08` period has elapsed,
/// toggles the selected record's bit flag and advances `+0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BADF0`.
/// - Address: `0x802BADF0`, extent `220` bytes, ending at the `bclr 20,0` at
///   `0x802BAEC8`.
/// - Table: slot `5` of `0x8034FEC0` (word at `0x8034FED4`), role inferred.
/// - Observed: `stwu r1,-0x10`; store `0x801B5FA0()` at `+0x20`;
///   `elapsed = 0x801BDED0() - [this+0x0C]`; when `elapsed < byte[this+0x08]`
///   return; when bit 0 of `byte[this+0x09]` is set read
///   `record = vcall0([0x8042AE48], 8)`, call `0x801BDE50` with
///   `cntlzw(byte[record+4] & 1) >> 5` (the complement of the bit), toggle bit
///   0 of `record+4`, and clear bit 0 of `this+0x09`; then
///   `0x802BC440(vcall0([0x8042AE48], 0x14))` and store `0x801BDED0()` at
///   `+0x0C`.
///
/// # Arguments
/// * `this` - periodic object with the timestamp and flag bytes (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the period compare, the complement, the toggle and both time
/// stores are literal; the record's role is inferred from the `0x8042AE48`
/// manager.
pub unsafe fn toggle_video_black_after_period_802badf0(this: u32) {
    let obj802badf0 = Obj802badf0::at(this as usize);
    obj802badf0.set_timestamp(call0_u32(0x801B_5FA0));

    let elapsed = call0_u32(0x801B_DED0)
        .wrapping_sub(obj802badf0.last_time());
    if elapsed < obj802badf0.period() as u32 {
        return;
    }

    if obj802badf0.unk_9() & 0x01 != 0 {
        let manager = platform::read_u32(0x8042_AE48);
        let record = vcall0(manager, 0x08);
        let bit = Obj802badf0Record::at(record as usize).unk_4() & 0x01;
        platform::call1(0x801B_DE50, (bit == 0) as u32);
        if bit == 0 {
            let value = Obj802badf0Record::at(record as usize).unk_4();
            Obj802badf0Record::at(record as usize).set_unk_4(value | 0x01);
        } else {
            let value = Obj802badf0Record::at(record as usize).unk_4();
            Obj802badf0Record::at(record as usize).set_unk_4(value & !0x01);
        }
        let flags = obj802badf0.unk_9();
        obj802badf0.set_unk_9(flags & !0x01);
    }

    let manager = platform::read_u32(0x8042_AE48);
    let record = vcall0(manager, 0x14);
    platform::call1(0x802B_C440, record);
    obj802badf0.set_last_time(call0_u32(0x801B_DED0));
}

// ---------------------------------------------------------------------------
// 0x802BE830 - run the source slot then the target slot
// ---------------------------------------------------------------------------

/// Calls virtual slot `+0x18` of the second argument, then slot `+0x28` of
/// `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BE830`.
/// - Address: `0x802BE830`, extent `80` bytes, ending at the `bclr 20,0` at
///   `0x802BE87C`.
/// - Table: slot `7` of `0x80350080` (word at `0x8035009C`), role inferred.
/// - Observed: `stwu r1,-0x10`; save `r31`; `r3 = r4` and call slot `+0x18`
///   of `r4`'s vtable; then `r3 = this` and call slot `+0x28` of `this`'s
///   vtable; epilogue.
///
/// # Arguments
/// * `this` - receiver of the second call (`r3`).
/// * `other` - receiver of the first call (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - both vtable words, slots and receivers are literal; the slot roles
/// are inferred from the call order.
pub unsafe fn call_other_vslot18_then_self_vslot28_802be830(this: u32, other: u32) {
    vcall0(other, 0x18);
    vcall0(this, 0x28);
}

// ---------------------------------------------------------------------------
// 0x802BF210 - screen-effect vertex interpolation (pointer-table target)
// ---------------------------------------------------------------------------

/// Interpolates a projected vertex toward the transformed vertex by `t`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BF210`.
/// - Address: `0x802BF210`, extent `236` bytes, ending at `bclr 20,0` at
///   `0x802BF2F8`; the preceding word is zero at `0x802BF20C` and three zero
///   words separate the body from `0x802BF300`.
/// - Table: slot `4` of `0x803500B0` (word at `0x803500C0`), role unknown
///   (the ten-word run at `0x803500B0` is all executable pointers).
/// - Observed: `stwu r1,-0x70`; `fmr f31,f1`; `mr r31,r5` / `mr r30,r3`;
///   `addi r3,r1,0x44` then `bl 0x802BF080`; `lwz r12,0(r31)` /
///   `lwz r12,0x20(r12)` / `bcctr` with `r3=r1+0x38` and `r4=r31`;
///   `fsubs`/`fdivs`/`fmuls`/`fadds` build the two in-plane components and
///   `stfs f31` supplies the third, then the three words are copied to
///   `+0x00/+0x04/+0x08` of `r30`.
///
/// # Arguments
/// * `this` - three-float vertex record written at `+0x00..+0x08`.
/// * `frame` - object whose `+0x20` slot yields the position triple
///   (second argument of [`crate::resource::archive::egg_projection_data_un_project`]).
/// * `basis` - object whose `+0x20` slot writes the projected triple; also
///   the basis argument of `0x802BF080`.
/// * `mode` - forwarded to `0x802BF080`.
/// * `t` - interpolation parameter arriving in `f1`.
///
/// # Returns
/// Nothing; the result is written through `this`.
///
/// # Safety
/// `this` must be writable for three floats, and both objects must carry
/// callable `+0x20` vtable slots.
///
/// # Confidence
/// medium - the two calls, the stack offsets and every arithmetic step are
/// literal; the meaning of the three-float records is inferred from
/// [`crate::resource::archive::egg_projection_data_un_project`].
pub unsafe fn interpolate_projected_vertex_802bf210(
    this: usize,
    frame: usize,
    basis: usize,
    mode: u32,
    t: f32,
) {
    let obj802bf210 = Obj802bf210::at(this);
    let position = GuestLocal::at_frame_unwritten(0x44, [0f32; 3]);
    platform::call4(
        0x802B_F080,
        position.as_mut_ptr() as u32,
        frame as u32,
        basis as u32,
        mode,
    );
    let projected = GuestLocal::at_frame_unwritten(0x38, [0f32; 3]);
    let slot = platform::read_u32(platform::read_u32(basis) as usize + 0x20) as usize;
    platform::call2(slot, projected.as_mut_ptr() as u32, basis as u32);
    let x = position[0];
    let y = position[1];
    let z = position[2];
    let step = t - z / (z - projected[2]);
    let interpolate = |value: f32, end: f32| {
        let delta = value - end;
        let scaled = if step.is_nan() { step } else { step * delta };
        if value.is_nan() {
            f32::from_bits(value.to_bits() | 0x0040_0000)
        } else {
            value + scaled
        }
    };
    obj802bf210.set_unk_4(interpolate(y, projected[1]));
    obj802bf210.set_unk_0(interpolate(x, projected[0]));
    obj802bf210.set_unk_8(t);
}

// ---------------------------------------------------------------------------
// 0x802BF300 - in-place vertex interpolation (pointer-table target)
// ---------------------------------------------------------------------------

/// Interpolates the `x`/`z` components of a projected vertex in place, with
/// `y` receiving `t`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BF300`.
/// - Address: `0x802BF300`, extent `208` bytes, ending at `bclr 20,0` at
///   `0x802BF3CC`; the preceding word is zero at `0x802BF2FC` and the next
///   start is `0x802BF3D0`.
/// - Table: slot `5` of `0x803500B0` (word at `0x803500C4`), role unknown.
/// - Observed: `stwu r1,-0x60`; `fmr f31,f1`; `mr r31,r5` / `mr r30,r3`;
///   `bl 0x802BF080` with `r3=this`; a virtual `+0x20` call on `r31` writes
///   `r1+0x38`; `fsubs`/`fdivs` form `y/(y-py)`, `stfs f31` writes `+0x04`,
///   then `fmuls`/`fadds` write `+0x00` and `+0x08` in place.
///
/// # Arguments
/// * `this` - three-float vertex updated in place.
/// * `frame` - position source for `0x802BF080`.
/// * `basis` - basis/position object for `0x802BF080` and the `+0x20` slot.
/// * `mode` - forwarded to `0x802BF080`.
/// * `t` - interpolation parameter arriving in `f1`; stored at `+0x04`.
///
/// # Returns
/// Nothing; the vertex is rewritten through `this`.
///
/// # Safety
/// `this` must be writable for three floats and both objects must have
/// callable `+0x20` slots.
///
/// # Confidence
/// medium - every branch-free arithmetic step is literal; the record meaning
/// is inferred from `0x802BF080`.
pub unsafe fn interpolate_vertex_xz_802bf300(
    this: usize,
    frame: usize,
    basis: usize,
    mode: u32,
    t: f32,
) {
    let obj802bf300 = Obj802bf300::at(this);
    platform::call4(0x802B_F080, this as u32, frame as u32, basis as u32, mode);
    let projected = GuestLocal::at_frame_unwritten(0x38, [0f32; 3]);
    let slot = platform::read_u32(platform::read_u32(basis) as usize + 0x20) as usize;
    platform::call2(slot, projected.as_mut_ptr() as u32, basis as u32);
    let x = obj802bf300.unk_0();
    let y = obj802bf300.unk_4();
    let z = obj802bf300.unk_8();
    let step = t - y / (y - projected[1]);
    obj802bf300.set_unk_4(t);
    obj802bf300.set_unk_0(x + step * (x - projected[0]));
    obj802bf300.set_unk_8(z + step * (z - projected[2]));
}

// ---------------------------------------------------------------------------
// 0x802BF440 - effect quad extent from the current render mode
// ---------------------------------------------------------------------------

/// Refreshes the screen-effect quad from the render-mode record.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BF440`.
/// - Address: `0x802BF440`, extent `256` bytes, ending at `bclr 20,0` at
///   `0x802BF53C`; the preceding word is zero at `0x802BF43C` and the next
///   start is `0x802BF540`.
/// - Table: slot `7` of `0x803500E0` (word at `0x803500FC`), role unknown
///   (eleven-word executable run).
/// - Observed: `stfs` of `r2-0x3ECC` (0.0) and `r2-0x3ED0` (1.0) at
///   `+0x48`/`+0x4C`; three virtual `+0x08` calls on the manager at
///   `r13-0x4838`; the `u16` at `record+0x06` and `record+0x04` is converted
///   through the `0x4330`/`2^52` bias; `bl 0x802BF420` with
///   `(f1,f2,f3,f4) = (0.0, height, 0.0, width)`.
///
/// # Arguments
/// * `this` - effect record; `+0x48..+0x5C` receive the quad rectangle.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be writable through `+0x5C`, and the manager must be live with
/// a callable `+0x08` slot.
///
/// # Confidence
/// medium - the stores, the three calls and both halfword conversions are
/// literal; the render-mode meaning is inferred from the sibling
/// `0x802BF540`.
pub unsafe fn set_quad_extent_802bf440(this: usize) {
    let obj802bf440 = Obj802bf440::at(this);
    let zero = platform::read_f32(SDA2_802BF440_ZERO);
    obj802bf440.set_unk_48(zero);
    obj802bf440.set_unk_4c(platform::read_f32(SDA2_802BF440_ONE));
    let mut height = platform::read_f32(SDA2_802BF440_HEIGHT);
    let mut width = platform::read_f32(SDA2_802BF440_WIDTH);
    let manager = platform::read_u32(SDA_802BF440_MANAGER) as usize;
    let slot = platform::read_u32(platform::read_u32(manager) as usize + 0x08) as usize;
    if platform::call1(slot, manager as u32) != 0 {
        let record = platform::call1(slot, manager as u32) as usize;
        height = platform::read_u16(platform::read_u32(record) as usize + 0x06) as f32;
        let record = platform::call1(slot, manager as u32) as usize;
        width = platform::read_u16(platform::read_u32(record) as usize + 0x04) as f32;
    }
    crate::resource::archive::egg_ortho_data_set_tblr(zero, height, zero, width, this);
}

/// `r2 - 0x3ECC` -> `0x8042F1B4`: the zero component used by
/// [`set_quad_extent_802bf440`] (same word as the left edge in `0x802BF540`).
const SDA2_802BF440_ZERO: usize = 0x8042_F1B4;
/// `r2 - 0x3ED0` -> `0x8042F1B0`: `1.0`, the initial `+0x4C` quad value.
const SDA2_802BF440_ONE: usize = 0x8042_F1B0;
/// `r2 - 0x3EC4` -> `0x8042F1BC`: `456.0`, the default height.
const SDA2_802BF440_HEIGHT: usize = 0x8042_F1BC;
/// `r2 - 0x3EC8` -> `0x8042F1B8`: `608.0`, the default width.
const SDA2_802BF440_WIDTH: usize = 0x8042_F1B8;
/// `r13 - 0x4838` -> `0x8042AE48`: global controller/render-mode manager.
const SDA_802BF440_MANAGER: usize = 0x8042_AE48;

// ---------------------------------------------------------------------------
// 0x802BF7F0 - vertex interpolation using the projected basis row (x/y)
// ---------------------------------------------------------------------------

/// Interpolates the `x`/`y` components toward the projected vertex, with `z`
/// receiving `t`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BF7F0`.
/// - Address: `0x802BF7F0`, extent `152` bytes, ending at `bclr 20,0` at
///   `0x802BF884`; zero words at `0x802BF888`/`0x802BF88C` separate it from
///   `0x802BF890`.
/// - Table: slot `4` of `0x803500E0` (word at `0x803500F0`), role unknown.
/// - Observed: `stwu r1,-0x40`; `fmr f31,f1`; `mr r31,r5` / `mr r30,r3`;
///   `addi r3,r1,0x14` + `bl 0x802BF080`; `addi r3,r1,0x08` +
///   `bl 0x802BE8D0`; `lfs r1,0x1C(r1)` / `lfs r0,0x10(r1)` /
///   `fdivs f2,f1,f0`; `stfs f31,0x08(r30)`; the `+0x00` and `+0x04` fields
///   are `position + (t - ratio) * basis`.
///
/// # Arguments
/// * `this` - three-float vertex updated at `+0x00/+0x04/+0x08`.
/// * `frame` - position source for `0x802BF080`.
/// * `basis` - basis object for `0x802BF080` and `0x802BE8D0`.
/// * `mode` - forwarded to `0x802BF080`.
/// * `t` - interpolation parameter arriving in `f1`.
///
/// # Returns
/// Nothing; `this` is rewritten.
///
/// # Safety
/// `this` must be writable for three floats; `basis` must carry the vtable
/// slot used by `0x802BE8D0` and the `+0x20` slot used by `0x802BF080`.
///
/// # Confidence
/// medium - the two callees, stack offsets and arithmetic are literal; the
/// basis-row interpretation comes from the sibling bodies.
pub unsafe fn interpolate_vertex_xy_802bf7f0(
    this: usize,
    frame: usize,
    basis: usize,
    mode: u32,
    t: f32,
) {
    let obj802bf7f0 = Obj802bf7f0::at(this);
    let position = GuestLocal::at_frame_unwritten(0x14, [0f32; 3]);
    platform::call4(
        0x802B_F080,
        position.as_mut_ptr() as u32,
        frame as u32,
        basis as u32,
        mode,
    );
    let row = GuestLocal::at_frame_unwritten(0x08, [0f32; 3]);
    platform::call2(0x802B_E8D0, row.as_mut_ptr() as u32, basis as u32);
    let step = t - position[2] / row[2];
    obj802bf7f0.set_unk_8(t);
    obj802bf7f0.set_unk_0(position[0] + step * row[0]);
    obj802bf7f0.set_unk_4(position[1] + step * row[1]);
}

// ---------------------------------------------------------------------------
// 0x802BF890 - vertex interpolation using the projected basis row (x/z)
// ---------------------------------------------------------------------------

/// Interpolates the `x`/`z` components toward the projected vertex, with `y`
/// receiving `t`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BF890`.
/// - Address: `0x802BF890`, extent `152` bytes, ending at `bclr 20,0` at
///   `0x802BF924`; zero words at `0x802BF928`/`0x802BF92C` separate it from
///   `0x802BF930`.
/// - Table: slot `5` of `0x803500E0` (word at `0x803500F4`), role unknown.
/// - Observed: the same `0x802BF080` (out `r1+0x14`) and `0x802BE8D0` (out
///   `r1+0x08`) pair as `0x802BF7F0`, but `fdivs f2,f1,f0` divides
///   `position.y` by `row.y`; `stfs f31,0x04(r30)` then writes `+0x00` and
///   `+0x08` from the same `(t - ratio) * row` step.
///
/// # Arguments
/// * `this` - three-float vertex updated at `+0x00/+0x04/+0x08`.
/// * `frame` - position source for `0x802BF080`.
/// * `basis` - basis object for `0x802BF080` and `0x802BE8D0`.
/// * `mode` - forwarded to `0x802BF080`.
/// * `t` - interpolation parameter arriving in `f1`.
///
/// # Returns
/// Nothing; `this` is rewritten.
///
/// # Safety
/// `this` must be writable for three floats; `basis` must carry the vtable
/// slot used by `0x802BE8D0` and the `+0x20` slot used by `0x802BF080`.
///
/// # Confidence
/// medium - the two callees, stack offsets and arithmetic are literal; the
/// basis-row interpretation comes from the sibling bodies.
pub unsafe fn interpolate_vertex_xz_802bf890(
    this: usize,
    frame: usize,
    basis: usize,
    mode: u32,
    t: f32,
) {
    let obj802bf890 = Obj802bf890::at(this);
    let position = GuestLocal::at_frame_unwritten(0x14, [0f32; 3]);
    platform::call4(
        0x802B_F080,
        position.as_mut_ptr() as u32,
        frame as u32,
        basis as u32,
        mode,
    );
    let row = GuestLocal::at_frame_unwritten(0x08, [0f32; 3]);
    platform::call2(0x802B_E8D0, row.as_mut_ptr() as u32, basis as u32);
    let step = t - position[1] / row[1];
    obj802bf890.set_unk_4(t);
    obj802bf890.set_unk_0(position[0] + step * row[0]);
    obj802bf890.set_unk_8(position[2] + step * row[2]);
}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P67 - slice u2/u08 (0x8024D750..0x8027CE00)
// ---------------------------------------------------------------------------
//
// Thirteen starts of this slice fall in this range. They are the seven-method
// class descriptors `0x8034EB18` .. `0x8034EC08` (slot `0` deleting destructor,
// slot `1` size/refresh writer, slot `3` property writer, as the P16 lane
// already documented for `0x8034EAF0`/`0x8034EB40`) plus the `0x8034F038`
// four-method descriptor. They have no `functions.tsv` row, so they stay staged
// here with `# Original (untabled)` and no ledger row, `generated.rs` adapter or
// `#[no_mangle]` symbol. The rest of the slice is in `r80200_80260.rs`; the
// report is `work/phase15/lane-P67.md`.
// ---------------------------------------------------------------------------

/// Guards, flushes and re-measures the chosen one of two property blocks.
///
/// Shared body of the slot-`1` writers [`init_chorus_effect_8026ac20`], [`init_delay_effect_8026b750`],
/// [`init_reverb_hi_effect_8026c440`] and [`init_reverb_std_effect_8026d200`]. The incoming `r3` is the only argument.
///
/// # Safety
/// `this` must be live; a non-zero `+0x14` word must point at a block whose
/// `+0x1C` word is its end, and both property blocks must be those the given
/// `nw4r` size/flush pair understands.
unsafe fn lane_p67_refresh_pair(
    this: usize,
    writer: usize,
    block_a: usize,
    size_a: usize,
    flush_a: usize,
    block_b: usize,
    size_b: usize,
    flush_b: usize,
) -> u32 {
    let obj_lane_p67_refresh_pair = ObjLaneP67RefreshPair::at(this);
    let first = platform::call1(size_a, (this + block_a) as u32);
    let second = platform::call1(size_b, (this + block_b) as u32);
    let required = (first.wrapping_add(135) & !0x1F).max(second.wrapping_add(135) & !0x1F);
    let owner = ObjLaneP67RefreshPair::at(this).unk_0_by_1(writer);
    let owner_view = Obj8026a750Field::at(owner as usize);
    let available = if owner == 0 {
        0
    } else {
        owner_view.end().wrapping_sub(owner)
    };
    if required > available {
        return 0;
    }
    let singleton = call0_u32(0x8026_0860);
    let mode = platform::call1(0x8026_10B0, singleton);
    let (block, size, flush) = if mode == 2 {
        (block_b, size_b, flush_b)
    } else {
        (block_a, size_a, flush_a)
    };
    obj_lane_p67_refresh_pair.set_unk_10((mode == 2) as u32);
    let saved = GuestLocal::at_frame_unwritten(0x0C, 0u32);
    let state = GuestLocal::at_frame_unwritten(0x08, 0u32);
    platform::call3(
        0x8026_5330,
        (this + writer) as u32,
        saved.as_ptr() as u32,
        state.as_ptr() as u32,
    );
    let measured = platform::call1(flush, (this + block) as u32);
    platform::call3(
        0x8026_5390,
        (this + writer) as u32,
        read_u32(saved.as_ptr() as usize),
        read_u32(state.as_ptr() as usize),
    );
    platform::call1(size, (this + block) as u32);
    obj_lane_p67_refresh_pair.set_unk_c(1);
    (measured != 0) as u32
}

/// Guards, flushes and re-measures a single property block.
///
/// Shared body of the slot-`1` writers [`call_lane_p67_refresh_one_8026be10`] and [`call_lane_p67_refresh_one_8026cc00`].
/// The incoming `r3` is the only argument.
///
/// # Safety
/// `this` must be live; a non-zero `+0x10` word must point at a block whose
/// `+0x1C` word is its end, and `this+block` must be the block the given
/// `nw4r` size/flush pair understands.
unsafe fn lane_p67_refresh_one(
    this: usize,
    writer: usize,
    block: usize,
    size: usize,
    flush: usize,
) -> u32 {
    let obj_lane_p67_refresh_one = ObjLaneP67RefreshOne::at(this);
    let first = platform::call1(size, (this + block) as u32);
    let required = first.wrapping_add(135) & !0x1F;
    let owner = ObjLaneP67RefreshOne::at(this).unk_0_by_1(writer);
    let owner_view = Obj8026a750Field::at(owner as usize);
    let available = if owner == 0 {
        0
    } else {
        owner_view.end().wrapping_sub(owner)
    };
    if required > available {
        return 0;
    }
    let saved = GuestLocal::at_frame_unwritten(0x0C, 0u32);
    let state = GuestLocal::at_frame_unwritten(0x08, 0u32);
    platform::call3(
        0x8026_5330,
        (this + writer) as u32,
        saved.as_ptr() as u32,
        state.as_ptr() as u32,
    );
    let measured = platform::call1(flush, (this + block) as u32);
    platform::call3(
        0x8026_5390,
        (this + writer) as u32,
        read_u32(saved.as_ptr() as usize),
        read_u32(state.as_ptr() as usize),
    );
    platform::call1(size, (this + block) as u32);
    obj_lane_p67_refresh_one.set_unk_c(1);
    (measured != 0) as u32
}

// ---------------------------------------------------------------------------
// 0x8026AC20 - refresh the +0x30/+0xD0 pair
// ---------------------------------------------------------------------------

/// Refreshes the size word of the `+0x30`/`+0xD0` property pair through the
/// `0x80265330` guard.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026AC20`.
/// - Address: `0x8026AC20`, extent `296` bytes, ending at the `bclr 20,0` at
///   `0x8026AD44`; two zero words follow and the next body starts at
///   `0x8026AD50`.
/// - Table: slot `1` of the run at `0x8034EB20` (word at `0x8034EB24`), in the
///   seven-method descriptor whose header is `0x8034EB18`.
/// - Observed: takes the larger of `(0x801A8400(this+0x30) + 135) & ~31` and
///   `(0x801A8F20(this+0xD0) + 135) & ~31`, compares it with
///   `[[this+0x14]+0x1C] - [this+0x14]` and returns `0` when it does not fit;
///   `0x80260860` then `0x802610B0` pick the mode: mode `2` stores `1` at
///   `+0x10` and flushes `+0xD0` through `0x801A8F30`, any other mode stores
///   `0` and flushes `+0x30` through `0x801A8410`. Both arms bracket the flush
///   with `0x80265330`/`0x80265390` on `this+0x14`, re-measure the block, store
///   `1` at `+0x0C`, and return the flush result's non-zero test.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag, the `+0x10` state word, the
///   `+0x14` writer word and both property blocks (r3).
///
/// # Returns
/// `1` when the chosen flush returned non-zero, otherwise `0`.
///
/// # Safety
/// `this` must be live and a non-zero `+0x14` word must point at a block whose
/// `+0x1C` word is its end.
///
/// # Confidence
/// medium - every offset, call and comparison is literal; the property
/// system's role is inferred from the [`init_effect_in_buffer_8026a750`] sibling.
pub unsafe fn init_chorus_effect_8026ac20(this: usize) -> u32 {
    lane_p67_refresh_pair(
        this,
        0x14,
        0x30,
        0x801A_8400,
        0x801A_8410,
        0xD0,
        0x801A_8F20,
        0x801A_8F30,
    )
}

// ---------------------------------------------------------------------------
// 0x8026B750 - refresh the +0x30/+0x88 pair
// ---------------------------------------------------------------------------

/// Refreshes the size word of the `+0x30`/`+0x88` property pair through the
/// `0x80265330` guard.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026B750`.
/// - Address: `0x8026B750`, extent `296` bytes, ending at the `bclr 20,0` at
///   `0x8026B874`; two zero words follow and the next body starts at
///   `0x8026B880`.
/// - Table: slot `1` of the run at `0x8034EB70` (word at `0x8034EB74`), in the
///   seven-method descriptor whose header is `0x8034EB68`.
/// - Observed: the [`init_chorus_effect_8026ac20`] shape with `0x801A55C0(this+0x30)` and
///   `0x801A6090(this+0x88)` for the two measurements, `this+0x14` for the
///   capacity and the guard; mode `2` flushes `+0x88` through `0x801A60C0`,
///   any other mode flushes `+0x30` through `0x801A55F0`.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag, the `+0x10` state word, the
///   `+0x14` writer word and both property blocks (r3).
///
/// # Returns
/// `1` when the chosen flush returned non-zero, otherwise `0`.
///
/// # Safety
/// Same as [`init_chorus_effect_8026ac20`].
///
/// # Confidence
/// medium - the body is literal and differs from [`init_chorus_effect_8026ac20`] only in the
/// two blocks and their `nw4r` call pairs.
pub unsafe fn init_delay_effect_8026b750(this: usize) -> u32 {
    lane_p67_refresh_pair(
        this,
        0x14,
        0x30,
        0x801A_55C0,
        0x801A_55F0,
        0x88,
        0x801A_6090,
        0x801A_60C0,
    )
}

// ---------------------------------------------------------------------------
// 0x8026BE10 - refresh the single +0x44 block
// ---------------------------------------------------------------------------

/// Refreshes the size word of the single `+0x44` property block through the
/// `0x80265330` guard.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026BE10`.
/// - Address: `0x8026BE10`, extent `180` bytes, ending at the `bclr 20,0` at
///   `0x8026BEC0`; three zero words follow and the next body starts at
///   `0x8026BED0`.
/// - Table: slot `1` of the run at `0x8034EB98` (word at `0x8034EB9C`), in the
///   seven-method descriptor whose header is `0x8034EB90`.
/// - Observed: `(0x801A3460(this+0x44) + 135) & ~31` must not exceed
///   `[[this+0x10]+0x1C] - [this+0x10]`; then
///   `0x80265330(this+0x10, &r1+0xC, &r1+8)`, `0x801A34F0(this+0x44)`,
///   `0x80265390(this+0x10, saved, state)`, `0x801A3460(this+0x44)` again,
///   byte `1` at `+0x0C`, and the `neg`/`or`/`rlwinm 1,31,31` test returns
///   whether the flush was non-zero.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag, the `+0x10` writer word and the
///   `+0x44` property block (r3).
///
/// # Returns
/// `1` when the flush returned non-zero, otherwise `0`.
///
/// # Safety
/// `this` must be live and a non-zero `+0x10` word must point at a block whose
/// `+0x1C` word is its end.
///
/// # Confidence
/// medium - every offset, call and comparison is literal; the writer/block
/// roles are inferred from the [`init_effect_in_buffer_8026a750`] sibling.
pub unsafe fn call_lane_p67_refresh_one_8026be10(this: usize) -> u32 {
    lane_p67_refresh_one(this, 0x10, 0x44, 0x801A_3460, 0x801A_34F0)
}

// ---------------------------------------------------------------------------
// 0x8026C210 - write a three-word record into the +0x44 block
// ---------------------------------------------------------------------------

/// Applies a three-word property record to `this+0x44` when the `+0x0C` flag is
/// set and `r8` is not `2`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026C210`.
/// - Address: `0x8026C210`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x8026C264`; two zero words follow and the next body starts at
///   `0x8026C270`.
/// - Table: slot `3` of the run at `0x8034EB98` (word at `0x8034EBA4`), in the
///   seven-method descriptor whose header is `0x8034EB90`.
/// - Observed: `lbz r0,0xC(this)` and `cmpi r8,2` both return early; the three
///   words at `r5` are copied to `r1+8`, `r1+0xC` and `r1+0x10`, then
///   `bl 0x801A3880(&r1+8, this+0x44)`.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag and the `+0x44` property block.
/// * `_r4` - incoming `r4`; overwritten with `this` before it is read.
/// * `source` - `r5`, three-word record copied to the stack.
/// * `_r6`, `_r7` - unused incoming registers.
/// * `selector` - `r8`; the value `2` suppresses the update.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `source` must be readable for three words and `this+0x44` must be the
/// property block `0x801A3880` expects.
///
/// # Confidence
/// medium - both guards, the copy size and the call target are literal; the
/// selector's meaning is inferred from the [`process_effect_channels_8026aa30`] sibling.
pub unsafe fn write_record_to_block_8026c210(
    this: usize,
    _r4: u32,
    source: usize,
    _r6: u32,
    _r7: u32,
    selector: i32,
) {
    let obj8026c210 = Obj8026c210::at(this);
    if obj8026c210.unk_c() == 0 {
        return;
    }
    if selector == 2 {
        return;
    }
    let buffer = GuestLocal::at_frame(0x08, [0u32; 3]);
    let base = buffer.as_ptr() as usize;
    for lane in 0..3 {
        Obj8026c210Base::at(base).set_unk_0_by_4(lane, Obj8026c210Source::at(source).unk_0_by_4(lane));
    }
    platform::call2(0x801A_3880, base as u32, (this + 0x44) as u32);
}

// ---------------------------------------------------------------------------
// 0x8026C270 - deleting destructor (vtable 0x8034EB90)
// ---------------------------------------------------------------------------

/// Deleting destructor: installs vtable `0x8034EB90`, runs its `+0x10` and
/// `+0x20` slots, and frees when the delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026C270`.
/// - Address: `0x8026C270`, extent `124` bytes, ending at the `bclr 20,0` at
///   `0x8026C2E8`; one zero word follows and the next body starts at
///   `0x8026C2F0`.
/// - Table: slot `0` of the run at `0x8034EB98` (word at `0x8034EB98`), the
///   deleting destructor of the descriptor whose header is `0x8034EB90`.
/// - Observed: `cmpi r3,0` guards the body; `stw 0x8034EB90,0(r3)`; the
///   literal table's `+0x10` slot (`0x8034EBA0` -> `0x8026BED0`) runs with
///   `r3 = this`; then `lwz r12,0(this)` and its `+0x20` slot (`0x8026BE00`)
///   run with `r3 = this`; a signed `> 0` test on `r4` frees through
///   `0x802B9280`; `mr r3,this`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null (r3).
/// * `flags` - `r4`; values above zero request the heap release.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be a live object of the class whose vtable is
/// `0x8034EB90`, and a positive `flags` must denote a heap allocation
/// `0x802B9280` can release.
///
/// # Confidence
/// medium - the vtable word, both slots, the sign test and the free call are
/// literal; the class is identified only by the vtable it installs.
pub unsafe fn destroy_object_8026c270(this: u32, flags: i32) -> u32 {
    if this != 0 {
        write_u32(this as usize, 0x8034_EB90);
        let first = Dat8034eb90::at(0x8034_EB90).unk_10() as usize;
        platform::call1(first, this);
        let vtable = read_u32(this as usize) as usize;
        let second = read_u32(vtable + crate::game::vslot::NW4R_SND_FX_REVERB_HI_RELEASE_WORK_BUFFER) as usize;
        platform::call1(second, this);
        if flags > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8026C440 - refresh the +0x48/+0x190 pair
// ---------------------------------------------------------------------------

/// Refreshes the size word of the `+0x48`/`+0x190` property pair through the
/// `0x80265330` guard.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026C440`.
/// - Address: `0x8026C440`, extent `296` bytes, ending at the `bclr 20,0` at
///   `0x8026C564`; two zero words follow and the next body starts at
///   `0x8026C570`.
/// - Table: slot `1` of the run at `0x8034EBC0` (word at `0x8034EBC4`), in the
///   seven-method descriptor whose header is `0x8034EBB8`.
/// - Observed: the [`init_chorus_effect_8026ac20`] shape with `0x801A3460(this+0x48)` and
///   `0x801A44B0(this+0x190)` for the two measurements and `this+0x14` for the
///   capacity and the guard; mode `2` flushes `+0x190` through `0x801A4540`,
///   any other mode flushes `+0x48` through `0x801A34F0`.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag, the `+0x10` state word, the
///   `+0x14` writer word and both property blocks (r3).
///
/// # Returns
/// `1` when the chosen flush returned non-zero, otherwise `0`.
///
/// # Safety
/// Same as [`init_chorus_effect_8026ac20`].
///
/// # Confidence
/// medium - the body is literal and differs from [`init_chorus_effect_8026ac20`] only in the
/// two blocks and their `nw4r` call pairs.
pub unsafe fn init_reverb_hi_effect_8026c440(this: usize) -> u32 {
    lane_p67_refresh_pair(
        this,
        0x14,
        0x48,
        0x801A_3460,
        0x801A_34F0,
        0x190,
        0x801A_44B0,
        0x801A_4540,
    )
}

// ---------------------------------------------------------------------------
// 0x8026C950 - two-state property writer for +0x190/+0x48
// ---------------------------------------------------------------------------

/// Applies a three- or four-word property record to the `+0x48` or `+0x190`
/// block, gated by the `+0x0C` flag and the `+0x10` state.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026C950`.
/// - Address: `0x8026C950`, extent `160` bytes, ending at the `bclr 20,0` at
///   `0x8026C9EC`; the next body starts at `0x8026C9F0`.
/// - Table: slot `3` of the run at `0x8034EBC0` (word at `0x8034EBCC`), in the
///   seven-method descriptor whose header is `0x8034EBB8`.
/// - Observed: `lbz r0,0xC(this)` guards; `(r8-2)` goes through
///   `cntlzw`/`rlwinm 27,5,31` to build `1` only when `r8 == 2`, and that
///   value must equal the `+0x10` word; state `1` copies four words to
///   `r1+0x18` and calls `0x801A48F0(&r1+0x18, this+0x190)`, otherwise three
///   words go to `r1+8` and `0x801A3880(&r1+8, this+0x48)`.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag, the `+0x10` state and both
///   property blocks.
/// * `_r4` - incoming `r4`; overwritten with `this` before it is read.
/// * `source` - `r5`, three- or four-word record copied to the stack.
/// * `_r6`, `_r7` - unused incoming registers.
/// * `selector` - `r8`; `2` selects the four-word/`+0x190` path.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `source` must be readable for the selected word count and the chosen
/// `+0x48`/`+0x190` block must accept the callee.
///
/// # Confidence
/// medium - the selector idiom, equality gate, copy sizes and call targets are
/// literal; the property system's meaning is inferred from [`process_effect_channels_8026afd0`].
pub unsafe fn process_effect_channels_8026c950(
    this: usize,
    _r4: u32,
    source: usize,
    _r6: u32,
    _r7: u32,
    selector: i32,
) {
    let obj8026c950 = Obj8026c950::at(this);
    if obj8026c950.unk_c() == 0 {
        return;
    }
    let state = obj8026c950.unk_10();
    let desired = (selector == 2) as u32;
    if desired != state {
        return;
    }
    let buffer = GuestLocal::at_frame_unwritten(0x08, [0u32; 8]);
    let base = buffer.as_ptr() as usize;
    if state == 1 {
        for lane in 0..4 {
            Obj8026c950Base::at(base).set_unk_10_by_4(lane, Obj8026c950Source::at(source).unk_0_by_4(lane));
        }
        platform::call2(0x801A_48F0, (base + 0x10) as u32, (this + 0x190) as u32);
    } else {
        for lane in 0..3 {
            Obj8026c950Base::at(base).set_unk_0_by_4(lane, Obj8026c950Source::at(source).unk_0_by_4(lane));
        }
        platform::call2(0x801A_3880, base as u32, (this + 0x48) as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x8026CC00 - refresh the single +0x40 block
// ---------------------------------------------------------------------------

/// Refreshes the size word of the single `+0x40` property block through the
/// `0x80265330` guard.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026CC00`.
/// - Address: `0x8026CC00`, extent `180` bytes, ending at the `bclr 20,0` at
///   `0x8026CCB0`; three zero words follow and the next body starts at
///   `0x8026CCC0`.
/// - Table: slot `1` of the run at `0x8034EBE8` (word at `0x8034EBEC`), in the
///   seven-method descriptor whose header is `0x8034EBE0`.
/// - Observed: the [`call_lane_p67_refresh_one_8026be10`] shape with `0x801A6960(this+0x40)` for the
///   measurement and `0x801A69C0(this+0x40)` for the flush; the capacity and
///   the guard word are `this+0x10`.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag, the `+0x10` writer word and the
///   `+0x40` property block (r3).
///
/// # Returns
/// `1` when the flush returned non-zero, otherwise `0`.
///
/// # Safety
/// Same as [`call_lane_p67_refresh_one_8026be10`].
///
/// # Confidence
/// medium - the body is literal and matches the [`call_lane_p67_refresh_one_8026be10`] sibling apart
/// from the block offset and the `nw4r` call pair.
pub unsafe fn call_lane_p67_refresh_one_8026cc00(this: usize) -> u32 {
    lane_p67_refresh_one(this, 0x10, 0x40, 0x801A_6960, 0x801A_69C0)
}

// ---------------------------------------------------------------------------
// 0x8026CFD0 - write a three-word record into the +0x40 block
// ---------------------------------------------------------------------------

/// Applies a three-word property record to `this+0x40` when the `+0x0C` flag is
/// set and `r8` is not `2`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026CFD0`.
/// - Address: `0x8026CFD0`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x8026D024`; two zero words follow and the next body starts at
///   `0x8026D030`.
/// - Table: slot `3` of the run at `0x8034EBE8` (word at `0x8034EBF4`), in the
///   seven-method descriptor whose header is `0x8034EBE0`.
/// - Observed: `lbz r0,0xC(this)` and `cmpi r8,2` both return early; the three
///   words at `r5` are copied to `r1+8`, `r1+0xC` and `r1+0x10`, then
///   `bl 0x801A6D30(&r1+8, this+0x40)`.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag and the `+0x40` property block.
/// * `_r4` - incoming `r4`; overwritten with `this` before it is read.
/// * `source` - `r5`, three-word record copied to the stack.
/// * `_r6`, `_r7` - unused incoming registers.
/// * `selector` - `r8`; the value `2` suppresses the update.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same as [`write_record_to_block_8026c210`].
///
/// # Confidence
/// medium - the body is literal and matches the [`write_record_to_block_8026c210`] sibling apart
/// from the block offset and the callee.
pub unsafe fn write_record_to_block_8026cfd0(
    this: usize,
    _r4: u32,
    source: usize,
    _r6: u32,
    _r7: u32,
    selector: i32,
) {
    let obj8026cfd0 = Obj8026cfd0::at(this);
    if obj8026cfd0.unk_c() == 0 {
        return;
    }
    if selector == 2 {
        return;
    }
    let buffer = GuestLocal::at_frame(0x08, [0u32; 3]);
    let base = buffer.as_ptr() as usize;
    for lane in 0..3 {
        Obj8026cfd0Base::at(base).set_unk_0_by_4(lane, Obj8026cfd0Source::at(source).unk_0_by_4(lane));
    }
    platform::call2(0x801A_6D30, base as u32, (this + 0x40) as u32);
}

// ---------------------------------------------------------------------------
// 0x8026D030 - deleting destructor (vtable 0x8034EBE0)
// ---------------------------------------------------------------------------

/// Deleting destructor: installs vtable `0x8034EBE0`, runs its `+0x10` and
/// `+0x20` slots, and frees when the delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026D030`.
/// - Address: `0x8026D030`, extent `124` bytes, ending at the `bclr 20,0` at
///   `0x8026D0A8`; one zero word follows and the next body starts at
///   `0x8026D0B0`.
/// - Table: slot `0` of the run at `0x8034EBE8` (word at `0x8034EBE8`), the
///   deleting destructor of the descriptor whose header is `0x8034EBE0`.
/// - Observed: byte-identical to [`destroy_object_8026c270`] apart from the installed
///   vtable word: the literal table's `+0x10` slot (`0x8034EBF0` ->
///   `0x8026CCC0`) runs, then `[this]+0x20` (`0x8026CBF0`), the signed `> 0`
///   test frees through `0x802B9280`, and `this` is returned.
///
/// # Arguments
/// * `this` - object being destroyed; may be null (r3).
/// * `flags` - `r4`; values above zero request the heap release.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// Same as [`destroy_object_8026c270`], with the `0x8034EBE0` vtable.
///
/// # Confidence
/// medium - the body is literal and matches the [`destroy_object_8026c270`] sibling; the
/// class is identified only by its vtable.
pub unsafe fn destroy_object_8026d030(this: u32, flags: i32) -> u32 {
    if this != 0 {
        write_u32(this as usize, 0x8034_EBE0);
        let first = Dat8034ebe0::at(0x8034_EBE0).unk_10() as usize;
        platform::call1(first, this);
        let vtable = read_u32(this as usize) as usize;
        let second = read_u32(vtable + crate::game::vslot::NW4R_SND_FX_REVERB_STD_RELEASE_WORK_BUFFER) as usize;
        platform::call1(second, this);
        if flags > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8026D200 - refresh the +0x44/+0x12C pair
// ---------------------------------------------------------------------------

/// Refreshes the size word of the `+0x44`/`+0x12C` property pair through the
/// `0x80265330` guard.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026D200`.
/// - Address: `0x8026D200`, extent `296` bytes, ending at the `bclr 20,0` at
///   `0x8026D324`; two zero words follow and the next body starts at
///   `0x8026D330`.
/// - Table: slot `1` of the run at `0x8034EC10` (word at `0x8034EC14`), in the
///   seven-method descriptor whose header is `0x8034EC08`.
/// - Observed: the [`init_chorus_effect_8026ac20`] shape with `0x801A6960(this+0x44)` and
///   `0x801A7690(this+0x12C)` for the two measurements and `this+0x14` for the
///   capacity and the guard; mode `2` flushes `+0x12C` through `0x801A76F0`,
///   any other mode flushes `+0x44` through `0x801A69C0`.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag, the `+0x10` state word, the
///   `+0x14` writer word and both property blocks (r3).
///
/// # Returns
/// `1` when the chosen flush returned non-zero, otherwise `0`.
///
/// # Safety
/// Same as [`init_chorus_effect_8026ac20`].
///
/// # Confidence
/// medium - the body is literal and differs from [`init_chorus_effect_8026ac20`] only in the
/// two blocks and their `nw4r` call pairs.
pub unsafe fn init_reverb_std_effect_8026d200(this: usize) -> u32 {
    lane_p67_refresh_pair(
        this,
        0x14,
        0x44,
        0x801A_6960,
        0x801A_69C0,
        0x12C,
        0x801A_7690,
        0x801A_76F0,
    )
}

// ---------------------------------------------------------------------------
// 0x8026D6D0 - two-state property writer for +0x12C/+0x44
// ---------------------------------------------------------------------------

/// Applies a three- or four-word property record to the `+0x44` or `+0x12C`
/// block, gated by the `+0x0C` flag and the `+0x10` state.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026D6D0`.
/// - Address: `0x8026D6D0`, extent `160` bytes, ending at the `bclr 20,0` at
///   `0x8026D76C`; the next body starts at `0x8026D770`.
/// - Table: slot `3` of the run at `0x8034EC10` (word at `0x8034EC1C`), in the
///   seven-method descriptor whose header is `0x8034EC08`.
/// - Observed: the [`process_effect_channels_8026c950`] shape with the four-word arm writing to
///   `r1+0x18` and calling `0x801A7A80(&r1+0x18, this+0x12C)`, and the
///   three-word arm writing to `r1+8` and calling
///   `0x801A6D30(&r1+8, this+0x44)`; `+0x10` must equal `(r8 == 2)`.
///
/// # Arguments
/// * `this` - object owning the `+0x0C` flag, the `+0x10` state and both
///   property blocks.
/// * `_r4` - incoming `r4`; overwritten with `this` before it is read.
/// * `source` - `r5`, three- or four-word record copied to the stack.
/// * `_r6`, `_r7` - unused incoming registers.
/// * `selector` - `r8`; `2` selects the four-word/`+0x12C` path.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same as [`process_effect_channels_8026c950`].
///
/// # Confidence
/// medium - the body is literal and matches the [`process_effect_channels_8026c950`] sibling apart
/// from the block offsets and their `nw4r` call pairs.
pub unsafe fn process_effect_channels_8026d6d0(
    this: usize,
    _r4: u32,
    source: usize,
    _r6: u32,
    _r7: u32,
    selector: i32,
) {
    let obj8026d6d0 = Obj8026d6d0::at(this);
    if obj8026d6d0.unk_c() == 0 {
        return;
    }
    let state = obj8026d6d0.unk_10();
    let desired = (selector == 2) as u32;
    if desired != state {
        return;
    }
    let buffer = GuestLocal::at_frame_unwritten(0x08, [0u32; 8]);
    let base = buffer.as_ptr() as usize;
    if state == 1 {
        for lane in 0..4 {
            Obj8026d6d0Base::at(base).set_unk_10_by_4(lane, Obj8026d6d0Source::at(source).unk_0_by_4(lane));
        }
        platform::call2(0x801A_7A80, (base + 0x10) as u32, (this + 0x12C) as u32);
    } else {
        for lane in 0..3 {
            Obj8026d6d0Base::at(base).set_unk_0_by_4(lane, Obj8026d6d0Source::at(source).unk_0_by_4(lane));
        }
        platform::call2(0x801A_6D30, base as u32, (this + 0x44) as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x80272A90 - two-step refresh and callback report
// ---------------------------------------------------------------------------

/// Runs the child's virtual slots `+0x44` and `+0x14`, then reports through
/// `[this+0x1C]`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80272A90`; reached from the
///   data word at `0x8034F044`.
/// - Address: `0x80272A90`, extent `248` bytes, ending at the `bclr 20,0` at
///   `0x80272B84`; two zero words follow and the next body starts at
///   `0x80272B90`.
/// - Table: slot `1` of the run at `0x8034F040` (word at `0x8034F044`), in the
///   four-method descriptor whose header is `0x8034F038` and whose slot `0` is
///   the already-staged [`release_base_and_free_80272440`].
/// - Observed: zeroes `r4`/`r5`, calls the child `[this+0x10]`'s virtual slot
///   `+0x44`, then its `+0x14` slot with `([this+0x14], [this+0x18])`; stores
///   `0` at `+0x10`; when the result is `-3` or differs from `[this+0x18]` it
///   calls `[this+0x1C](0, 0, [this+0x20])` if that pointer exists; the
///   success arm parses `[this+0x14]` with `0x80270D20`/`0x80270D90` and
///   reports `(1, value, [this+0x20])` through the same callback.
///
/// # Arguments
/// * `this` - owner of the child, state and callback words (r3).
///
/// # Returns
/// `-3` or the slot result when no callback is installed, otherwise the
/// callback's `r3`; in the success arm the parsed value when no callback is
/// installed.
///
/// # Safety
/// `[this+0x10]` must be a live object with virtual slots `+0x44`/`+0x14`, and
/// a non-zero `[this+0x1C]` must be callable with three integer arguments.
///
/// # Confidence
/// medium - the calls, stores and comparisons are literal; the meaning of the
/// `-3` sentinel and of the callback are inferred.
pub unsafe fn run_child_and_report_80272a90(this: u32) -> u32 {
    let obj80272a90 = Obj80272a90::at(this as usize);
    let child = obj80272a90.child();
    vcall2(child, 0x44, 0, 0);
    let child = obj80272a90.child();
    let status = vcall2(
        child,
        0x14,
        obj80272a90.unk_14(),
        obj80272a90.unk_18(),
    );
    obj80272a90.set_child(0);
    let callback = obj80272a90.callback();
    let context = obj80272a90.context();
    if status as i32 == -3 {
        if callback != 0 {
            return platform::call3(callback as usize, 0, 0, context);
        }
        return status;
    }
    if status != obj80272a90.unk_18() {
        if callback != 0 {
            return platform::call3(callback as usize, 0, 0, context);
        }
        return status;
    }
    let parsed = GuestLocal::at_frame(0x08, [0u32; 2]);
    platform::call2(
        0x8027_0D20,
        parsed.as_ptr() as u32,
        obj80272a90.unk_14(),
    );
    let value = platform::call1(0x8027_0D90, parsed.as_ptr() as u32);
    // 80272B54, 80272B64 load both words after the two calls.
    let callback = obj80272a90.callback();
    if callback != 0 {
        return platform::call3(callback as usize, 1, value, obj80272a90.context());
    }
    value
}

/// Builds the sixteen-word effect matrix at `this + 0x04..+0x40`.
///
/// # Original (untabled)
/// - Ghidra: none - shared transcription of the matrix block in
///   `0x802BF9D0` and `0x802BFB90`.
/// - Observed: `f27 = ((2*[+0x48])*[+0x5C]*[+0x60])*0.5`,
///   `f29 = ((2*[+0x48])*[+0x5C])*0.5`; the sign pairs are chosen by the
///   `+0x6C` bits 0 and 1; `s = 1/((f27-f28)*scale)` with two
///   `0x802BF060` scale reads; the cells contain `(2*[+0x48])*s` at `+0x04`,
///   `s*(f27+f28)*scale` at `+0x0C`, `-1.0` at `+0x3C`,
///   `(2*[+0x48])/(f30-f29)` at `+0x18`, `-[+0x48]/([+0x4C]-[+0x48])` at
///   `+0x2C`, `(-([+0x4C]*[+0x48]))/([+0x4C]-[+0x48])` at `+0x30`, and zero
///   in the remaining cells.
///
/// # Safety
/// `this` must be readable through `+0x60` and writable through `+0x40`.
unsafe fn build_effect_matrix(this: usize) {
    let obj_build_effect_matrix = ObjBuildEffectMatrix::at(this);
    let two = platform::read_f32(SDA2_802BF9D0_TWO);
    let half = platform::read_f32(SDA2_802BF9D0_HALF);
    let f2 = (two * obj_build_effect_matrix.unk_48()) * obj_build_effect_matrix.unk_5c();
    let f27 = (f2 * obj_build_effect_matrix.unk_60()) * half;
    let f29 = f2 * half;
    let (f28, f27) = if platform::call1(0x802B_F9B0, this as u32) != 0 {
        (f27, -f27)
    } else {
        (-f27, f27)
    };
    let (f30, f29) = if platform::call1(0x802B_F9C0, this as u32) != 0 {
        (-f29, f29)
    } else {
        (f29, -f29)
    };
    let scale = platform::guest_fn!(0x802B_F060usize, fn() -> f32)();
    // The mirrored operands have opposite signs. Preserve the first NaN's
    // sign and payload when both operands are NaN.
    let width = if f27.is_nan() { f27 } else { f27 - f28 };
    let scaled_width = if width.is_nan() { width } else { width * scale };
    let s = 1.0 / scaled_width;
    let p48 = obj_build_effect_matrix.unk_48();
    obj_build_effect_matrix.set_unk_8(0.0);
    let twice_near = two * p48;
    obj_build_effect_matrix.set_unk_4(if twice_near.is_nan() {
        twice_near
    } else {
        twice_near * s
    });
    let scale = platform::guest_fn!(0x802B_F060usize, fn() -> f32)();
    let p48 = obj_build_effect_matrix.unk_48();
    let p4c = obj_build_effect_matrix.unk_4c();
    let height = if f30.is_nan() { f30 } else { f30 - f29 };
    let inv_d = 1.0 / height;
    // fsubs and fmuls propagate the first NaN operand, quieting its payload.
    // The +0x2C multiply uses fneg(f6) first, while +0x30 uses the reciprocal.
    let quiet = |x: f32| f32::from_bits(x.to_bits() | 0x0040_0000);
    let inv_dx = if p4c.is_nan() {
        quiet(p4c)
    } else if p48.is_nan() {
        quiet(p48)
    } else {
        1.0 / (p4c - p48)
    };
    let p48x4c = p4c * p48;
    obj_build_effect_matrix.set_unk_3c(-1.0);
    obj_build_effect_matrix.set_unk_10(0.0);
    obj_build_effect_matrix.set_unk_14(0.0);
    obj_build_effect_matrix.set_unk_20(0.0);
    obj_build_effect_matrix.set_unk_1c(if f30.is_nan() {
        inv_d
    } else {
        inv_d * (f30 + f29)
    });
    obj_build_effect_matrix.set_unk_24(0.0);
    obj_build_effect_matrix.set_unk_28(0.0);
    obj_build_effect_matrix.set_unk_c(if f27.is_nan() {
        s
    } else {
        s * ((f27 + f28) * scale)
    });
    obj_build_effect_matrix.set_unk_34(0.0);
    obj_build_effect_matrix.set_unk_38(0.0);
    obj_build_effect_matrix.set_unk_40(0.0);
    obj_build_effect_matrix.set_unk_18(crate::platform::fmuls((two * p48) as f64, inv_d as f64));
    obj_build_effect_matrix.set_unk_2c(if p48.is_nan() { quiet(-p48) } else { -p48 * inv_dx });
    obj_build_effect_matrix.set_unk_30(if inv_dx.is_nan() { inv_dx } else { inv_dx * -p48x4c });
}

// ---------------------------------------------------------------------------
// 0x802BF9D0 - effect matrix build and GX submission (pointer-table target)
// ---------------------------------------------------------------------------

/// Builds the effect matrix at `this + 4` and submits it through `0x801C9840`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BF9D0`.
/// - Address: `0x802BF9D0`, extent `440` bytes, ending at `bclr 20,0` at
///   `0x802BFB84`; zero words at `0x802BFB88`/`0x802BFB8C` separate it from
///   `0x802BFB90`.
/// - Table: slot `1` of `0x803500B0` (word at `0x803500B4`), role unknown.
/// - Observed: `stwu r1,-0x60`; six saved FPRs; `lfs f1,[r2-0x3EA4]` (2.0);
///   `f27 = 2*[+0x48]*[+0x5C]*[+0x60]*0.5`, `f29 = 2*[+0x48]*[+0x5C]*0.5`;
///   `bl 0x802BF9B0` / `bl 0x802BF9C0` select the sign pairs; two
///   `bl 0x802BF060` scale reads; sixteen `stfs` fill `this+4..this+0x40`;
///   `li r4,0` and `bl 0x801C9840` with `r3=this+4`.
///
/// # Arguments
/// * `this` - effect object; the matrix occupies `+0x04..+0x40`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be readable through `+0x60` and writable through `+0x40`.
///
/// # Confidence
/// medium - every store offset and arithmetic step is literal; the matrix and
/// flag roles are inferred from the sibling `0x802BFB90`.
pub unsafe fn build_effect_matrix_and_set_projection_802bf9d0(this: usize) {
    build_effect_matrix(this);
    platform::call2(FN_801C9840, (this + 0x04) as u32, 0);
}

// ---------------------------------------------------------------------------
// 0x802BFB90 - effect matrix build without submission (pointer-table target)
// ---------------------------------------------------------------------------

/// Builds the same effect matrix as `0x802BF9D0` and returns without
/// submitting it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BFB90`.
/// - Address: `0x802BFB90`, extent `416` bytes, ending at `bclr 20,0` at
///   `0x802BFD2C`; the next word is the `blr` leaf at `0x802BFD30`.
/// - Table: slot `2` of `0x803500B0` (word at `0x803500B8`), role unknown.
/// - Observed: the identical `f27`/`f29` seed, `0x802BF9B0`/`0x802BF9C0`
///   sign selection, two `0x802BF060` scale reads and sixteen `stfs` filling
///   `this+4..this+0x40` as in `0x802BF9D0`; the body ends with the FPR
///   restores and `bclr` and has no `0x801C9840` call.
///
/// # Arguments
/// * `this` - effect object; the matrix occupies `+0x04..+0x40`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be readable through `+0x60` and writable through `+0x40`.
///
/// # Confidence
/// medium - every store offset and arithmetic step is literal; the matrix and
/// flag roles are inferred from the sibling `0x802BF9D0`.
pub unsafe fn build_effect_matrix_thunk_802bfb90(this: usize) {
    build_effect_matrix(this);
}

/// `r2 - 0x3EA4` -> `0x8042F1DC`: `2.0`, the scale factor of the effect
/// matrix seed.
const SDA2_802BF9D0_TWO: usize = 0x8042_F1DC;
/// `r2 - 0x3EB0` -> `0x8042F1D0`: `0.5`, the half factor of the matrix seed.
const SDA2_802BF9D0_HALF: usize = 0x8042_F1D0;
/// `0x801C9840` - submits the built matrix (see [`build_effect_matrix_and_set_projection_802bf9d0`]).
const FN_801C9840: usize = 0x801C_9840;

// ===========================================================================
// Lane P86 (work/phase15/v2/v16.tsv) - unreferenced `.text` starts in
// `0x8027DEC0..0x802A5F30` that no data word names
// ===========================================================================
//
// The six bodies below are the leftovers of slices r22/r23 (`v16.tsv` is the
// later re-scan of that pool): three descendants of the `0x802A62xx`
// normalise ladder and three state/teardown bodies of the `+0xB58` record
// arrays. Every start is preceded by a `blr`, an unconditional branch or zero
// words. The interior returns, default switch arms and alignment fillers of
// the same slice are listed with their preceding branches in
// `work/phase15/lane-P86.md`; the five starts already staged by lane P57
// (`0x802A6200`, `0x802AABB0`, `0x802AACD0`, `0x802AAF50`, `0x802AB220`) are
// not repeated here.

/// `r2 - 0x4088` -> `0x8042EFF8`: the `1.1920929e-7` squared-length window used
/// by the `0x802A5Cxx`/`0x802A5Fxx` pair.
const VEC_EPSILON_5C_SDA: usize = 0x8042_EFF8;
/// `r2 - 0x412C` -> `0x8042EF54`: the same `1.1920929e-7` value from the other
/// small-data cell, compared by `0x8029F1A0`.
const VEC_EPSILON_F1_SDA: usize = 0x8042_EF54;
/// `r13 - 0x4A60` -> `0x8042AC20`: the block marker the vtable `+8` list walk
/// of the two `+0x808` bodies stops at.
const SDA1_LIST_MARKER: usize = 0x8042_AC20;
/// `0x8027B5F0` - the manager accessor whose `+0x354` word is the mutex.
const FN_8027B5F0_MANAGER: usize = 0x8027_B5F0;
/// `0x801B2E60` - takes the mutex at `manager+0x354`.
const FN_801B2E60_LOCK: usize = 0x801B_2E60;
/// `0x801B2F40` - releases the mutex at `manager+0x354`.
const FN_801B2F40_UNLOCK: usize = 0x801B_2F40;

/// The compiler's `xori`/`cntlzw`/`slw`/`rlwinm 1,31,31` fold applied to
/// `0x801CEF60`'s state word.
///
/// It shifts the word left by `clz(word ^ 1)` and tests bit 30 of the result,
/// i.e. it tests the bit just below the word's most significant set bit (and
/// is always zero for `word` 0 or 1). The two `+0x808` bodies use it as the
/// acceptance gate before clearing `+0x109`.
unsafe fn dvd_state_bit_gate() -> bool {
    let state = call0_u32(0x801C_EF60);
    let shift = (state ^ 1).leading_zeros();
    let scaled = state.wrapping_shl(shift);
    ((scaled >> 31) & 1) != 0
}

/// Walks the descriptor-strided node chain rooted at `node`.
///
/// Each step reloads the stride halfword at `descriptor+0x42` and reads the
/// link word at `node + stride + word_offset`; the walk stops at null or at a
/// node whose `+0x0C` word is `1`.
///
/// # Safety
/// The chain must be null-terminated and every reached node readable through
/// `+0x0C`; `descriptor` readable through `+0x42`.
unsafe fn walk_state_one(descriptor: usize, mut node: usize, word_offset: usize) -> usize {
    let descriptor_view = Obj8029f7e0Descriptor::at(descriptor);
    while node != 0 && Obj8029eec0Node::at(node).state() != 1 {
        let step = descriptor_view.stride() as usize;
        node = read_u32(node.wrapping_add(step).wrapping_add(word_offset)) as usize;
    }
    node
}

/// Builds `normalise(first) - normalise(second)` at `out` for the two
/// `stwu`-framed starts that subtract the same `points` triple from both
/// descriptor-strided nodes.
///
/// # Safety
/// `out` writable for 12 bytes; `owner` readable at `+0` and `+0x98..+0xA0`;
/// `points` readable through `+0xB4`; both chains null-terminated.
unsafe fn descendant_direction(out: usize, owner: usize, points: usize, epsilon: usize) {
    let out_view = Vec3 { addr: out as u32 };
    let owner_view = Obj8029eec0::at(owner);
    let points_view = Obj8029eec0Node::at(points);
    let descriptor = owner_view.unk_0() as usize;
    let descriptor_view = Obj8029f7e0Descriptor::at(descriptor);
    let stride = descriptor_view.stride() as usize;
    let first = walk_state_one(
        descriptor,
        read_u32(points.wrapping_add(stride)) as usize,
        0,
    );
    let first_view = Obj8029eec0Node::at(first);
    let second = walk_state_one(
        descriptor,
        read_u32(points.wrapping_add(stride).wrapping_add(4)) as usize,
        4,
    );
    let second_view = Obj8029eec0Node::at(second);

    let mut from_first = [0.0f32; 3];
    if first != 0 {
        from_first = [
            first_view.position() - points_view.position(),
            first_view.unk_b0() - points_view.unk_b0(),
            first_view.unk_b4() - points_view.unk_b4(),
        ];
        vector_normalize3(&mut from_first, read_f32(epsilon), [0.0; 3]);
    }

    let mut from_second = [0.0f32; 3];
    if second != 0 {
        from_second = [
            second_view.position() - points_view.position(),
            second_view.unk_b0() - points_view.unk_b0(),
            second_view.unk_b4() - points_view.unk_b4(),
        ];
        vector_normalize3(&mut from_second, read_f32(epsilon), [0.0; 3]);
    }

    let mut direction = [
        from_first[0] - from_second[0],
        from_first[1] - from_second[1],
        from_first[2] - from_second[2],
    ];
    out_view.set_x(direction[0]);
    out_view.set_y(direction[1]);
    out_view.set_z(direction[2]);
    vector_normalize3(
        &mut direction,
        read_f32(epsilon),
        [
            owner_view.fallback_dir(),
            owner_view.unk_9c(),
            owner_view.unk_a0(),
        ],
    );
    out_view.set_x(direction[0]);
    out_view.set_y(direction[1]);
    out_view.set_z(direction[2]);
}

// ---------------------------------------------------------------------------
// 0x8029F1A0 - normalise the difference of two descendant directions
// ---------------------------------------------------------------------------

/// Difference of two normalised descendant directions of `points`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8029F1A0`.
/// - Address: `0x8029F1A0`, extent `628` bytes, ending at the `bclr 20,0` at
///   `0x8029F414`; two zero words separate it from `0x8029F420`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `work/phase15/v2/v16.tsv` (slice r22 leftover).
/// - Observed: `lwz r6,0(r4)` / `lhz r0,0x42(r6)` roots two walks from
///   `points+stride` (link word at `node+stride`) and `points+stride+4`
///   (link word at `node+stride+4`), both stopping at a node whose `+0x0C`
///   word is `1`. Each non-null node subtracts `points+0xAC..+0xB4` from its
///   own `+0xAC..+0xB4`; a null node leaves that triple zero. The two vectors
///   are normalised (`ps_mul`/`ps_madd`/`ps_sum0`, window `1.1920929e-7` from
///   `0x8042EF54`, `bl 0x80237BA0`), their difference is normalised again,
///   and below the window `owner+0x98..+0xA0` is copied instead.
///
/// # Arguments
/// * `out` - three-float destination (`r3`/`r30`).
/// * `owner` - descriptor holder and final fallback source (`r4`/`r31`).
/// * `points` - subtracted triple and both walk roots (`r5`/`r27`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `out` writable for 12 bytes; `owner` readable at `+0` and `+0x98..+0xA0`;
/// `points` readable through `+0xB4`; both node chains null-terminated.
///
/// # Confidence
/// medium - both walks, the two subtract arms, the epsilon and the normalise
/// ladder are literal; the object roles are inferred from the offsets.
pub unsafe fn call_descendant_direction_8029f1a0(out: usize, owner: usize, points: usize) {
    descendant_direction(out, owner, points, VEC_EPSILON_F1_SDA);
}

// ---------------------------------------------------------------------------
// 0x802A5CB0 - the same pair of descendant directions, second constant cell
// ---------------------------------------------------------------------------

/// Byte-equivalent twin of [`call_descendant_direction_8029f1a0`] using `0x8042EFF8`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A5CB0`.
/// - Address: `0x802A5CB0`, extent `628` bytes, ending at the `bclr 20,0` at
///   `0x802A5F24`; two zero words precede `0x802A5F30`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `work/phase15/v2/v16.tsv` (slice r22 leftover).
/// - Observed: every instruction matches [`call_descendant_direction_8029f1a0`] apart from the two
///   small-data cells: the zero seed is `0x8042F000` and the epsilon is
///   `0x8042EFF8` (both `0.0` and `1.1920929e-7`).
///
/// # Arguments
/// * `out` - three-float destination (`r3`/`r30`).
/// * `owner` - descriptor holder and final fallback source (`r4`/`r31`).
/// * `points` - subtracted triple and both walk roots (`r5`/`r27`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same as [`call_descendant_direction_8029f1a0`].
///
/// # Confidence
/// medium - instruction-for-instruction equal to [`call_descendant_direction_8029f1a0`]; only the
/// constant cells differ.
pub unsafe fn call_descendant_direction_802a5cb0(out: usize, owner: usize, points: usize) {
    descendant_direction(out, owner, points, VEC_EPSILON_5C_SDA);
}

// ---------------------------------------------------------------------------
// 0x802A5F30 - descendant direction with descriptor fallback roots
// ---------------------------------------------------------------------------

/// Difference of two normalised descendant directions, with `+0x3C`/`+0x38`
/// fallback roots when a walk comes back null.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A5F30`.
/// - Address: `0x802A5F30`, extent `708` bytes, ending at the `bclr 20,0` at
///   `0x802A61F4`; two zero words precede `0x802A6200`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `work/phase15/v2/v16.tsv` (slice r22 leftover).
/// - Observed: the first walk starts at `points+stride` (link word at
///   `node+stride`); when it returns null it restarts at
///   `*(descriptor+0x3C)` with the same links. The second starts at
///   `points+stride+4` (link word at `node+stride+4`) and its null fallback is
///   `*(descriptor+0x38)`. Both nodes are subtracted from the `points` triple,
///   normalised with a zero fallback and differenced; the result is normalised
///   against `0x8042EFF8` (`1.1920929e-7`) with `owner+0x98..+0xA0` as the
///   final fallback. Unlike the `0x802A5CB0` pair there is no null test before
///   either `+0xAC` read.
///
/// # Arguments
/// * `out` - three-float destination (`r3`/`r29`).
/// * `owner` - descriptor holder and final fallback source (`r4`/`r30`).
/// * `points` - subtracted triple and both walk roots (`r5`/`r31`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `out` writable for 12 bytes; `owner` readable at `+0` and `+0x98..+0xA0`;
/// `points` readable through `+0xB4`; both chains null-terminated and the
/// `+0x3C`/`+0x38` fallback roots non-null (the original dereferences the
/// result without a guard).
///
/// # Confidence
/// medium - the walks, the fallback roots, the subtract arms and the
/// normalise ladder are literal; the object roles are inferred from offsets.
pub unsafe fn combine_descendant_directions_802a5f30(out: usize, owner: usize, points: usize) {
    let out_view = Vec3 { addr: out as u32 };
    let owner_view = Obj8029eec0::at(owner);
    let points_view = Obj8029eec0Node::at(points);
    let descriptor = owner_view.unk_0() as usize;
    let descriptor_view = Obj8029f7e0Descriptor::at(descriptor);
    let stride = descriptor_view.stride() as usize;

    let mut first = walk_state_one(
        descriptor,
        read_u32(points.wrapping_add(stride)) as usize,
        0,
    );
    if first == 0 {
        first = walk_state_one(descriptor, descriptor_view.first_root() as usize, 0);
    }
    let mut second = walk_state_one(
        descriptor,
        read_u32(points.wrapping_add(stride).wrapping_add(4)) as usize,
        4,
    );
    if second == 0 {
        second = walk_state_one(descriptor, descriptor_view.second_root() as usize, 4);
    }

    let mut from_first = [
        Obj8029eec0Node::at(first).position() - points_view.position(),
        Obj8029eec0Node::at(first).unk_b0() - points_view.unk_b0(),
        Obj8029eec0Node::at(first).unk_b4() - points_view.unk_b4(),
    ];
    vector_normalize3(
        &mut from_first,
        read_f32(VEC_EPSILON_5C_SDA),
        [0.0; 3],
    );

    let mut from_second = [
        Obj8029eec0Node::at(second).position() - points_view.position(),
        Obj8029eec0Node::at(second).unk_b0() - points_view.unk_b0(),
        Obj8029eec0Node::at(second).unk_b4() - points_view.unk_b4(),
    ];
    vector_normalize3(
        &mut from_second,
        read_f32(VEC_EPSILON_5C_SDA),
        [0.0; 3],
    );

    let mut direction = [
        from_first[0] - from_second[0],
        from_first[1] - from_second[1],
        from_first[2] - from_second[2],
    ];
    vector_normalize3(
        &mut direction,
        read_f32(VEC_EPSILON_5C_SDA),
        [
            owner_view.fallback_dir(),
            owner_view.unk_9c(),
            owner_view.unk_a0(),
        ],
    );
    out_view.set_x(direction[0]);
    out_view.set_y(direction[1]);
    out_view.set_z(direction[2]);
}

// ---------------------------------------------------------------------------
// 0x8027DEC0 - entry state update and per-record dispatch
// ---------------------------------------------------------------------------

/// Runs the `+0x101`/`+0x102`/`+0x109` entry states and then dispatches every
/// record of the `+0xB58` array through `0x8027E080`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8027DEC0`.
/// - Address: `0x8027DEC0`, extent `436` bytes, ending at the `bclr 20,0` at
///   `0x8027E074`; two zero words precede `0x8027E080`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `work/phase15/v2/v16.tsv` (slice r22 leftover).
/// - Observed: `+0x101` and the `+0x104`/`+0x105` pair gate a virtual call
///   through `[this]+0x10`; `+0x102` walks `+0x80C` records at `+0xB58` stride
///   `0x38` and calls the same slot when a record's first byte is set and its
///   `+0x04` word is zero. `+0x109` with `+0x174 == 0` reads `+0x808`, calls the
///   vtable `+8` slot, walks the returned list looking for the `0x8042AC20`
///   marker, and on a hit checks the `0x801CEF60` state-bit gate.
///   A missing source, missing marker or clear state bit clears
///   `+0x109` and calls `0x8027ED20`. `+0x106` is then cleared, and the
///   `+0x80C` count drives `0x8027E080(this, +0xB58 + i*0x38)`.
///
/// # Arguments
/// * `this` - entry object (`r3`/`r31`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live entry; the `+0x808` object's vtable `+8` slot must
/// return a null-terminated list, and every `+0xB58` record reachable for the
/// `+0x80C` count must be readable at `+0` and `+0x04`.
///
/// # Confidence
/// medium - every byte gate, loop bound, vtable slot and call target is
/// literal; the record and list roles are inferred from the offsets.
pub unsafe fn update_entry_states_8027dec0(this: usize) {
    let obj8027dec0 = Obj8027dec0::at(this);
    if obj8027dec0.unk_101() == 0 {
        return;
    }

    if obj8027dec0.unk_104() != 0 && obj8027dec0.unk_105() == 0 {
        let vtable = obj8027dec0.unk_0() as usize;
        platform::call1(read_u32(vtable + 0x10) as usize, this as u32);
        return;
    }

    if obj8027dec0.unk_102() != 0 {
        let mut remaining = obj8027dec0.entry_count() as i32;
        let mut record = this + 0xb58;
        while remaining > 0 {
            if Obj8027dec0Record::at(record).unk_0() != 0 && Obj8027dec0Record::at(record).unk_4() == 0 {
                let vtable = obj8027dec0.unk_0() as usize;
                platform::call1(read_u32(vtable + 0x10) as usize, this as u32);
                return;
            }
            record += 0x38;
            remaining -= 1;
        }
    }

    if obj8027dec0.unk_109() != 0 && obj8027dec0.unk_174() == 0 {
        let mut source = obj8027dec0.source() as usize;
        if source != 0 {
            let vtable = read_u32(source) as usize;
            let mut node =
                platform::call1(read_u32(vtable + 0x08) as usize, source as u32) as usize;
            let mut found = false;
            while node != 0 {
                if node == SDA1_LIST_MARKER {
                    found = true;
                    break;
                }
                node = read_u32(node) as usize;
            }
            if !found {
                source = 0;
            }
        }
        if source == 0 || !dvd_state_bit_gate() {
            obj8027dec0.set_unk_109(0);
            platform::call1(0x8027_ED20, this as u32);
        }
    }

    if obj8027dec0.unk_106() != 0 {
        obj8027dec0.set_unk_106(0);
    }

    let mut index = 0i32;
    loop {
        let count = obj8027dec0.entry_count() as i32;
        if index >= count {
            break;
        }
        let record = this + 0xb58 + index as usize * 0x38;
        platform::call2(0x8027_E080, this as u32, record as u32);
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x8027E3B0 - record gate, marker acceptance and timed re-dispatch
// ---------------------------------------------------------------------------

/// Gates on the `+0xB58` record, accepts the `+0x808` vtable list, then runs
/// `0x8027E6A0`/`0x8027EAF0` until `+0x138` reaches the `0x802819D0` quotient.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8027E3B0`.
/// - Address: `0x8027E3B0`, extent `464` bytes, ending at the `bclr 20,0` at
///   `0x8027E580`; three zero words precede `0x8027E590`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `work/phase15/v2/v16.tsv` (slice r22 leftover).
/// - Observed: `+0x102` and `+0xB58` must be set, `+0xB5C` must be non-null,
///   and the record's `+0x0C` word must lead to a node whose `+0x38` halfword
///   is `1`. `+0x808` is then walked through the vtable `+8` list to the
///   `0x8042AC20` marker and, when the `0x801CEF60` state-bit gate accepts it,
///   `+0x109` is set to `1` and `0x8027ED20` runs. `+0x10D`, `+0x10A` and
///   `+0x109` are early outs; otherwise the loop compares `+0x138` with
///   `0x802819D0(+0xB5C) / *(this+0xE8)` (`divwu`). While they differ, with
///   `+0x109 == 0` and `+0x174 != 0`, `+0x148 >= *(+0x124) - 2` sets `+0x106`
///   and `+0x109`, calls `0x8027ED20` and returns; the other arm calls
///   `0x8027E6A0` and `0x8027EAF0`.
///
/// # Arguments
/// * `this` - entry object (`r3`/`r30`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live entry; `+0xB5C` readable at `+0x0C`; the `+0x808`
/// vtable `+8` list null-terminated; `+0xE8` should be non-zero (`divwu` by
/// zero is modelled as `0`, as the emulator does).
///
/// # Confidence
/// medium - the gates, division, quotient loop and both call arms are literal;
/// the record roles and the `+0x38` halfword meaning are inferred.
pub unsafe fn redispatch_until_quotient_8027e3b0(this: usize) {
    let obj8027dec0 = Obj8027dec0::at(this);
    if obj8027dec0.unk_102() == 0 || obj8027dec0.entries() == 0 {
        return;
    }
    let holder = obj8027dec0.unk_b5c() as usize;
    let holder_view = Obj8027e3b0Holder::at(holder);
    if holder == 0 {
        return;
    }

    let link = holder_view.link() as usize;
    let mut record_ok = false;
    if link != 0 {
        let node = read_u32(link) as usize;
        if node != 0 && Obj8027e3b0Node::at(node).unk_38() == 1 {
            record_ok = true;
        }
    }
    if !record_ok {
        return;
    }

    let mut source = obj8027dec0.source() as usize;
    if source != 0 {
        let vtable = read_u32(source) as usize;
        let mut node =
            platform::call1(read_u32(vtable + 0x08) as usize, source as u32) as usize;
        let mut found = false;
        while node != 0 {
            if node == SDA1_LIST_MARKER {
                found = true;
                break;
            }
            node = Obj8027e3b0Node::at(node).unk_0() as usize;
        }
        if !found {
            source = 0;
        }
    }
    if source != 0 && dvd_state_bit_gate() {
        obj8027dec0.set_unk_109(1);
        platform::call1(0x8027_ED20, this as u32);
    }

    if obj8027dec0.unk_10d() != 0
        || obj8027dec0.unk_10a() != 0
        || obj8027dec0.unk_109() != 0
    {
        return;
    }

    let quotient = platform::call1(0x8028_19D0, holder as u32)
        .checked_div(obj8027dec0.unk_e8())
        .unwrap_or(0);

    loop {
        if obj8027dec0.unk_138() == quotient {
            return;
        }
        if obj8027dec0.unk_109() == 0 && obj8027dec0.unk_174() != 0 {
            let limit = obj8027dec0.unk_124().wrapping_sub(2) as i32;
            if (obj8027dec0.unk_148() as i32) >= limit {
                obj8027dec0.set_unk_106(1);
                obj8027dec0.set_unk_109(1);
                platform::call1(0x8027_ED20, this as u32);
                return;
            }
        }
        platform::call1(0x8027_E6A0, this as u32);
        platform::call1(0x8027_EAF0, this as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x80284C80 - unlock/teardown dispatcher for the `+0xCC`/`+0xCD`/`+0x114` state
// ---------------------------------------------------------------------------

/// Takes the `+0x354` manager mutex and dispatches the `+0xCC`/`+0xCD`/
/// `+0xCE`/`+0xCF` teardown states.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80284C80`.
/// - Address: `0x80284C80`, extent `680` bytes, ending at the `bclr 20,0` at
///   `0x80284F28`; one zero word precedes `0x80284F30`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `work/phase15/v2/v16.tsv` (slice r22 leftover).
/// - Observed: `0x8027B5F0()+0x354` is locked through `0x801B2E60`. A clear
///   `+0xCC` or `+0xCD` unlocks and returns; `+0xCE` set, or `+0xCF` set with
///   `+0x114` non-null, calls `0x802850F0` and unlocks. `+0xCF` clear calls
///   `0x80284F30(this, +0xE0, +0xE4)`; a non-zero result follows the same
///   `0x802850F0` path, otherwise the teardown runs. The teardown locks again,
///   unlinks `+0xCD` through `0x8027BA90(manager, this+0xC0)`, unlinks `+0xCC`
///   through `0x80268D80(0x80268C60(), this+0xB4)`, locks a third time, calls
///   `0x802850F0` and `0x802686A0`/`0x80268C40` when `+0x114` is live, clears
///   `+0x114`, and releases the three nested mutexes.
///
/// # Arguments
/// * `this` - entry object (`r3`/`r31`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live entry; `+0x114`, when non-null, readable at `+0x36`;
/// the manager accessor must return an object whose `+0x354` mutex is live.
///
/// # Confidence
/// medium - the mutex sequence, all four byte gates, the two registration
/// unlinks and every call target are literal; the object roles are inferred.
pub unsafe fn teardown_entry_states_80284c80(this: usize) {
    /// One `lock(*(0x8027B5F0) + 0x354)`.
    unsafe fn lock_manager() {
        let manager = call0_u32(FN_8027B5F0_MANAGER);
        platform::call1(FN_801B2E60_LOCK, manager.wrapping_add(0x354));
    }

    /// One `unlock(*(0x8027B5F0) + 0x354)`.
    unsafe fn unlock_manager() {
        let manager = call0_u32(FN_8027B5F0_MANAGER);
        platform::call1(FN_801B2F40_UNLOCK, manager.wrapping_add(0x354));
    }

    /// `0x802850F0(this)` then release the entry mutex (0x80284F00).
    unsafe fn finish(entry: usize) {
        platform::call1(0x8028_50F0, entry as u32);
        unlock_manager();
    }

    /// The shared teardown (0x80284D00..0x80284DEC and 0x80284E10..0x80284EFC).
    unsafe fn teardown(entry: usize) {
        let entry_view = Obj80284a40::at(entry);
        lock_manager();

        if entry_view.unk_cd() != 0 {
            let object = if entry != 0 { entry + 0xc0 } else { entry };
            let manager = call0_u32(FN_8027B5F0_MANAGER);
            platform::call2(0x8027_BA90, manager, object as u32);
            entry_view.set_unk_cd(0);
        }

        if entry_view.unk_cc() != 0 {
            let object = if entry != 0 { entry + 0xb4 } else { entry };
            let owner = call0_u32(0x8026_8C60);
            platform::call2(0x8026_8D80, owner, object as u32);
            entry_view.set_unk_cc(0);
        }

        lock_manager();

        let object = entry_view.child() as usize;
        if object != 0 && Obj80284a40Child::at(object).opt_in() != 0 {
            platform::call1(0x8028_50F0, entry as u32);
            platform::call1(0x8026_86A0, entry_view.child());
        }
        let object = entry_view.child() as usize;
        if object != 0 {
            platform::call1(0x8026_8C40, object as u32);
        }
        entry_view.set_child(0);

        unlock_manager();
        unlock_manager();
        unlock_manager();
    }

    lock_manager();

    if Obj80284a40::at(this as usize).unk_cc() == 0 {
        unlock_manager();
        return;
    }
    if Obj80284a40::at(this as usize).unk_cd() == 0 {
        unlock_manager();
        return;
    }
    if Obj80284a40::at(this as usize).unk_ce() != 0 {
        finish(this);
        return;
    }

    let state = Obj80284a40::at(this as usize).unk_cf();
    if state != 0 && Obj80284a40::at(this as usize).unk_114() == 0 {
        teardown(this);
        return;
    }
    if state != 0 {
        finish(this);
        return;
    }

    if platform::call3(
        0x8028_4F30,
        this as u32,
        Obj80284a40::at(this as usize).unk_e0(),
        Obj80284a40::at(this as usize).unk_e4(),
    ) != 0
    {
        finish(this);
        return;
    }
    teardown(this);
}

// ---------------------------------------------------------------------------
// 0x802D41E4 - empty leaf after a tail branch (unreferenced `.text` start)
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802D41E4`.
/// - Address: `0x802D41E4`, extent `4` bytes, the single word `blr` at
///   `0x802D41E4`; the preceding word is the unconditional tail branch
///   `b 0x802783C0` at `0x802D41E0`, and eight zero bytes precede the next
///   function's prologue at `0x802D41F0`.
/// - Table: none - no data word names this address; it is an unreferenced
///   `.text` start from `scan-text.mjs` slice `v17`.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register. The body before it is the 20-byte leaf
///   `0x802D41D0..0x802D41E4` (`lbz r0,4(r3)` / `cmplwi` / `beqlr` /
///   `lwz r3,0x4C4(r3)` / `b 0x802783C0`), so this word cannot be that body's
///   fall-through return; no branch or data word targets it.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the 4-byte body is exactly one `blr` after a tail branch; it may be
/// an empty slot at the end of the preceding leaf's 16-byte line rather than a
/// called function, and neither the listing nor any data word distinguishes
/// the two.
pub unsafe fn noop_802d41e4() {}

// ===========================================================================
// Lane P95 (deferred slice `work/phase15/deferred/d06.tsv`) - 0x8026FA40
// ===========================================================================
//
// A 220-byte constructor helper for the object in `r4`, gated by the owner's
// `+0x1D8` byte and a `0x178` size. Extent walked to its own `bclr 20,0`;
// the preceding word is zero.

// ---------------------------------------------------------------------------
// 0x8026FA40 - initialise the `0x8035EF08` object when the owner allows it
// ---------------------------------------------------------------------------

/// Builds the `0x8035EF08` object in `arg4` from `arg6..arg8`, runs the
/// `+0x04` follow-up, and returns the object (or `0`) as the original does.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026FA40`.
/// - Address: `0x8026FA40`, extent 220 bytes, ending at the `bclr 20,0` at
///   `0x8026FB18`.
/// - Table: none - no data word names the address; `work/phase15/deferred/d06.tsv`
///   lists it as a deferred start, and the preceding word is zero.
/// - Observed: `[this+0x1D8] == 0` returns `0`; `arg5 < 0x178` (unsigned)
///   returns `0`; when `arg4 != 0` the body calls
///   `0x8022A9F0(arg4, arg6, 1)`, stores vtable `0x8035EF08` at `[arg4]`,
///   `arg7` at `arg4+0x170` and `arg8` at `arg4+0x174`, then calls
///   `0x8022B150(arg4, arg7, 0)` when `u8[arg4+4] != 0`; finally
///   `u8[arg4+4] == 0` invokes virtual slot `+0x0C` with `(arg4, -1)` and
///   returns `0`, otherwise it returns `arg4`.
///
/// # Arguments
/// * `this` - owner object whose `+0x1D8` gates the build (r3).
/// * `object` - destination object (r4).
/// * `size` - requested size, must be at least `0x178` (r5).
/// * `arg6` - first word passed to `0x8022A9F0` (r6).
/// * `arg7` - stored at `object+0x170`, also passed to `0x8022B150` (r7).
/// * `arg8` - stored at `object+0x174` (r8).
///
/// # Returns
/// `object` on the non-zero `+0x04` path, otherwise `0`.
///
/// # Confidence
/// high - the two guards, vtable constant, both field stores and all three
/// calls are literal.
pub unsafe fn construct_child_object_8026fa40(
    this: u32,
    object: u32,
    size: u32,
    arg6: u32,
    arg7: u32,
    arg8: u32,
) -> u32 {
    let obj8026f980 = Obj8026f980::at(this as usize);
    let object_view = Obj8026f980Child::at(object as usize);
    if obj8026f980.enabled() == 0 {
        return 0;
    }
    if size < 0x178 {
        return 0;
    }
    if object != 0 {
        platform::call3(0x8022_A9F0, object, arg6, 1);
        object_view.set_vtable_ptr(0x8034_EF08);
        object_view.set_range_min(arg7);
        object_view.set_range_size(arg8);
        if object_view.unk_4() != 0 {
            platform::call3(0x8022_B150, object, arg7, 0);
        }
    }
    if object_view.unk_4() == 0 {
        let vtable = object_view.vtable_ptr();
        let method = read_u32(vtable as usize + 0x0C);
        platform::call2(method as usize, object, 0xFFFF_FFFF);
        0
    } else {
        object
    }
}

// ===========================================================================
// Lane P100 (refreshed slice `work/phase15/w2/w04.tsv`) - 0x802ADB50,
// 0x802BB2A0 and 0x802BB660
// ===========================================================================
//
// These three starts carry `stwu r1` and are preceded by zero words. Their
// extents were walked to the body's own `bclr 20,0`
// (`work/phase15/laneP100-disasm/extent.mjs`); listings are next to it.

// ---------------------------------------------------------------------------
// 0x802ADB50 - append one 28-byte record and refresh the manager selection
// ---------------------------------------------------------------------------

/// Appends a 28-byte record to the manager's array, stamps its byte tag, and
/// reselects the `+0x4C`/`+0x50` pair when the manager is at slot 1.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802ADB50`.
/// - Address: `0x802ADB50`, extent 436 bytes, ending at the `bclr 20,0` at
///   `0x802ADD00`.
/// - Table: slot `27` of `0x8034F8C0` (word at `0x8034F92C`), role unknown.
/// - Observed: `r5 = [this+0x28]`; the body returns when
///   `([r5+0x3C] >> 28) & 0xF` is at least either nibble of `[r5+0x38]`
///   (`(>>28) & 0xF` and `(>>20) & 0xF`); otherwise it calls
///   `0x802B3620(manager, slot+1)`, `0x802B3300(manager)`, copies the source
///   28-byte record (`+0x00` word, `+0x04` word, `+0x08`/`+0x0A` halves,
///   `+0x0C`/`+0x10` floats, `+0x14`/`+0x16` halves, `+0x18` word) to
///   `base + slot*28`, calls `0x802B36B0(manager, slot)`, writes the four
///   bytes `01 04 3C 00` through `0x802B3330(manager) + slot*4`, and calls
///   `0x802B6950(this+0xE8, slot)`. When both `[this+0x4C]` and
///   `[this+0x50]` are exactly `0.0f` and the slot is 1, it fills `r1+0x10`
///   through `0x802B4AE0(stack, manager, 0)` and stores the two floats at
///   `+0x4C`/`+0x50`.
///
/// # Arguments
/// * `this` - owner whose manager pointer is at `+0x28` and float pair at
///   `+0x4C`/`+0x50` (r3).
/// * `record` - source 28-byte record (r4).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must have a live manager at `+0x28`; `record` must be readable for
/// 28 bytes. The manager's `+0x38`/`+0x3C` fields gate and index the append.
///
/// # Confidence
/// medium - every guard, call, copy and store is literal; the manager's packed
/// nibbles and the meaning of the two floats are inferred from their use.
pub unsafe fn append_manager_record_802adb50(this: u32, record: u32) {
    let obj802adb50 = Obj802adb50::at(this as usize);
    let record_view = Obj802adb50Entry::at(record as usize);
    let manager = obj802adb50.unk_28();
    let slot = (Obj802adb50Manager::at(manager as usize).unk_3c() >> 28) & 0x0F;
    let first = (Obj802adb50Manager::at(manager as usize).unk_38() >> 28) & 0x0F;
    if slot >= first {
        return;
    }
    let second = (Obj802adb50Manager::at(manager as usize).unk_38() >> 20) & 0x0F;
    if slot >= second {
        return;
    }

    platform::call2(0x802B_3620, manager, (slot + 1) & 0xFF);
    let manager = obj802adb50.unk_28();
    let base = platform::call1(0x802B_3300, manager);
    let dst = base.wrapping_add(slot.wrapping_mul(28));
    let dst_view = Obj802adb50Entry::at(dst as usize);
    let field_0 = record_view.unk_0();
    let field_4 = record_view.unk_4();
    let field_8 = record_view.unk_8();
    let field_a = record_view.unk_a();
    dst_view.set_unk_0(field_0);
    let field_c = record_view.unk_c();
    dst_view.set_unk_4(field_4);
    let field_10 = record_view.unk_10();
    dst_view.set_unk_8(field_8);
    let field_14 = record_view.unk_14();
    dst_view.set_unk_a(field_a);
    let field_16 = record_view.unk_16();
    dst_view.set_unk_c(field_c);
    let field_18 = record_view.unk_18();
    dst_view.set_unk_10(field_10);
    dst_view.set_unk_14(field_14);
    dst_view.set_unk_16(field_16);
    dst_view.set_unk_18(field_18);

    let manager_for_tag = obj802adb50.unk_28();
    let manager_for_tag_view = Obj802adb50Manager::at(manager_for_tag as usize);
    let tag_slot = (manager_for_tag_view.unk_3c() >> 28) & 0x0F;
    platform::call2(0x802B_36B0, manager_for_tag, tag_slot);

    let manager_for_bytes = obj802adb50.unk_28();
    let bytes = platform::call1(0x802B_3330, manager_for_bytes);
    let tag = bytes.wrapping_add(slot.wrapping_mul(4));
    let tag_view = Obj802adb50Tag::at(tag as usize);
    tag_view.set_unk_0(1);
    tag_view.set_unk_1(4);
    tag_view.set_unk_2(0x3C);
    tag_view.set_unk_3(0);

    let manager_for_mark = obj802adb50.unk_28();
    let manager_for_mark_view = Obj802adb50Manager::at(manager_for_mark as usize);
    let mark_slot = (manager_for_mark_view.unk_3c() >> 28) & 0x0F;
    platform::call2(0x802B_6950, this.wrapping_add(0xE8), mark_slot);

    if obj802adb50.unk_4c() == 0.0 && obj802adb50.unk_50() == 0.0 {
        let manager_for_pair = obj802adb50.unk_28();
        if Obj802adb50Manager::at(manager_for_pair as usize).unk_3c() >> 28 != 1 {
            return;
        }
        let pair = GuestLocal::at_frame_unwritten(0x10, [0.0f32; 2]);
        platform::call3(0x802B_4AE0, pair.as_ptr() as u32, manager_for_pair, 0);
        obj802adb50.set_unk_4c(pair[0]);
        obj802adb50.set_unk_50(pair[1]);
    }
}

// ---------------------------------------------------------------------------
// 0x802BB2A0 - build the projection matrix and emit four GX corner quads
// ---------------------------------------------------------------------------

/// Builds the projected rectangle from `+0x14..+0x20`, sets the GX state block,
/// and emits its four corners to the FIFO.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BB2A0`.
/// - Address: `0x802BB2A0`, extent 668 bytes, ending at the `bclr 20,0` at
///   `0x802BB538`.
/// - Table: slot `5` of `0x8034FEE0` (word at `0x8034FEF4`), role unknown.
/// - Observed: `byte[this+0x13] == 0` returns; `0x801C1350(r1+0x40, f1..f6)`
///   with `(+0x18, +0x20, +0x14, +0x1C, 0.0, 1.0)`, `0x801C9840(stack, 1)`;
///   a second `0x801C9C10` projection using the four side differences; four
///   `0x802DCC4C` float-to-integer conversions feed
///   `0x801C9C60(one, three)`. Then `0x801C04D0`, `0x801C9940`,
///   `0x801C9A60`, `0x801C4070`, `0x801C47C0`, `0x801C37C0(9,1)`,
///   `0x801C40B0(0,9,1,4,0)`, `0x801C6AC0(1)`, `0x801C69E0(4,r1+8)` with
///   `[this+0x10]`, `0x801C6AF0(4,0,0,0,0,0,2)`, `0x801C4A20(0)`,
///   `0x801C8110(0)`, `0x801C81F0(0)`, `0x801C88F0(1)`,
///   `0x801C8250(0,4)`, `0x801C8790(0,255,255,4)`, `0x801C8DC0` with
///   `(0,1,0,15)` for a `0xFF` byte and `(1,4,5,15)` otherwise,
///   `0x801C8E10(1)`, `0x801C8E40(1)`, `0x801C8E70(0,0,0)`,
///   `0x801C5860(2)` and `0x801C5570(128,0,4)`. The final four corners write
///   `(+0x14,+0x18,0)`, `(+0x1C,+0x18,0)`, `(+0x1C,+0x20,0)` and
///   `(+0x14,+0x20,0)` as three `stfs` words each to `0xCC008000`; the SDA2
///   singles are `0.0` and `1.0`.
///
/// # Arguments
/// * `this` - render object with corner coordinates at `+0x14..+0x20` and
///   the `+0x13` mode byte (r3).
///
/// # Returns
/// Nothing. As in the original, the last `lis` leaves `r3` at the FIFO; callers
/// ignore it.
///
/// # Safety
/// The GX FIFO must be active and `this` readable through `+0x20`.
///
/// # Confidence
/// medium - every call, float and FIFO store is literal; the GX state names
/// and the quad's visual role are not settled.
pub unsafe fn emit_quad_corners_802bb2a0(this: u32) {
    let obj802bb2a0 = Obj802bb2a0::at(this as usize);
    if obj802bb2a0.unk_13() == 0 {
        return;
    }

    let matrix = GuestLocal::at_frame(0x40, [0u8; 0x40]);
    let build = platform::guest_fn!(0x801C_1350, fn(u32, f32, f32, f32, f32, f32, f32));
    build(
        matrix.as_ptr() as u32,
        obj802bb2a0.unk_18(),
        obj802bb2a0.unk_20(),
        obj802bb2a0.unk_14(),
        obj802bb2a0.unk_1c(),
        0.0,
        1.0,
    );
    let projected = platform::call2(0x801C_9840, matrix.as_ptr() as u32, 1);

    let project = platform::guest_fn!(0x801C_9C10, fn(u32, f32, f32, f32, f32, f32, f32));
    project(
        projected,
        obj802bb2a0.unk_14(),
        obj802bb2a0.unk_18(),
        obj802bb2a0.unk_1c() - obj802bb2a0.unk_14(),
        obj802bb2a0.unk_20() - obj802bb2a0.unk_18(),
        0.0,
        1.0,
    );

    let convert = platform::guest_fn!(0x802D_CC4C, fn(f32) -> u32);
    let dy = convert(obj802bb2a0.unk_20() - obj802bb2a0.unk_18());
    let dz = convert(obj802bb2a0.unk_1c() - obj802bb2a0.unk_14());
    let y = convert(obj802bb2a0.unk_18());
    let x = convert(obj802bb2a0.unk_14());
    platform::call4(0x801C_9C60, x, y, dz, dy);

    let identity = GuestLocal::at_frame(0x10, [0u8; 0x40]);
    platform::call1(0x801C_04D0, identity.as_ptr() as u32);
    platform::call2(0x801C_9940, identity.as_ptr() as u32, 0);
    platform::call1(0x801C_9A60, 0);
    platform::call0(0x801C_4070);
    platform::call0(0x801C_47C0);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
    platform::call1(0x801C_6AC0, 1);

    let arg = GuestLocal::at_frame(0x08, [0u32; 1]);
    write_u32(arg.as_ptr() as usize, obj802bb2a0.unk_10());
    platform::call2(0x801C_69E0, 4, arg.as_ptr() as u32);
    platform::call7(0x801C_6AF0, 4, 0, 0, 0, 0, 0, 2);
    platform::call1(0x801C_4A20, 0);
    platform::call1(0x801C_8110, 0);
    platform::call1(0x801C_81F0, 0);
    platform::call1(0x801C_88F0, 1);
    platform::call2(0x801C_8250, 0, 4);
    platform::call4(0x801C_8790, 0, 255, 255, 4);
    if obj802bb2a0.unk_13() == 0xFF {
        platform::call4(0x801C_8DC0, 0, 1, 0, 15);
    } else {
        platform::call4(0x801C_8DC0, 1, 4, 5, 15);
    }
    platform::call1(0x801C_8E10, 1);
    platform::call1(0x801C_8E40, 1);
    platform::call3(0x801C_8E70, 0, 0, 0);
    platform::call1(0x801C_5860, 2);
    platform::call3(0x801C_5570, 128, 0, 4);

    let quad = |x: usize, y: usize| {
        platform::write_f32(0xCC00_8000, Obj802bb2a0::at(this as usize).unk_0_by_1(x));
        platform::write_f32(0xCC00_8000, Obj802bb2a0::at(this as usize).unk_0_by_1(y));
        platform::write_f32(0xCC00_8000, 0.0);
    };
    quad(0x14, 0x18);
    quad(0x1C, 0x18);
    quad(0x1C, 0x20);
    quad(0x14, 0x20);
}

// ---------------------------------------------------------------------------
// 0x802BB660 - periodic input/state pump with a manager wait loop
// ---------------------------------------------------------------------------

/// Pumps the controller/state object, waits for the manager record, and
/// advances the two counters.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BB660`.
/// - Address: `0x802BB660`, extent 412 bytes, ending at the `bclr 20,0` at
///   `0x802BB7F8`; a zero word follows.
/// - Table: slot `0` of `0x8034FF48` (word at `0x8034FF48`), role inferred.
/// - Observed: `0x801C4EA0()`; when bit 1 of `byte[this]` is set call
///   `0x801B5C90(this+0x60)`. Read `record = vcall0([0x8042AE48], 0x14)`;
///   when `byte[record+0xC] == 1` compare `0x801B5FA0() - [this+0x20]` with
///   `[0x8042AE50]` and call `0x801BCCF0` when the elapsed value is greater.
///   Otherwise, when `[this+0x98] == 1` and bit 6 of `byte[this+9]` is set,
///   set the local `r30 = 1`; then loop: read the manager record again, and
///   when `byte[record+0xC] - [this+0xAC] > 1` exit only if the record's
///   `+0x04` word is non-zero or `r30 != 0`; otherwise call
///   `0x801B24C0(this+0x68, this+0x88, 1)`, then repeat
///   `0x801B24C0(..., 0)` until its result is `0`. The tail calls
///   `0x802BB9A0(this)` and clears bit 6 of `byte[this+9]` when `r30 != 0`,
///   else `0x802BAED0(this)`; it calls `0x802BB600(this)` when
///   `[this+0x98] == 1`, increments `+0xAC` and `+0x10`, then calls
///   `0x802BAF70(this)`.
///
/// # Arguments
/// * `this` - state object (r3).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live state object; `[0x8042AE48]` must point at the
/// manager whose slot `+0x14` returns the record used by the wait loop.
///
/// # Confidence
/// medium - the bit tests, counters and wait loop are literal; the manager's
/// record role is inferred from the shared `0x8042AE48` slot.
pub unsafe fn pump_state_and_wait_802bb660(this: u32) {
    let obj802bb660 = Obj802bb660::at(this as usize);
    vcall0(read_u32(0x8042_AE48), 0x14);
    platform::call0(0x801C_4EA0);
    if obj802bb660.unk_0() & 0x02 != 0 {
        platform::call1(0x801B_5C90, this.wrapping_add(0x60));
    }

    let mut waiting = false;
    let manager = read_u32(0x8042_AE48);
    let record = vcall0(manager, 0x14);
    if Obj802bad00Record::at(record as usize).unk_c() == 1 {
        let elapsed = call0_u32(0x801B_5FA0).wrapping_sub(obj802bb660.timestamp());
        if elapsed > read_u32(0x8042_AE50) {
            platform::call0(0x801B_CCF0);
        }
    } else {
        if obj802bb660.unk_98() == 1 && obj802bb660.unk_9() & 0x40 != 0 {
            waiting = true;
        }

        loop {
            let manager = read_u32(0x8042_AE48);
            let record = vcall0(manager, 0x14);
            let remaining = (Obj802bad00Record::at(record as usize).unk_c() as u32)
                .wrapping_sub(obj802bb660.unk_ac());
            if (remaining as i32) > 1 {
                let manager = read_u32(0x8042_AE48);
                let record = vcall0(manager, 0x14);
                if Obj802bad00Record::at(record as usize).unk_4() != 0 || waiting {
                    break;
                }
            }

            platform::call3(
                0x801B_24C0,
                this.wrapping_add(0x68),
                this.wrapping_add(0x88),
                1,
            );
            loop {
                let progress = platform::call3(
                    0x801B_24C0,
                    this.wrapping_add(0x68),
                    this.wrapping_add(0x88),
                    0,
                );
                if progress == 0 {
                    break;
                }
            }
        }
    }

    if waiting {
        platform::call1(0x802B_B9A0, this);
        obj802bb660.set_unk_9(obj802bb660.unk_9() & 0xBF);
        platform::call0(0x801C_4EA0);
    } else {
        platform::call1(0x802B_AED0, this);
    }

    if obj802bb660.unk_98() == 1 {
        platform::call1(0x802B_B600, this);
    }

    let counter = obj802bb660.unk_ac();
    let tick = obj802bb660.tick();
    obj802bb660.set_unk_ac(counter.wrapping_add(1));
    obj802bb660.set_tick(tick.wrapping_add(1));
    platform::call1(0x802B_AF70, this);
}

// ---------------------------------------------------------------------------
// 0x802BCDE0 - read the controller, merge the three trigger masks, and test
// the three contact distances
// ---------------------------------------------------------------------------

/// Reads the pad state, merges three trigger bits into `+0xBAC`, copies the
/// twelve `+0xB4C` floats, and updates the three contact counters.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BCDE0`.
/// - Address: `0x802BCDE0`, extent 1024 bytes, ending at the `bclr 20,0` at
///   `0x802BD1DC`; the next start is `0x802BD1E0`.
/// - Table: slot `10` of `0x8034FFA8` (word at `0x8034FFD0`), also slot `10`
///   of `0x80350038` (word at `0x80350060`), roles unknown.
/// - Observed: `0x801ED3B0([this+4], this+0x18, 0x10, r1+0xC)` stores its
///   result at `+0xB18` (a zero result with count `-1` becomes 1);
///   `0x801E0F40([this+4], r1+8)` then sets or clears bit 0 of
///   `byte[this+0xB1C]` for status `0`/`0xFD` and `-1`. When
///   `[this+0xB18] > 0`, `byte[this+0x74] == 1` refreshes `+0x08` through
///   `0x802BC6F0(this+0x18)` (otherwise zero), `+0x0C` gets
///   `new & !old`, `+0x10` gets `old & !new`, and the three words at
///   `+0x18..+0x20` have bits `16..19` replaced by the three masks. Twelve
///   floats are copied from `+0xB4C..+0xB78` to `+0xB7C..+0xBA8` and
///   `byte[+0xBAC]` is cleared; a three-iteration `bdnz` loop compares
///   `[r1+0x38+4i] - [this+0xBB0+4i]` with `[this+0xBC0]`: when the
///   difference is not less it clears bit `i` and zeroes `[this+0xBB4+4i]`;
///   otherwise it increments that counter and, when it reaches
///   `[this+0xBB0]`, clamps it and sets bit `i`, storing the sample at
///   `+0xBC4+4i`. It then calls
///   `0x802BC9E0(this, this+0xB4C, 1)`. When `byte[this+0xB3C] != 0`, the
///   `+0xB38` bit selected by `byte[this+0xB45]` chooses `0x802BC900` or
///   `0x802BC910(this)`, `+0xB45` decrements (from `+0xB44` when it is zero),
///   and `+0xB40` decrements; at `<= 0` it calls `0x802BC910(this)` and
///   clears `+0xB3C`. `[this+0xB48]` (when non-zero) is passed to
///   `0x802BDE60`. The contact gate compares the squared offsets from
///   `+0xB20/+0xB24/+0xB28` with 1.0, then `0x802BC8C0(r1+0x10, this)`
///   feeds a second squared test against `2^-23`; on success `+0xB34`
///   increments while below `0x34BC0`, otherwise it is cleared.
///
/// # Arguments
/// * `this` - controller/contact object (r3).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live object through `+0xBD0`; the pad and helper calls
/// write the guest stack slots used here.
///
/// # Confidence
/// medium - every call target, field, mask and counter is literal; the 1.0 and
/// `2^-23` distance thresholds and the three trigger bits are observed, while
/// their gameplay names are not settled.
pub unsafe fn update_pad_state_802bcde0(this: u32) {
    let obj802bcde0 = Obj802bcde0::at(this as usize);
    let count = GuestLocal::at_frame_unwritten(0x0C, [0u32; 1]);
    let pad = platform::call4(
        0x801E_D3B0,
        obj802bcde0.unk_4(),
        this.wrapping_add(0x18),
        0x10,
        count.as_ptr() as u32,
    );
    obj802bcde0.set_pad_status(pad);
    if pad == 0 && read_u32(count.as_ptr() as usize) == 0xFFFF_FFFF {
        obj802bcde0.set_pad_status(1);
    }

    let status = GuestLocal::at_frame_unwritten(0x08, [0u32; 1]);
    let result = platform::call2(0x801E_0F40, obj802bcde0.unk_4(), status.as_ptr() as u32);
    if result == 0 {
        if read_u32(status.as_ptr() as usize) == 0xFD {
            obj802bcde0.set_unk_b1c(obj802bcde0.unk_b1c() & !0x01);
        } else {
            obj802bcde0.set_unk_b1c(obj802bcde0.unk_b1c() | 0x01);
        }
    } else if result == 0xFFFF_FFFF {
        obj802bcde0.set_unk_b1c(obj802bcde0.unk_b1c() & !0x01);
    }

    if (obj802bcde0.pad_status() as i32) > 0 {
        let old = obj802bcde0.unk_8();
        let new = if obj802bcde0.unk_74() == 1 {
            platform::call1(0x802B_C6F0, this.wrapping_add(0x18))
        } else {
            0
        };
        obj802bcde0.set_unk_8(new);

        let added = new & !old;
        let removed = old & !new;
        obj802bcde0.set_unk_c(added);
        obj802bcde0.set_unk_10(removed);

        let mask = 0x000F_0000u32;
        let a = obj802bcde0.unk_18();
        let b = obj802bcde0.unk_1c();
        let c = obj802bcde0.unk_20();
        obj802bcde0.set_unk_18((a & !mask) | (new & mask));
        obj802bcde0.set_unk_1c((b & !mask) | (added & mask));
        obj802bcde0.set_unk_20((c & !mask) | (removed & mask));
    }

    for i in 0..12usize {
        Obj802bcde0::at(this as usize)
            .set_unk_b7c_by_4(i, Obj802bcde0::at(this as usize).unk_b4c_by_4(i));
    }
    obj802bcde0.set_unk_bac(0);

    let samples = [
        obj802bcde0.unk_24(),
        obj802bcde0.unk_28(),
        obj802bcde0.unk_2c(),
    ];
    let threshold = obj802bcde0.unk_bc0();
    for (i, sample) in samples.iter().enumerate() {
        let current = platform::read_f32(this as usize + 0xB20 + i * 4);
        let diff = *sample - current;
        if !(diff < threshold) {
            let bit = 1u8 << i;
            obj802bcde0.set_unk_bac(obj802bcde0.unk_bac() & !bit);
            Obj802bcde0::at(this as usize).set_unk_bb4_by_4(i, 0);
        } else {
            let counter = Obj802bcde0::at(this as usize).unk_bb4_by_4(i);
            let limit = obj802bcde0.unk_bb0();
            let next = counter.wrapping_add(1);
            Obj802bcde0::at(this as usize).set_unk_bb4_by_4(i, next);
            if (limit as i32) <= (next as i32) {
                Obj802bcde0::at(this as usize).set_unk_bb4_by_4(i, limit);
                let bit = 1u8 << i;
                obj802bcde0.set_unk_bac(obj802bcde0.unk_bac() | bit);
                Obj802bcde0::at(this as usize).set_unk_bc4_by_4(i, *sample);
            }
        }
    }

    platform::call3(0x802B_C9E0, this, this.wrapping_add(0xB4C), 1);

    if obj802bcde0.unk_b3c() != 0 {
        let shift = obj802bcde0.unk_b45() as u32;
        let bit = 1u32.checked_shl(shift & 63).unwrap_or(0);
        if obj802bcde0.unk_b38() & bit != 0 {
            platform::call1(0x802B_C900, this);
        } else {
            platform::call1(0x802B_C910, this);
        }

        let state = obj802bcde0.unk_b45();
        let decrement = if state == 0 {
            obj802bcde0.unk_b44().wrapping_sub(1)
        } else {
            state.wrapping_sub(1)
        };
        obj802bcde0.set_unk_b45(decrement);

        let timer = obj802bcde0.unk_b40().wrapping_sub(1);
        obj802bcde0.set_unk_b40(timer);
        if timer == 0 {
            platform::call1(0x802B_C910, this);
            obj802bcde0.set_unk_b3c(0);
        }
    }

    let callback = obj802bcde0.unk_b48();
    if callback != 0 {
        platform::call1(0x802B_DE60, callback);
    }

    let mut contact = obj802bcde0.unk_18() == 0;
    if contact {
        let sample_x = obj802bcde0.unk_24();
        let sample_y = obj802bcde0.unk_28();
        let sample_z = obj802bcde0.unk_2c();
        let dx = obj802bcde0.unk_b20() - sample_x;
        let dy = obj802bcde0.unk_b24() - sample_y;
        let dz = obj802bcde0.unk_b28() - sample_z;
        let distance = dz * dz + (dx * dx + dy * dy);
        contact = !(distance > 0.01);
    }

    if contact {
        let pair = GuestLocal::at_frame_unwritten(0x10, [0.0f32; 2]);
        platform::call2(0x802B_C8C0, pair.as_ptr() as u32, this);
        let dx = obj802bcde0.unk_b2c() - pair[0];
        let dy = obj802bcde0.unk_b30() - pair[1];
        contact = !(dy * dy + dx * dx > 0.05);
    }

    if contact {
        let value = obj802bcde0.unk_b34();
        if value < 0x0003_4BC0 {
            obj802bcde0.set_unk_b34(value.wrapping_add(1));
        }
    } else {
        obj802bcde0.set_unk_b34(0);
    }
}

// ---------------------------------------------------------------------------
// 0x802BA9F0 - non-returning secondary-vtable update pump
// ---------------------------------------------------------------------------

/// Runs the object's secondary-vtable update sequence in an endless loop.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802BA9F0`.
/// - Address: `0x802BA9F0`, extent 572 bytes, ending at the unconditional
///   `b 0x802BAA0C` at `0x802BAC28`; the next start is `0x802BAC30`.
/// - Table: slot `11` of `0x8031B0D4` (word at `0x8031B100`), also slot `4`
///   of `0x8034FEA4` (word at `0x8034FEB4`), roles unknown.
/// - Observed: `stwu r1,-0x10`; `r31 = [0x8042AE70]` (`r13-0x4810`); the loop
///   starts at `0x802BAA0C` and invokes, in order, `this +0x10` (then the
///   result's `+0x04` vtable word slot `+0x08`), `this +0x24`, `this +0x18`
///   (then its `[r3]` slot `+0x08`), the `[r31+0x10]` vtable slot `+0x08`
///   with `r3 = r31`, `this +0x10` (result `+0x04` slot `+0x0C`), `this
///   +0x18` (result slot `+0x10`), `this +0x1C` (result slot `+0x0C`), `this
///   +0x18` (result slot `+0x20`), `this +0x18` (result slot `+0x14`), `this
///   +0x10` (result `+0x04` slot `+0x10`), `this +0x1C` (result slot
///   `+0x08`), `[r31+0x10]` slot `+0x0C`, `this +0x20`; when that result is
///   non-zero it repeats `this +0x20` and calls the result's slot `+0x0C`;
///   then `this +0x10` (result `+0x04` slot `+0x14`), `this +0x28`, `this
///   +0x18` (result slot `+0x0C`), and branches back to `0x802BAA0C`.
///
/// # Arguments
/// * `this` - update object (r3); r31 is the global manager at `0x8042AE70`.
///
/// # Returns
/// Never; the original has no epilogue and the loop's backward branch is the
/// extent terminator.
///
/// # Safety
/// `this` and `[0x8042AE70]` must expose the secondary vtable words used here;
/// the method calls are expected not to return out of the loop.
///
/// # Confidence
/// medium - the call order, receivers and vtable slots are literal; the
/// sequence's purpose and whether any callee blocks are not settled.
pub unsafe fn pump_secondary_vtables_802ba9f0(this: u32) -> ! {
    let manager = read_u32(0x8042_AE70);
    loop {
        let first = vcall0(this, 0x10);
        let _ = vcall_at(first, 0x04, 0x08);
        let _ = vcall0(this, 0x24);
        let third = vcall0(this, 0x18);
        let _ = vcall0(third, 0x08);
        let _ = vcall_at(manager, 0x10, 0x08);
        let sixth = vcall0(this, 0x10);
        let _ = vcall_at(sixth, 0x04, 0x0C);
        let eighth = vcall0(this, 0x18);
        let _ = vcall0(eighth, 0x10);
        let tenth = vcall0(this, 0x1C);
        let _ = vcall0(tenth, 0x0C);
        let twelfth = vcall0(this, 0x18);
        let _ = vcall0(twelfth, 0x20);
        let fourteenth = vcall0(this, 0x18);
        let _ = vcall0(fourteenth, 0x14);
        let sixteenth = vcall0(this, 0x10);
        let _ = vcall_at(sixteenth, 0x04, 0x10);
        let eighteenth = vcall0(this, 0x1C);
        let _ = vcall0(eighteenth, 0x08);
        let _ = vcall_at(manager, 0x10, 0x0C);
        let twenty_first = vcall0(this, 0x20);
        if twenty_first != 0 {
            let twenty_second = vcall0(this, 0x20);
            let _ = vcall0(twenty_second, 0x0C);
        }
        let twenty_fourth = vcall0(this, 0x10);
        let _ = vcall_at(twenty_fourth, 0x04, 0x14);
        let _ = vcall0(this, 0x28);
        let twenty_seventh = vcall0(this, 0x18);
        let _ = vcall0(twenty_seventh, 0x0C);
    }
}

// ===========================================================================
// Lane P99 - data-referenced slice `work/phase15/w2/w03.tsv` - four starts in
// `0x80274F10..0x80282D90`
// ===========================================================================
//
// Each start has the standard `stwu r1` prologue, is preceded by a zero word,
// and is named by a word in one of the `0x8034F0xx` tables. Extents were
// measured with the recursive-descent walker in
// `work/phase15/laneP99-disasm/extent.mjs`; the listings are in the same
// folder.

// ---------------------------------------------------------------------------
// 0x80274F10 - initialise six 1.0/0.0 records and dispatch them through +0x18
// ---------------------------------------------------------------------------

/// Builds six `{1,1,0,0,0,0}` float records in the original's stack frame and
/// hands them (with a flag word) to the object's virtual `+0x18`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80274F10`.
/// - Address: `0x80274F10`, extent 224 bytes, ending at the `bclr 20,0` at
///   `0x80274FEC`; the next start is `0x80274FF0`.
/// - Table: slot `2` of `0x8034F068` (word at `0x8034F070`), role unknown.
/// - Observed: `stwu r1,-0x90`; `r7 = 0x10000008`, cleared to `0x10000000`
///   when bit `0x08` of `[arg3+0x18]` is set; `r1+8` is filled with
///   `{1.0f,1.0f,0.0f,0.0f,0.0f,0.0f}`, a zero word at `+0x20`, three zero
///   words at `+0x24..+0x2C`, another `{1,1,0,0,0,0}` at `+0x30`, and three
///   more `{1,1,0,0,0,0}` records at `+0x48/+0x60/+0x78`; `[r3]`/`[+0x18]`
///   select a virtual method called with `(r3,r4,r5,r6,r7,r1+8)`; the word at
///   `r1+0x28` is returned.
///
/// # Arguments
/// * `this` - object whose virtual `+0x18` is called (r3).
/// * `arg4` - first word forwarded in `r4`.
/// * `arg5` - pointer read at `+0x18`, forwarded in `r5`.
/// * `arg6` - word forwarded in `r6`.
///
/// # Returns
/// The word at `r1+0x28` after the virtual call.
///
/// # Safety
/// `this` must expose a callable vtable `+0x18`; `arg5` must be readable at
/// `+0x18`.
///
/// # Confidence
/// medium - every stack offset, constant and the `+0x18` dispatch are literal;
/// the record/flag roles are inferred from the fill pattern.
pub unsafe fn build_record_block_and_dispatch_80274f10(this: u32, arg4: u32, arg5: u32, arg6: u32) -> u32 {
    let arg5_view = Obj80274f10::at(arg5 as usize);
    let zero = read_f32(crate::boot::entry::SDA2_BASE - 0x45F4);
    let one = read_f32(crate::boot::entry::SDA2_BASE - 0x45F0);

    let buffer = GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let base = buffer.as_mut_ptr() as usize;
    let base_view = Obj80274f10Base::at(base);
    for offset in [0x00usize, 0x04, 0x28, 0x2C] {
        Obj80274f10Base::at(base).set_unk_0_by_1(offset, one);
    }
    for offset in [
        0x08usize, 0x0C, 0x10, 0x14, 0x18, 0x30, 0x34, 0x38, 0x3C,
    ] {
        Obj80274f10Base::at(base).set_unk_0_by_1(offset, zero);
    }
    for offset in [0x1Cusize, 0x20, 0x24] {
        Obj80274f10Base::at(base).set_unk_0_by_1_u32(offset, 0);
    }
    let mut entry = 0x40usize;
    while entry < 0x40 + 3 * 0x18 {
        Obj80274f10Base::at(base).set_unk_0_by_1(entry, one);
        Obj80274f10Base::at(base).set_unk_4_by_1(entry, one);
        Obj80274f10Base::at(base).set_unk_8_by_1(entry, zero);
        Obj80274f10Base::at(base).set_unk_c_by_1(entry, zero);
        Obj80274f10Base::at(base).set_unk_10_by_1(entry, zero);
        Obj80274f10Base::at(base).set_unk_14_by_1(entry, zero);
        entry += 0x18;
    }

    let mut mode = 0x0100_0008u32;
    if arg5_view.unk_18() & 0x08 != 0 {
        mode &= !0x08;
    }
    let vtable = read_u32(this as usize);
    let method = read_u32(vtable as usize + crate::game::vslot::NW4R_SND_SOUND_3D_ENGINE_UPDATE_AMBIENT_PARAM);
    platform::call6(
        method as usize,
        this,
        arg4,
        arg5,
        arg6,
        mode,
        base as u32,
    );
    base_view.unk_20()
}

// ---------------------------------------------------------------------------
// 0x80279F00 - resolve a record through 0x80275790/0x802757F0 and update it
// ---------------------------------------------------------------------------

/// Resolves an index through the sound helpers `0x80275790`/`0x802757F0`,
/// opens it with `0x80278790`/`0x80265470`, and runs the final
/// `0x80278920`/`0x802654F0` update.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80279F00`.
/// - Address: `0x80279F00`, extent 296 bytes, ending at the `bclr 20,0` at
///   `0x8027A024`; the next start is `0x8027A030`.
/// - Table: slot `1` of `0x8034F140` (word at `0x8034F144`), role unknown.
/// - Observed: `[this+4]+0x10` must be non-zero and `0x802756B0(handle)` must
///   return non-zero; `0x80275790(handle,[arg2+0xB0],r1+0x20)` and
///   `0x802757F0(handle,[r1+0x24],r1+8)` must both succeed; `0x80278790`
///   returns a record accepted by `0x80265470(r1+0x10,record)`; a zero
///   `0x80278920` result releases the handle with `0x802654B0(r1+0x10,-1)`,
///   otherwise `[r1+0x1C]` is set and `0x802654F0(r1+0x10,arg6)` returns.
///
/// # Arguments
/// * `this` - manager whose `[+4]` object owns the `+0x10` handle (r3).
/// * `arg2` - record base read at `+0xB0` (r4).
/// * `arg6` - word forwarded to `0x802654F0` (r6); r5 is unused.
///
/// # Returns
/// The `0x802654F0` result, or zero.
///
/// # Safety
/// `this` and `arg2` must be live; the resolver helpers must be callable.
///
/// # Confidence
/// medium - every call, offset and failure return is literal; the roles of the
/// two handle objects are inferred from the helper sequence.
pub unsafe fn resolve_and_update_record_80279f00(this: u32, arg2: u32, _arg5: u32, arg6: u32) -> u32 {
    let obj80279f00 = Obj80279f00::at(this as usize);
    let arg2_view = Obj80279f00Arg2::at(arg2 as usize);
    let inner = obj80279f00.inner();
    let handle = Obj80279f00Inner::at(inner as usize).handle();
    let first = if handle == 0 {
        0
    } else {
        platform::call1(0x8027_56B0, handle)
    };
    if first == 0 {
        return 0;
    }

    let resolved = GuestLocal::at_frame(0x20, [0u32; 2]);
    let resolved_ptr = resolved.as_ptr() as u32;
    let resolved_ptr_view = Obj80279f00ResolvedPtr::at(resolved_ptr as usize);
    let inner = obj80279f00.inner();
    let handle = Obj80279f00Inner::at(inner as usize).handle();
    if platform::call3(
        0x8027_5790,
        handle,
        arg2_view.unk_b0(),
        resolved_ptr,
    ) == 0
    {
        return 0;
    }

    let index = GuestLocal::at_frame(8, [0u32; 2]);
    let index_ptr = index.as_ptr() as u32;
    if platform::call3(
        0x8027_57F0,
        handle,
        resolved_ptr_view.unk_4(),
        index_ptr,
    ) == 0
    {
        return 0;
    }

    let object = obj80279f00.inner();
    let record = platform::call2(0x8027_8790, object, read_u32(index_ptr as usize));
    if record == 0 {
        return 0;
    }

    let cursor = GuestLocal::at_frame(0x10, [0u32; 4]);
    let cursor_ptr = cursor.as_ptr() as u32;
    let cursor_ptr_view = Obj80279f00CursorPtr::at(cursor_ptr as usize);
    platform::call2(0x8026_5470, cursor_ptr, record);

    let object = obj80279f00.inner();
    let value = platform::call2(0x8027_8920, object, read_u32(index_ptr as usize));
    if value == 0 {
        platform::call2(0x8026_54B0, cursor_ptr, 0xFFFF_FFFF);
        return 0;
    }
    cursor_ptr_view.set_unk_c(value);
    let result = platform::call2(0x8026_54F0, cursor_ptr, arg6);
    platform::call2(0x8026_54B0, cursor_ptr, 0xFFFF_FFFF);
    result
}

// ---------------------------------------------------------------------------
// 0x8027A030 - run the 0x80284210/0x802842A0/0x802843C0/0x802844E0 chain
// ---------------------------------------------------------------------------

/// Resolves a handle, then walks the four `0x80284210`/`0x802842A0`/
/// `0x802843C0`/`0x802844E0` builders over `[this+4]`'s handle.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8027A030`.
/// - Address: `0x8027A030`, extent 252 bytes, ending at the `bclr 20,0` at
///   `0x8027A128`; the next start is `0x8027A12C` (zero-filled).
/// - Table: slot `1` of `0x8034F130` (word at `0x8034F134`), role unknown.
/// - Observed: `0x802DCD68` saves r14-r31; `[this+4]+0x10` is checked through
///   `0x802756B0`; `0x80278920([this+4],arg8)` yields the handle; the
///   `r1+8` builder is seeded by `0x80284210(r1+8,arg5)`, then
///   `0x802842A0(r1+8,arg2,arg6)`, `0x802843C0(r1+8,arg3,arg6,arg7)` and
///   `0x802844E0(r1+8,*arg3,arg4,handle)` run in order; any zero result
///   returns zero; `0x802DCDB4` restores the registers.
///
/// # Arguments
/// * `this` - manager whose `[+4]` object owns the handle (r3).
/// * `arg2` - second builder argument (r4).
/// * `arg3` - pointer whose first word feeds the last builder (r5).
/// * `arg4` - fourth builder argument (r6).
/// * `arg5` - seed for `0x80284210` (r7).
/// * `arg6`-`arg8` - forwarded builder arguments (r8-r10).
///
/// # Returns
/// The `0x802844E0` result, or zero on any earlier failure.
///
/// # Safety
/// `this`, `arg3` and the handle must be live; the builders must be callable.
///
/// # Confidence
/// medium - the call order, every offset and the failure returns are literal;
/// the builder object layout is inferred from the chained calls.
pub unsafe fn run_builder_chain_8027a030(
    this: u32,
    arg2: u32,
    arg3: u32,
    arg4: u32,
    arg5: u32,
    arg6: u32,
    arg7: u32,
    arg8: u32,
) -> u32 {
    let obj8027a030 = Obj8027a030::at(this as usize);
    let inner = obj8027a030.inner();
    let handle = Obj80279f00Inner::at(inner as usize).handle();
    let first = if handle == 0 {
        0
    } else {
        platform::call1(0x8027_56B0, handle)
    };
    if first == 0 {
        return 0;
    }

    let inner = obj8027a030.inner();
    let handle = platform::call2(0x8027_8920, inner, arg8);
    if handle == 0 {
        return 0;
    }

    let work = GuestLocal::at_frame(8, [0u32; 14]);
    let work_ptr = work.as_ptr() as u32;
    platform::call2(0x8028_4210, work_ptr, arg5);
    if platform::call3(0x8028_42A0, work_ptr, arg2, arg6) == 0 {
        return 0;
    }
    if platform::call4(0x8028_43C0, work_ptr, arg3, arg6, arg7) == 0 {
        return 0;
    }
    platform::call4(
        0x8028_44E0,
        work_ptr,
        read_u32(arg3 as usize),
        arg4,
        handle,
    )
}

// ---------------------------------------------------------------------------
// 0x80282D90 - two-pass scan of 16-byte records, then a +0x94 callback
// ---------------------------------------------------------------------------

/// Scans the 16-byte records at `+0x64` for a `0x802624A0` hit, optionally
/// walks their `+0x0C` pointers, clears the `+0x9D..+0xA0` flags and runs the
/// `+0x94` callback.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80282D90`.
/// - Address: `0x80282D90`, extent 332 bytes, ending at the `bclr 20,0` at
///   `0x80282ED8`; the next start is `0x80282EDC`.
/// - Table: slot `2` of `0x8034F27C` (word at `0x8034F284`), role unknown.
/// - Observed: `0x802DCD70` saves r14-r31; the first pass walks
///   `[this+0x8C]` 16-byte records, tests `[record+0x0C]` through
///   `0x802624A0(ptr,arg2,arg3)` and stops on the first non-zero result; when
///   found and `[this+0x9E] != 0`, the second pass walks `[this+0x90]` words
///   per record, and for each non-zero `[record+0x0C]` pointer whose first word
///   is non-zero and `+0x38` halfword is `1`, calls `0x801A3130(ptr,0)`; then
///   `+0x9E`, `+0xA0`, `+0x9F` and `+0x9D` are cleared and
///   `[this+0x94](this,1,[this+0x98])` runs when non-zero.
///
/// # Arguments
/// * `this` - record block (r3).
/// * `arg2` - first `0x802624A0` argument (r4).
/// * `arg3` - second `0x802624A0` argument (r5).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be live and expose the `+0x8C`/`+0x90` arrays; every reached
/// `+0x0C` pointer must be readable.
///
/// # Confidence
/// medium - every bound, offset, call and flag store is literal; the record
/// meaning is inferred from the scan shape.
pub unsafe fn scan_records_and_callback_80282d90(this: u32, arg2: u32, arg3: u32) {
    let obj80282d90 = Obj80282d90::at(this as usize);
    let mut found = false;
    let mut index = 0u32;
    while (index as i32) < obj80282d90.count() as i32 {
        let record = this.wrapping_add(index.wrapping_mul(0x10));
        let ptr = Obj80282d90Entry::at(record as usize).unk_c();
        if ptr != 0 && platform::call3(0x8026_24A0, ptr, arg2, arg3) != 0 {
            found = true;
            break;
        }
        index = index.wrapping_add(1);
    }
    if !found {
        return;
    }

    if obj80282d90.unk_9e() != 0 {
        let mut row = 0u32;
        while (row as i32) < obj80282d90.count() as i32 {
            let record = this.wrapping_add(row.wrapping_mul(0x10));
            let mut column = 0u32;
            while (column as i32) < obj80282d90.unk_90() as i32 {
                let ptr = read_u32((record as usize).wrapping_add(column as usize * 4) + 0x0C);
                if ptr != 0 {
                    let value = read_u32(ptr as usize);
                    let value_view = Obj80282d90Value::at(value as usize);
                    if value != 0 && value_view.unk_38() == 1 {
                        platform::call2(0x801A_3130, value, 0);
                    }
                }
                column = column.wrapping_add(1);
            }
            row = row.wrapping_add(1);
        }
        obj80282d90.set_unk_9e(0);
    }

    obj80282d90.set_unk_a0(0);
    obj80282d90.set_unk_9f(0);
    obj80282d90.set_unk_9d(0);
    let callback = obj80282d90.callback();
    if callback != 0 {
        platform::call3(
            callback as usize,
            this,
            1,
            obj80282d90.callback_arg(),
        );
    }
}

// ===========================================================================
// Lane P117 (deferred slice `work/phase15/deferred2/e03.tsv`) - 0x8027CE00
// ===========================================================================

/// Locks the sequence manager, validates the stream gate, and rebuilds the
/// active voice columns from the 0x38-byte entries at `+0xB58`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8027CE00`.
/// - Address: `0x8027CE00`, extent 852 bytes, ending at the `bclr 20,0` at
///   `0x8027D150`; the next start is `0x8027D160`.
/// - Table: none - deferred2 pool entry, no pointer site in the slice.
/// - Observed: `0x802DCD6C` saves r14-r31; `0x8027B5F0` returns the manager
///   singleton and `0x801B2E60`/`0x801B2F40` take/release its `+0x354`
///   mutex; byte `+0x103` gates entry and byte `+0x102` short-circuits to the
///   success exit; `0x8027DDD0(this,[this+0x814])` selects the rebuild path;
///   its zero result frees each `[entry+0x818]` through
///   `0x8027BDB0([this+0x804],slot)`, while the nonzero path runs
///   `0x8027EDE0(this,&0x10,&0xC,&0x8)`, derives the `r29` column scale from
///   `[this+0x11C]*[this+0x134]` under the `[this+0xC0]` mode switch, copies
///   each column's 52-byte record (nine words, seven halfwords, then the
///   `[record]` byte into halfword `+0x26`) into the `r1+0x30` staging
///   records, and calls `0x80281170(this+4,r1+0x18,[r1+0xC])`,
///   `0x80281C00(this+4,1)` and `0x80281370(this+4)`; `0x8027E8A0` runs when
///   `[r1+0x10]` is `[this+0xE0]-2` (argument 1) or `-1` (argument 0), then
///   `0x8027ED20(this)` and byte `+0x102 = 1`; the two exits return 0 and 1.
///
/// # Arguments
/// * `this` - sequence manager element (r3).
///
/// # Returns
/// `1` when the rebuild/short-circuit path succeeds, `0` when a gate fails.
///
/// # Safety
/// `this` must be live; the manager singleton and every `+0x804` slot table
/// must be readable.
///
/// # Confidence
/// medium - every gate, offset, record width and call is literal; the slot
/// roles follow the sequence-manager field names in `audio::seq`.
pub unsafe fn rebuild_column_records_8027ce00(this: u32) -> u32 {
    let base = this as usize;
    let base_view = Obj8027dec0::at(base);
    let mut manager = crate::platform::guest_fn!(0x8027_B5F0usize, fn() -> u32)();
    platform::call1(0x801B_2E60, manager.wrapping_add(0x354));

    if base_view.unk_103() == 0 {
        manager = crate::platform::guest_fn!(0x8027_B5F0usize, fn() -> u32)();
        platform::call1(0x801B_2F40, manager.wrapping_add(0x354));
        return 0;
    }
    if base_view.unk_102() != 0 {
        manager = crate::platform::guest_fn!(0x8027_B5F0usize, fn() -> u32)();
        platform::call1(0x801B_2F40, manager.wrapping_add(0x354));
        return 1;
    }

    let selected = platform::call2(0x8027_DDD0, this, base_view.unk_814());
    if selected == 0 {
        let mut entry = base;
        // observed: `cmp`, not `cmpl`: this count and the two below are signed.
        let mut index = 0i32;
        while index < base_view.unk_810() as i32 {
            let slot = Obj8027dec0Record::at(entry).unk_818();
            if slot != 0 {
                platform::call2(0x8027_BDB0, base_view.unk_804(), slot);
                Obj8027dec0Record::at(entry).set_unk_818(0);
            }
            entry += 0x34;
            index = index.wrapping_add(1);
        }
        manager = crate::platform::guest_fn!(0x8027_B5F0usize, fn() -> u32)();
        platform::call1(0x801B_2F40, manager.wrapping_add(0x354));
        return 0;
    }

    let values = GuestLocal::at_frame(0x08, [0u32; 4]);
    let values_ptr = values.as_mut_ptr() as usize;
    let values_ptr_view = Obj8027ce00ValuesPtr::at(values_ptr);
    let ok = platform::call4(
        0x8027_EDE0,
        this,
        (values_ptr + 0x08) as u32,
        (values_ptr + 0x04) as u32,
        values_ptr as u32,
    );
    if ok == 0 {
        manager = crate::platform::guest_fn!(0x8027_B5F0usize, fn() -> u32)();
        platform::call1(0x801B_2F40, manager.wrapping_add(0x354));
        return 0;
    }

    let mode = base_view.unk_c0();
    let factor = base_view.unk_11c().wrapping_mul(base_view.unk_134());
    let cursor = base_view.unk_110().wrapping_add(values_ptr_view.unk_0());
    base_view.set_unk_110(cursor);
    let mut column_scale = 0u32;
    match mode {
        3 => {
            let quotient = factor >> 3;
            let remainder = factor & 7;
            column_scale = quotient.wrapping_mul(14);
            if remainder != 0 {
                column_scale = column_scale.wrapping_add((remainder - 1) << 1);
            }
        }
        2 => column_scale = factor,
        1 => column_scale = factor >> 1,
        _ => {}
    }

    let request = GuestLocal::at_frame_unwritten(0x18, [0u32; 6]);
    let request_ptr = request.as_mut_ptr() as usize;
    let request_ptr_view = Obj8027ce00::at(request_ptr);
    let staging = GuestLocal::at_frame_unwritten(0x30, [0u32; 36]);
    let staging_ptr = staging.as_mut_ptr() as usize;
    let copy_record = |dst: usize, src: u32| {
        let src = src as usize;
        let mut offset = 0usize;
        while offset < 0x24 {
            Obj8027ce00Dst::at(dst).set_unk_0_by_1_u32(offset, Obj8027ce00Src::at(src).unk_0_by_1_u32(offset));
            offset += 4;
        }
        offset = 0x24;
        while offset < 0x32 {
            Obj8027ce00Dst::at(dst).set_unk_0_by_1(offset, Obj8027ce00Src::at(src).unk_0_by_1(offset));
            offset += 2;
        }
        let pointer = read_u32(src);
        Obj8027ce00DstAt::at(dst).set_unk_26(read_u8(pointer as usize) as u16);
    };

    let mut entry = base + 0xB58;
    let mut index = 0i32;
    while index < base_view.entry_count() as i32 {
        if Obj8027dec0Record::at(entry).unk_0() != 0 {
            request_ptr_view.set_unk_0(base_view.unk_c0());
            request_ptr_view.set_unk_4(1);
            request_ptr_view.set_unk_8(Obj8027dec0Record::at(entry).unk_c());
            request_ptr_view.set_unk_c(base_view.unk_cc());
            request_ptr_view.set_unk_10(0);
            request_ptr_view.set_unk_14(column_scale);

            let columns = Obj8027dec0Record::at(entry).unk_c() as i32;
            let mut column = 0i32;
            while column < columns {
                let mut source = 0u32;
                if column < 2 {
                    let slot = Obj8027ce00Entry::at(entry).unk_10_by_1(column as usize);
                    if slot < 16 {
                        source = this
                            .wrapping_add((slot as u32).wrapping_mul(52))
                            .wrapping_add(0x818);
                    }
                }
                let dst = staging_ptr + column as usize * 0x34;
                if source != 0 {
                    copy_record(dst, source);
                }
                column = column.wrapping_add(1);
            }

            let lock = crate::platform::guest_fn!(0x801B_1140usize, fn() -> u32)();
            if Obj8027dec0Record::at(entry).unk_4() != 0 {
                platform::call3(
                    0x8028_1170,
                    Obj8027dec0Record::at(entry).unk_4(),
                    request_ptr as u32,
                    values_ptr_view.unk_4(),
                );
                platform::call2(0x8028_1C00, Obj8027dec0Record::at(entry).unk_4(), 1);
                platform::call1(0x8028_1370, Obj8027dec0Record::at(entry).unk_4());
            }
            crate::platform::guest_fn!(0x801B_1180usize, fn(u32))(lock);
        }
        entry += 0x38;
        index = index.wrapping_add(1);
    }

    let limit = base_view.unk_e0();
    let value = values_ptr_view.unk_8();
    if value == limit.wrapping_sub(2) {
        platform::call2(0x8027_E8A0, this, 1);
    } else if value == limit.wrapping_sub(1) {
        platform::call2(0x8027_E8A0, this, 0);
    }
    platform::call1(0x8027_ED20, this);
    base_view.set_unk_102(1);

    manager = crate::platform::guest_fn!(0x8027_B5F0usize, fn() -> u32)();
    platform::call1(0x801B_2F40, manager.wrapping_add(0x354));
    1
}

// ===========================================================================
// Lane P110 (unreferenced `.text` slice `work/phase15/x2/x09.tsv`) - two
// isolated four-byte empty leaves at `0x8026E144` and `0x80270360`
// ===========================================================================
//
// The other 26 starts in this slice are 18 interior returns (nine switch
// defaults and nine loop-tail epilogues reached by fall-through from a
// conditional branch), two dead four-byte holes inside a working body, and
// five real `stwu` bodies of 1,216..2,612 bytes that are too large/oblique to
// settle in this pass (`0x80278AD0`, `0x8029D340`, `0x8029DD40`,
// `0x8029E5B0`, `0x802CD4B0`). The two written slots sit between a
// neighbouring routine's last instruction and the next routine, with zero
// padding and no branch or data word naming them; see
// `work/phase15/lane-P110.md`. `0x80257FB8`, the third isolated slot, is in
// the `r80200_80260` range module and is staged there.

// ---------------------------------------------------------------------------
// 0x8026E144 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026E144`.
/// - Address: `0x8026E144`, extent `4` bytes, the single word `bclr 20,0`
///   (`0x4E800020`) at `0x8026E144`; the preceding word `0x8026E140` is the
///   `bclr 20,0` that ends the case block at `0x8026E134`, the next two words
///   `0x8026E148`/`0x8026E14C` are zero, and the next routine is the leaf
///   getter `lwz r3,0x18(r3)` at `0x8026E150`.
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
/// medium - the 4-byte body is literally one `blr`, but that the slot is a
/// distinct function is inferred from the zero gap and the next getter; it
/// could be the preceding dispatcher's unused fourth case return.
pub unsafe fn noop_8026e144() {}

// ---------------------------------------------------------------------------
// 0x80270360 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80270360`.
/// - Address: `0x80270360`, extent `4` bytes, the single word `bclr 20,0`
///   (`0x4E800020`) at `0x80270360`; the preceding word `0x8027035C` is the
///   tail branch `b 0x80270370` of the store pair at `0x80270350`, the next
///   three words `0x80270364`/`0x80270368`/`0x8027036C` are zero, and the next
///   routine starts at `0x80270370` (`cmpi cr0,4,r4,1`, a leaf `r4`
///   dispatcher).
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
/// branch jumps over it to `0x80270370`; it is a dead alignment slot that is
/// recorded as an empty leaf, not as a callable routine.
pub unsafe fn noop_80270360() {}

// ===========================================================================
// Lane P112 - deferred slice `work/phase15/deferred/d07.tsv`
// ===========================================================================
//
// Four large/oblique starts that earlier lanes deferred. Each is preceded by a
// zero word, begins with `stwu r1`, and has its extent measured by the
// recursive-descent walker used for `d07.tsv`. `0x8027CE00` was staged
// concurrently by lane P117 above, so it is not repeated. The remaining ten
// entries are listed with their skip reasons in `work/phase15/lane-P112.md`.

// ---------------------------------------------------------------------------
// 0x802A2940 - draw one material's particle nodes with a +0x10/+0x14 iterator
// ---------------------------------------------------------------------------

/// Copies the material record at `arg4` into the original frame, applies the
/// `+0x88` offset through the `0x802960F0` normaliser, and walks the
/// `+0x10`/`+0x14` virtual iterator over `arg5`, emitting each accepted node.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A2940`.
/// - Address: `0x802A2940`, extent 1048 bytes, ending at the `bclr 20,0` at
///   `0x802A2D54`; the next start is `0x802A2D60`.
/// - Table: word at `0x8034F75C` (second word of the record at
///   `0x8034F758`), role unknown.
/// - Observed: `stwu r1,-0x110`; `0x8029B340(this,arg5,[arg5+0x24]+0x9C,arg4)`;
///   the `0x801C5820`/`0x801C4070`/`0x801C37C0`/`0x801C40B0`/`0x801C9A60` GX
///   state block; `[this+0xD0] != 0` selects one extra `0x801C37C0(13,1)`;
///   `0x80294440(arg5,r1+0x68)` fills a matrix and twelve words from `arg4`
///   are copied to `r1+0x38..0x64`; a non-zero `[arg4+0x88]` runs
///   `0x801C9900`, and its integer result selects `0x801C1160`+`0x802960F0`
///   or a direct `[r1+0x64] += [arg4+0x88]`; the block is published with
///   `0x801C0540/0x801C9940`; virtual slots `+0x10` and `+0x14` return the
///   first-node and next-node callbacks, tested against `[this]`'s `+0x800`
///   bit; each node's `[+0x30]*[+0x38]*[[+0xC8]+0x58]` is clamped to 42.5,
///   quantised with `6.0`, and sent to `0x8029BAB0` before three
///   `+0xAC..+0xB4` floats go to the GX FIFO.
///
/// # Arguments
/// * `this` - material object owning the `+0x10`/`+0x14` virtual iterator (r3).
/// * `arg4` - record copied to `r1+0x38` and read at `+0x88` (r4).
/// * `arg5` - state object whose `[+0x24]+0x9C` is the node record (r5).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, `arg4` and `arg5` must be live; the virtual callbacks must return
/// callable node addresses.
///
/// # Confidence
/// medium - every branch, offset, float operation and call is literal; the
/// material/node roles are inferred from the copy and GX sequence.
pub unsafe fn draw_material_nodes_802a2940(this: u32, arg4: u32, arg5: u32) {
    let arg5_view = Obj8029f7e0Descriptor::at(arg5 as usize);
    let obj8029f7e0 = Obj8029f7e0::at(this as usize);
    let arg4_view = Obj802a2940Arg4::at(arg4 as usize);
    let frame = GuestLocal::at_frame(0, [0u8; 0x100]);
    let frame_ptr = frame.as_ptr() as u32;

    platform::call4(
        0x8029_B340,
        this,
        arg5,
        arg5_view.material().wrapping_add(0x9C),
        arg4,
    );
    platform::call3(0x801C_5820, 0, 1, 1);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    if obj8029f7e0.unk_d0() != 0 {
        platform::call2(0x801C_37C0, 13, 1);
    }
    platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 4, 0);
    platform::call1(0x801C_9A60, 0);

    let mask_bit = if obj8029f7e0.unk_d0() != 0 { 1u32 } else { 0 };
    let node_record = arg5_view.material().wrapping_add(0x9C);
    let node_record_view = Obj8029f7e0Selection::at(node_record as usize);
    platform::call2(0x8029_4440, arg5, frame_ptr.wrapping_add(0x68));

    for offset in [0x00usize, 0x04, 0x08, 0x0C, 0x10, 0x14, 0x18, 0x1C, 0x20, 0x24, 0x28, 0x2C] {
        Obj802a2940FramePtr::at(frame_ptr as usize).set_unk_38_by_1(offset, Obj802a2940Arg4::at(arg4 as usize).unk_0_by_1(offset));
    }

    let zero = 0.0f32;
    let record_offset = arg4_view.z_offset();
    if zero != record_offset {
        platform::call1(0x801C_9900, frame_ptr.wrapping_add(0x18));
        let selector = read_f32(frame_ptr as usize + 0x18) as i32;
        if selector == 0 {
            platform::call3(
                0x801C_1160,
                arg4,
                arg4.wrapping_add(0x8C),
                frame_ptr.wrapping_add(0x0C),
            );
            if platform::call2(
                0x8029_60F0,
                frame_ptr.wrapping_add(0x0C),
                frame_ptr.wrapping_add(0x0C),
            ) == 0
            {
                let value = read_f32(frame_ptr as usize + 0x64);
                let delta = arg4_view.z_offset();
                write_f32(
                    frame_ptr as usize + 0x64,
                    platform::fadds(value as f64, delta as f64),
                );
            } else {
                let f1 = read_f32(frame_ptr as usize + 0x14);
                let scale = arg4_view.z_offset();
                let f4 = read_f32(frame_ptr as usize + 0x0C);
                let f2 = read_f32(frame_ptr as usize + 0x10);
                let f1v = platform::fmuls(f1 as f64, scale as f64);
                let f5 = platform::fmuls(f4 as f64, scale as f64);
                let f0 = read_f32(frame_ptr as usize + 0x64);
                let f3 = platform::fmuls(f2 as f64, scale as f64);
                let f4o = read_f32(frame_ptr as usize + 0x44);
                let f2o = read_f32(frame_ptr as usize + 0x54);
                if f1 >= zero {
                    write_f32(
                        frame_ptr as usize + 0x44,
                        platform::fadds(f4o as f64, f5 as f64),
                    );
                    write_f32(
                        frame_ptr as usize + 0x54,
                        platform::fadds(f2o as f64, f3 as f64),
                    );
                    write_f32(
                        frame_ptr as usize + 0x64,
                        platform::fadds(f0 as f64, f1v as f64),
                    );
                } else {
                    write_f32(
                        frame_ptr as usize + 0x44,
                        platform::fsubs(f4o as f64, f5 as f64),
                    );
                    write_f32(
                        frame_ptr as usize + 0x54,
                        platform::fsubs(f2o as f64, f3 as f64),
                    );
                    write_f32(
                        frame_ptr as usize + 0x64,
                        platform::fsubs(f0 as f64, f1v as f64),
                    );
                }
            }
        } else if selector == 1 {
            let value = read_f32(frame_ptr as usize + 0x64);
            let delta = arg4_view.z_offset();
            write_f32(
                frame_ptr as usize + 0x64,
                platform::fadds(value as f64, delta as f64),
            );
        }
    }

    platform::call3(
        0x801C_0540,
        frame_ptr.wrapping_add(0x38),
        frame_ptr.wrapping_add(0x68),
        frame_ptr.wrapping_add(0x38),
    );
    platform::call2(0x801C_9940, frame_ptr.wrapping_add(0x38), 0);

    let mask = (node_record_view.flags() & 0x0800) as u32;
    let first_callback = vcall1(this, 0x10, mask);
    let mask = (node_record_view.flags() & 0x0800) as u32;
    let next_callback = vcall1(this, 0x14, mask);
    let mut node = platform::call1(first_callback as usize, arg5);
    let mut last = 0u32;
    let mut first = 1u32;
    let epsilon = read_f32(crate::boot::entry::SDA2_BASE - 0x40A4);
    let limit = read_f32(crate::boot::entry::SDA1_BASE - 0x5B90);

    while node != 0 {
        let f1 = platform::fmuls(
            Obj802a2940Node::at(node as usize).size_x() as f64,
            Obj802a2940Node::at(node as usize).size_y() as f64,
        );
        let source = Obj802a2940Node::at(node as usize).holder();
        let source_view = Obj8029f7e0Descriptor::at(source as usize);
        let f1 = platform::fmuls(f1 as f64, source_view.scale_x() as f64);
        write_f32(frame_ptr as usize + 0x08, f1);

        // 0x802A2C40: `blt` skips, so a NaN goes on.
        if !(f1 < epsilon) {
            let clamped = if f1 < limit { f1 } else { limit };
            let quantised = platform::fmuls(6.0, clamped as f64) as i32 as u32;
            let byte = quantised & 0xFF;
            if byte != 0 {
                if (last & 0xFF) != byte {
                    last = quantised;
                    platform::call2(0x801C_57E0, byte, 5);
                    let _ = platform::call6(
                        0x8029_BAB0,
                        this,
                        node,
                        node_record,
                        arg4,
                        first,
                        1,
                    );
                } else {
                    let _ = platform::call6(
                        0x8029_BAB0,
                        this,
                        node,
                        node_record,
                        arg4,
                        first,
                        0,
                    );
                }
                first = 0;
                platform::call3(0x801C_5570, 0xB8, 0, 1);
                write_f32(0xCC00_8000, Obj802a2940Node::at(node as usize).unk_ac());
                write_f32(0xCC00_8000, Obj802a2940Node::at(node as usize).unk_b0());
                write_f32(0xCC00_8000, Obj802a2940Node::at(node as usize).unk_b4());
                if mask_bit != 0 {
                    write_f32(0xCC00_8000, 0.0);
                    write_f32(0xCC00_8000, 0.0);
                }
            }
        }

        let next = platform::call2(next_callback as usize, arg5, node);
        node = next;
    }
}

// ---------------------------------------------------------------------------
// 0x802972F0 - LCG-seeded particle emitter loop
// ---------------------------------------------------------------------------

/// Emits `count` particles: two `0x343FD` LCG draws select the radial offset
/// and phase, `0x802961E0` builds the direction pair, `0x80296820` fills the
/// frame vectors, and the object's `+0x1C` virtual slot receives the result.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802972F0`.
/// - Address: `0x802972F0`, extent 840 bytes, ending at the `bclr 20,0` at
///   `0x80297634`; the next start is `0x80297640`.
/// - Table: word at `0x8034F650` (slot 1 of the 0x10-byte records at
///   `0x8034F640`), role unknown.
/// - Observed: `stwu r1,-0x140`; `count < 1` returns; each iteration seeds
///   `[arg4+0xEC]` with `seed*0x343FD + 0x269EC3`, converts the low 16 bits
///   with the `0x4330`/2^52 pair, shapes it by `2.0/65536`, `0.34`, `0.66`
///   and `PI`, takes `sqrt(x)*x` through `0x80237BA0`, calls `0x802961E0`
///   twice and `0x80296820(this,r1+0x20,arg4,r1+0x44,r1+0x38,r1+0x38,
///   r1+0x2C)`, then `0x80296CE0(this,arg9,arg4,f1)` and the `[arg5+0x1C]`
///   virtual `+0x14` slot with `(arg5, id, r1+0x14, r1+8, arg10,
///   arg4+0xFC, [arg4+0xF8], [arg4+0xE8], f1)`.
///
/// # Arguments
/// * `this` - emitter owner (r3).
/// * `arg4` - record carrying the `+0xEC` seed and `+0xE8`/`+0xF8`/`+0xFC`
///   tails (r4).
/// * `arg5` - object whose `+0x1C` vtable is called (r5).
/// * `count` - particle count (r6).
/// * `alpha` - first float, forwarded to `0x80296CE0` (f1).
/// * `arg9`/`arg10` - last two integer arguments (r9/r10).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `arg4`/`arg5` must be live; the two `0x343FD` updates and the `+0x1C`
/// virtual method are expected to be callable.
///
/// # Confidence
/// medium - every LCG step, float operation, branch and call is literal; the
/// particle/phase roles are inferred from the emitter shape.
pub unsafe fn emit_lcg_records_802972f0(
    this: u32,
    arg4: u32,
    arg5: u32,
    count: u32,
    alpha: f32,
    _pad7: u32,
    _pad8: u32,
    arg9: u32,
    arg10: u32,
) {
    let arg4_view = Obj802972f0Emitter::at(arg4 as usize);
    let arg5_view = Obj802972f0Target::at(arg5 as usize);
    if (count as i32) < 1 {
        return;
    }

    let frame = GuestLocal::at_frame_unwritten(0, [0u8; 0x80]);
    let frame_ptr = frame.as_ptr() as u32;
    write_u32(frame_ptr as usize + 0x50, 0x4330_0000);
    write_u32(frame_ptr as usize + 0x58, 0x4330_0000);

    let two52 = 4503599627370496.0f64;
    let two52_31 = 4503601774854144.0f64;
    let pi = 3.1415927410125732f32;
    let sqrt = platform::guest_fn!(0x8023_7BA0, fn(f32) -> f32);
    let direction = platform::guest_fn!(0x8029_61E0, fn(u32, u32, f32) -> f32);

    let mut index = 0u32;
    while index < count {
        write_f32(frame_ptr as usize + 0x44, 0.0);
        write_f32(frame_ptr as usize + 0x48, 0.0);
        write_f32(frame_ptr as usize + 0x4C, 0.0);

        let seed = arg4_view
            .rng_seed()
            .wrapping_mul(0x343FD)
            .wrapping_add(0x269EC3);
        arg4_view.set_rng_seed(seed);
        let low = seed >> 16;
        write_u32(frame_ptr as usize + 0x54, low);
        let raw = f64::from_bits(0x4330_0000_0000_0000 | low as u64);
        let value = platform::fsubs(raw, two52) / 65536.0;
        let scaled = platform::fmuls(2.0, value as f64);
        let phase = platform::fsubs(scaled as f64, 1.0);
        let shaped = if phase >= 0.0 {
            let t = platform::fmuls(0.34_f32 as f64, phase as f64);
            let t = platform::fadds(0.66_f32 as f64, t as f64);
            platform::fmuls(t as f64, phase as f64)
        } else {
            let t = platform::fmuls(0.34_f32 as f64, phase as f64);
            let t = platform::fsubs(0.66_f32 as f64, t as f64);
            platform::fmuls(t as f64, phase as f64)
        };
        let square = platform::fmuls(shaped as f64, shaped as f64);
        let mut radius = platform::fsubs(1.0, square as f64);
        if radius > 0.0 {
            let root = sqrt(radius);
            radius = platform::fmuls(radius as f64, root as f64);
        } else {
            radius = 0.0;
        }
        write_f32(frame_ptr as usize + 0x38, shaped);

        let seed = arg4_view
            .rng_seed()
            .wrapping_mul(0x343FD)
            .wrapping_add(0x269EC3);
        arg4_view.set_rng_seed(seed);
        let low = seed >> 16;
        write_u32(frame_ptr as usize + 0x5C, low);
        let raw = f64::from_bits(0x4330_0000_0000_0000 | low as u64);
        let value = platform::fsubs(raw, two52) / 65536.0;
        let angle = platform::fmuls(pi as f64, value as f64);
        let direction_arg = platform::fmuls(2.0, angle as f64);
        let _ = direction(
            frame_ptr.wrapping_add(0x40),
            frame_ptr.wrapping_add(0x3C),
            direction_arg,
        );
        let x = read_f32(frame_ptr as usize + 0x3C);
        let y = read_f32(frame_ptr as usize + 0x40);
        let fx = platform::fmuls(x as f64, radius as f64);
        let fy = platform::fmuls(y as f64, radius as f64);
        write_f32(
            frame_ptr as usize + 0x2C,
            read_f32(frame_ptr as usize + 0x38),
        );
        write_f32(frame_ptr as usize + 0x3C, fx);
        write_f32(frame_ptr as usize + 0x40, fy);
        write_f32(frame_ptr as usize + 0x30, 0.0);
        write_f32(frame_ptr as usize + 0x34, fy);
        platform::call2(
            0x8029_60F0,
            frame_ptr.wrapping_add(0x2C),
            frame_ptr.wrapping_add(0x2C),
        );
        let _ = platform::call7(
            0x8029_6820,
            this,
            frame_ptr.wrapping_add(0x20),
            arg4,
            frame_ptr.wrapping_add(0x44),
            frame_ptr.wrapping_add(0x38),
            frame_ptr.wrapping_add(0x38),
            frame_ptr.wrapping_add(0x2C),
        );

        let seed = arg4_view
            .rng_seed()
            .wrapping_mul(0x343FD)
            .wrapping_add(0x269EC3);
        arg4_view.set_rng_seed(seed);
        let low = seed >> 16;
        write_u32(frame_ptr as usize + 0x54, low);
        let raw = f64::from_bits(0x4330_0000_0000_0000 | low as u64);
        let value = platform::fsubs(raw, two52);
        let ratio = value / 65536.0;
        for (dst, src) in [
            (0x08usize, 0x20usize),
            (0x0C, 0x24),
            (0x10, 0x28),
            (0x14, 0x44),
            (0x18, 0x48),
            (0x1C, 0x4C),
        ] {
            Obj802972f0FramePtr::at(frame_ptr as usize).set_unk_0_by_1(
                dst,
                Obj802972f0FramePtr::at(frame_ptr as usize).unk_0_by_1(src),
            );
        }
        let object = platform::guest_fn!(0x8029_6CE0, fn(u32, u32, u32, f32) -> u32)(
            this, arg9, arg4, alpha,
        );
        let extsb_bits = ((arg4_view.unk_67() as i8 as i32) as u32) ^ 0x8000_0000;
        write_u32(frame_ptr as usize + 0x5C, extsb_bits);
        let raw_extsb = f64::from_bits(0x4330_0000_0000_0000 | extsb_bits as u64);
        let bias = platform::fsubs(raw_extsb, two52_31);
        let bias = platform::fmuls(0.01_f32 as f64, bias as f64);
        let bias = platform::fmuls(bias as f64, ratio as f64);
        let f1 = platform::fadds(1.0, bias as f64);
        let callback = arg5_view.callback();
        let callback = Obj802972f0Callback::at(callback as usize).emit_slot();
        let emit = platform::guest_fn!(
            callback as usize,
            fn(u32, u32, u32, u32, u32, u32, u32, u32, f32) -> u32
        );
        let _ = emit(
            arg5,
            object & 0xFFFF,
            frame_ptr.wrapping_add(0x14),
            frame_ptr.wrapping_add(0x08),
            arg10,
            arg4.wrapping_add(0xFC),
            arg4_view.unk_f8(),
            arg4_view.unk_e8() as u32,
            f1,
        );

        index = index.wrapping_add(1);
    }
}

// ---------------------------------------------------------------------------
// 0x80297640 - variant of 0x802972F0 with a uniform index phase
// ---------------------------------------------------------------------------

/// Emits `count` particles like [`emit_lcg_records_802972f0`], but uses either the LCG
/// (flag `0x20000`), the index/`count-1` ratio, or zero as the phase, and
/// rebuilds a 3x3 frame from three `0x802961E0` calls.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80297640`.
/// - Address: `0x80297640`, extent 824 bytes, ending at the `bclr 20,0` at
///   `0x80297974`; the next start is `0x80297980`.
/// - Table: word at `0x8034F660` (slot 2 of the 0x10-byte records at
///   `0x8034F640`), role unknown.
/// - Observed: `stwu r1,-0x140`; `count < 1` returns; flag `0x20000` selects
///   the `[arg4+0xEC]` LCG (low 16 bits / 65536), otherwise `count <= 1`
///   gives 0.0 and larger counts give `index/(count-1)` through the
///   `0x4330`/`0x8000` pair; flag `0x04000000` subtracts 0.5, then the phase
///   is multiplied by `[arg8]`; `0x802961E0` fills `r1+0x1C/0x18`,
///   `r1+0x14/0x10` and `r1+0x0C/0x08`; the 3x3 result goes through
///   `0x80296820(this,r1+0x38,arg4,r1+0x5C,r1+0x50,r1+0x5C,r1+0x44)`, then a
///   third LCG sets the `+0x1C` virtual `+0x14` slot exactly as in
///   `0x802972F0`.
///
/// # Arguments
/// * `this` - emitter owner (r3).
/// * `arg4` - record with the `+0xEC` seed and `+0xE8`/`+0xF8`/`+0xFC`
///   tails (r4).
/// * `arg5` - object whose `+0x1C` vtable is called (r5).
/// * `count` - particle count (r6).
/// * `flags` - phase-selection flags (r7): `0x20000` LCG, `0x04000000` -0.5.
/// * `arg8` - six-float phase table (r8).
/// * `arg9`/`arg10` - forwarded integer arguments (r9/r10).
/// * `alpha` - first float, forwarded to `0x80296CE0` (f1).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `arg4`/`arg5`/`arg8` must be live; the virtual method must be callable.
///
/// # Confidence
/// medium - every LCG step, float operation, branch and call is literal; the
/// phase-table roles are inferred from the three `0x802961E0` pairs.
pub unsafe fn emit_phased_records_80297640(
    this: u32,
    arg4: u32,
    arg5: u32,
    count: u32,
    flags: u32,
    arg8: u32,
    arg9: u32,
    arg10: u32,
    alpha: f32,
) {
    let arg8_view = Obj80297640::at(arg8 as usize);
    let arg4_view = Obj802972f0Emitter::at(arg4 as usize);
    let arg5_view = Obj802972f0Target::at(arg5 as usize);
    if (count as i32) < 1 {
        return;
    }

    let frame = GuestLocal::at_frame_unwritten(0, [0u8; 0xB0]);
    let frame_ptr = frame.as_ptr() as u32;
    write_u32(frame_ptr as usize + 0x68, 0x4330_0000);
    write_u32(frame_ptr as usize + 0x70, 0x4330_0000);

    let two52 = 4503599627370496.0f64;
    let two52_31 = 4503601774854144.0f64;
    let direction = platform::guest_fn!(0x8029_61E0, fn(u32, u32, f32) -> f32);
    let lcg_phase = flags & 0x20000 != 0;
    let half_phase = flags & 0x0400_0000 != 0;

    let mut index = 0u32;
    while index < count {
        let mut phase = 0.0f32;
        if !lcg_phase {
            let seed = arg4_view
                .rng_seed()
                .wrapping_mul(0x343FD)
                .wrapping_add(0x269EC3);
            arg4_view.set_rng_seed(seed);
            let low = seed >> 16;
            write_u32(frame_ptr as usize + 0x6C, low);
            let raw = f64::from_bits(0x4330_0000_0000_0000 | low as u64);
            phase = platform::fsubs(raw, two52) / 65536.0;
        } else if count > 1 {
            let numerator = index ^ 0x8000_0000;
            let denominator = (count.wrapping_sub(1)) ^ 0x8000_0000;
            let raw_n = f64::from_bits(0x4330_0000_0000_0000 | numerator as u64);
            let raw_d = f64::from_bits(0x4330_0000_0000_0000 | denominator as u64);
            let n = platform::fsubs(raw_n, two52_31);
            let d = platform::fsubs(raw_d, two52_31);
            phase = n / d;
        }
        if half_phase {
            phase = platform::fsubs(phase as f64, 0.5);
        }
        let phase = platform::fmuls(phase as f64, arg8_view.unk_0() as f64);

        let _ = direction(
            frame_ptr.wrapping_add(0x1C),
            frame_ptr.wrapping_add(0x18),
            arg8_view.unk_4(),
        );
        let _ = direction(
            frame_ptr.wrapping_add(0x14),
            frame_ptr.wrapping_add(0x10),
            arg8_view.unk_8(),
        );
        let _ = direction(
            frame_ptr.wrapping_add(0x0C),
            frame_ptr.wrapping_add(0x08),
            arg8_view.unk_c(),
        );

        let a = read_f32(frame_ptr as usize + 0x08);
        let b = read_f32(frame_ptr as usize + 0x18);
        let c = read_f32(frame_ptr as usize + 0x14);
        let d = read_f32(frame_ptr as usize + 0x1C);
        let e = read_f32(frame_ptr as usize + 0x0C);
        let f = read_f32(frame_ptr as usize + 0x10);
        let neg_a = -a;
        let f1a = platform::fmuls(b as f64, c as f64);
        let f2 = platform::fmuls(neg_a as f64, d as f64);
        let f1b = platform::fmuls(e as f64, f1a as f64);
        let f1c = platform::fadds(f2 as f64, f1b as f64);
        let f1d = platform::fmuls(phase as f64, f1c as f64);
        let p_fb = platform::fmuls(b as f64, f as f64);
        let p1 = platform::fmuls(phase as f64, p_fb as f64);
        let p_ab = platform::fmuls(b as f64, a as f64);
        let p_cab = platform::fmuls(c as f64, p_ab as f64);
        let p_de = platform::fmuls(d as f64, e as f64);
        let p2 = platform::fmuls(
            phase as f64,
            platform::fadds(p_cab as f64, p_de as f64) as f64,
        );

        write_f32(frame_ptr as usize + 0x50, 0.0);
        write_f32(frame_ptr as usize + 0x54, 1.0);
        write_f32(frame_ptr as usize + 0x58, 0.0);
        write_f32(frame_ptr as usize + 0x64, p1);
        write_f32(frame_ptr as usize + 0x4C, p1);
        write_f32(frame_ptr as usize + 0x48, 0.0);
        write_f32(frame_ptr as usize + 0x60, f1d);
        write_f32(frame_ptr as usize + 0x5C, p2);
        write_f32(frame_ptr as usize + 0x44, p2);

        let _ = platform::call7(
            0x8029_6820,
            this,
            frame_ptr.wrapping_add(0x38),
            arg4,
            frame_ptr.wrapping_add(0x5C),
            frame_ptr.wrapping_add(0x50),
            frame_ptr.wrapping_add(0x5C),
            frame_ptr.wrapping_add(0x44),
        );

        let seed = arg4_view
            .rng_seed()
            .wrapping_mul(0x343FD)
            .wrapping_add(0x269EC3);
        arg4_view.set_rng_seed(seed);
        let low = seed >> 16;
        write_u32(frame_ptr as usize + 0x74, low);
        let raw = f64::from_bits(0x4330_0000_0000_0000 | low as u64);
        let value = platform::fsubs(raw, two52);
        let ratio = value / 65536.0;
        for offset in [0x00usize, 0x04, 0x08] {
            Obj80297640FramePtr::at(frame_ptr as usize).set_unk_20_by_1(
                offset,
                Obj80297640FramePtr::at(frame_ptr as usize).unk_38_by_1(offset),
            );
            Obj80297640FramePtr::at(frame_ptr as usize).set_unk_2c_by_1(
                offset,
                Obj80297640FramePtr::at(frame_ptr as usize).unk_5c_by_1(offset),
            );
        }

        let object = platform::guest_fn!(0x8029_6CE0, fn(u32, u32, u32, f32) -> u32)(
            this, arg9, arg4, alpha,
        );
        let extsb_bits = ((arg4_view.unk_67() as i8 as i32) as u32) ^ 0x8000_0000;
        write_u32(frame_ptr as usize + 0x6C, extsb_bits);
        let raw_extsb = f64::from_bits(0x4330_0000_0000_0000 | extsb_bits as u64);
        let bias = platform::fsubs(raw_extsb, two52_31);
        let bias = platform::fmuls(0.01_f32 as f64, bias as f64);
        let bias = platform::fmuls(bias as f64, ratio as f64);
        let f1 = platform::fadds(1.0, bias as f64);
        let callback = arg5_view.callback();
        let callback = Obj802972f0Callback::at(callback as usize).emit_slot();
        let emit = platform::guest_fn!(
            callback as usize,
            fn(u32, u32, u32, u32, u32, u32, u32, u32, f32) -> u32
        );
        let _ = emit(
            arg5,
            object & 0xFFFF,
            frame_ptr.wrapping_add(0x2C),
            frame_ptr.wrapping_add(0x20),
            arg10,
            arg4.wrapping_add(0xFC),
            arg4_view.unk_f8(),
            arg4_view.unk_e8() as u32,
            f1,
        );

        index = index.wrapping_add(1);
    }
}

// ---------------------------------------------------------------------------
// 0x802CD4B0 - controller/status frame update with fixed-point packing
// ---------------------------------------------------------------------------

/// Runs the `+4`/`+6`/`+0x10` gated controller update: samples the four
/// `r13` status halfwords, converts them with the `0x4330`/2^52 pair, packs
/// four bytes into `r1+0x14`, and walks the `[this+8]` object array through
/// `0x802CC050`/`0x802CC570`, optionally emitting the GX frame block.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802CD4B0`.
/// - Address: `0x802CD4B0`, extent 1216 bytes, ending at the `bclr 20,0` at
///   `0x802CD96C`; the next start is `0x802CD970`.
/// - Table: none - reached by the tail branch `b 0x802CD4B0` at `0x80164C40`.
/// - Observed: `stwu r1,-0x130`; flag `+4` bit `0x10` and `[+0x10]` mask
///   `1 << [[+0x0C]+0x1D]` gate entry, `[+6]` must be non-zero; the
///   `r13-0x4746`/`-0x4748` halfwords are converted into `f29`/`f30` and the
///   signed `f31`, then `0x802D2F20(1)`/`0x802D2F80(0)` bookend the
///   `0x802CBE70` four-halfword call and the `0x802CC000` sample pass;
///   `[this+8]` is walked with `0x802CC050`/`0x802CC570`; the flag
///   `0x40`+`0x04` path runs `0x802D3700` + `0x802C02C0`; the four bytes at
///   `r1+0x14..0x17` are packed with `rlwinm`/`rlwimi` and the `0x40` path
///   publishes the `0x801C1350`/`0x802D3200`/`0x802D3230` GX block.
///
/// # Arguments
/// * `this` - controller object (r3); only the four float arguments are live
///   at entry (`f1`-`f4`, saved as `f28`-`f31`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` and every `[this+8]` pointer must be live; the `r13` status block
/// must be readable.
///
/// # Confidence
/// medium - every branch, offset, conversion and call is literal; the
/// `0x802D3200(r3,f1..f6)` shape follows the six float loads, and the packed
/// byte roles are inferred from the `rlwimi` masks.
pub unsafe fn draw_light_textures_802cd4b0(this: u32, f1: f32, f2: f32, f3: f32, f4: f32) {
    let base = this as usize;
    let base_view = Obj802cd4b0::at(base);
    let frame = GuestLocal::at_frame(0, [0u8; 0xF0]);
    let frame_ptr = frame.as_ptr() as u32;
    write_u32(frame_ptr as usize + 0x88, 0x4330_0000);
    write_u32(frame_ptr as usize + 0x90, 0x4330_0000);
    write_u32(frame_ptr as usize + 0x68, 0x4330_0000);
    write_u32(frame_ptr as usize + 0x70, 0x4330_0000);

    let flags = base_view.flags();
    let record = base_view.unk_c();
    let record_view = Obj802cd4b0Record::at(record as usize);
    let mask = 1u32.checked_shl(record_view.bit_index() as u32 & 63).unwrap_or(0);
    let flag_bit = (flags as u32).rotate_left(27) & 1;

    if (flags & 0x10) == 0 {
        return;
    }
    if (base_view.done_mask() & mask) != 0 {
        return;
    }
    let count = base_view.count() as u32;
    if count == 0 {
        return;
    }

    platform::call0(0x802D_2E50);

    let two52 = 4503599627370496.0f64;
    let two52_31 = 4503601774854144.0f64;
    let mut f28 = f1;
    let mut f29 = f2;
    let mut f30 = f3;
    let mut f31 = f4;
    if (flags & 0x40) != 0 {
        let u16a = read_u16(crate::boot::entry::SDA1_BASE - 0x4746);
        let u16b = read_u16(crate::boot::entry::SDA1_BASE - 0x4748);
        let raw_a = f64::from_bits(0x4330_0000_0000_0000 | u16a as u64);
        let raw_b = f64::from_bits(0x4330_0000_0000_0000 | u16b as u64);
        f29 = platform::fsubs(raw_a, two52);
        f30 = platform::fsubs(raw_b, two52);
        f28 = 0.0;
        let raw_signed = f64::from_bits(
            0x4330_0000_0000_0000
                | (((528i32 - u16a as i32) as u32) ^ 0x8000_0000) as u64,
        );
        f31 = platform::fsubs(raw_signed, two52_31);
    }

    base_view.set_done_mask(base_view.done_mask() | mask);
    let token_hi = platform::call1(0x802D_2F20, 1);
    let token_lo = platform::call1(0x802D_2F80, 0);

    let i28 = f28 as i32;
    let i29 = f29 as i32;
    let i30 = f30 as i32;
    let i31 = f31 as i32;
    let bias_a = (i28 & 1) as u32;
    let bias_b = (i29 & 1) as u32;
    let raw_a = f64::from_bits(0x4330_0000_0000_0000 | bias_a as u64);
    let raw_b = f64::from_bits(0x4330_0000_0000_0000 | bias_b as u64);
    let f2 = platform::fsubs(raw_a, two52);
    let f0 = platform::fsubs(raw_b, two52);
    let r3 = ((f28 + f2) as i32 as u32) & 0xFFFF;
    let r4 = ((f29 + f0) as i32 as u32) & 0xFFFF;
    let r5 = (i30 as u32) & 0xFFFF;
    let r6 = (i31 as u32) & 0xFFFF;
    platform::call4(0x802C_BE70, r3, r4, r5, r6);

    platform::call5(
        0x802C_C000,
        frame_ptr.wrapping_add(0x0E),
        frame_ptr.wrapping_add(0x0C),
        frame_ptr.wrapping_add(0x0A),
        frame_ptr.wrapping_add(0x08),
        count,
    );
    let mut v5 = read_u16(frame_ptr as usize + 0x0A);
    v5 = v5.wrapping_add(v5 & 3);
    let mut v4 = read_u16(frame_ptr as usize + 0x08);
    v4 = v4.wrapping_add(v4 & 3);
    write_u16(frame_ptr as usize + 0x0A, v5);
    write_u16(frame_ptr as usize + 0x08, v4);

    let mut token = 0u32;
    if (flags & 0x40) == 0 && (flags & 0x04) != 0 {
        token = platform::call3(0x802D_3700, v5 as u32, v4 as u32, 6);
        platform::call5(
            0x802C_02C0,
            token,
            read_u16(frame_ptr as usize + 0x0E) as u32,
            read_u16(frame_ptr as usize + 0x0C) as u32,
            0,
            0xFFFF_FFFF,
        );
    }

    if flag_bit != 0 {
        platform::call2(0x802D_2E90, 0, 0);
    }

    write_u32(
        frame_ptr as usize + 0x14,
        read_u32(crate::boot::entry::SDA1_BASE - 0x4734),
    );
    if flag_bit != 0 && read_u32(crate::boot::entry::SDA1_BASE - 0x4744) == 1 {
        let b17 = read_u8(frame_ptr as usize + 0x17) as u32;
        let b14 = read_u8(frame_ptr as usize + 0x14) as u32;
        let b15 = read_u8(frame_ptr as usize + 0x15) as u32;
        let b16 = read_u8(frame_ptr as usize + 0x16) as u32;
        let mask_top = 0xFFF0_0000u32;
        let mask_6a = 0xFC00_0000u32;
        let mask_6b = 0x000F_C000u32;
        let mask_6c = 0x0000_3F00u32;
        let mut packed = b15.rotate_left(18) & mask_top;
        packed = (packed & !mask_6a) | ((b14 >> 2).rotate_left(26) & mask_6a);
        packed = (packed & !mask_6b) | (b16.rotate_left(12) & mask_6b);
        packed = (packed & !mask_6c) | ((b17 >> 2).rotate_left(8) & mask_6c);
        write_u32(frame_ptr as usize + 0x14, packed);
    }

    let objects = base_view.objects();
    let mut index = 0u32;
    while index < count {
        let object = read_u32((objects as usize).wrapping_add(index as usize * 4));
        platform::call2(0x802C_C050, object, index);
        index = index.wrapping_add(1);
    }
    let mut index = 0u32;
    while index < count {
        let object = read_u32((objects as usize).wrapping_add(index as usize * 4));
        let third = if flag_bit != 0 && (flags & 0x08) != 0 { 1 } else { 0 };
        platform::call3(0x802C_C9F0, object, frame_ptr.wrapping_add(0x14), third);
        index = index.wrapping_add(1);
    }

    if flag_bit != 0 {
        platform::call2(
            0x802D_2E90,
            read_u32(crate::boot::entry::SDA1_BASE - 0x4744),
            read_u32(crate::boot::entry::SDA1_BASE - 0x4740),
        );
    }

    if (flags & 0x40) == 0 && token != 0 {
        let gx_hi = platform::call1(0x802D_2F20, 1);
        let gx_lo = platform::call1(0x802D_2F80, 1);
        let zeros = platform::guest_fn!(
            0x801C_1350,
            fn(u32, f32, f32, f32, f32, f32, f32)
        );
        zeros(
            frame_ptr.wrapping_add(0x48),
            0.0,
            1.0,
            0.0,
            1.0,
            0.0,
            1.0,
        );
        platform::call2(0x802D_31A0, frame_ptr.wrapping_add(0x48), 1);
        let quad = platform::guest_fn!(
            0x802D_3200,
            fn(u32, f32, f32, f32, f32, f32, f32)
        );
        quad(
            read_u16(frame_ptr as usize + 0x0A) as u32,
            read_u16(frame_ptr as usize + 0x0E) as f32,
            read_u16(frame_ptr as usize + 0x0C) as f32,
            read_u16(frame_ptr as usize + 0x0A) as f32,
            read_u16(frame_ptr as usize + 0x08) as f32,
            0.0,
            1.0,
        );
        platform::call4(
            0x802D_3230,
            read_u16(frame_ptr as usize + 0x0E) as u32,
            read_u16(frame_ptr as usize + 0x0C) as u32,
            read_u16(frame_ptr as usize + 0x0A) as u32,
            read_u16(frame_ptr as usize + 0x08) as u32,
        );
        platform::call2(0x802D_3270, 0, 0);
        platform::call1(0x801C_04D0, frame_ptr.wrapping_add(0x18));
        platform::call3(0x802C_17E0, 1, 1, 0);
        platform::call1(0x802C_3020, 14);
        platform::call4(0x801C_8DC0, 0, 4, 5, 0);
        platform::call2(0x802C_0B60, token, 0);
        write_u32(frame_ptr as usize + 0x10, 0xFFFF_FFFF);
        platform::call3(
            0x802C_2F70,
            16,
            frame_ptr.wrapping_add(0x18),
            frame_ptr.wrapping_add(0x10),
        );
        platform::call1(0x802D_3370, token);
        platform::call1(0x802D_2F80, gx_lo);
        platform::call1(0x802D_2F20, gx_hi);
    }

    platform::call0(0x802D_2F10);
    if (flags & 0x80) != 0 {
        platform::call0(0x802C_C480);
        let mut index = 0u32;
        while index < count {
            let object = read_u32((objects as usize).wrapping_add(index as usize * 4));
            platform::call2(0x802C_C570, object, index);
            index = index.wrapping_add(1);
        }
    }
    platform::call1(0x802D_2F80, token_lo);
    platform::call1(0x802D_2F20, token_hi);
}

// ---------------------------------------------------------------------------
// 0x802A2310 - draw the material's particle nodes with the +0x10/+0x14 iterator
// ---------------------------------------------------------------------------

/// Copies the material record at `arg4`, applies its `+0x88` offset and emits
/// every node returned by the `+0x10`/`+0x14` virtual iterator over `arg5`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A2310`.
/// - Address: `0x802A2310`, extent 1452 bytes, ending at the `bclr 20,0` at
///   `0x802A28B8`; the next start is `0x802A28C0`.
/// - Table: word at `0x8034F72C`, role unknown.
/// - Observed: `stwu r1,-0x130`; `0x8029B340(this,arg5,[arg5+0x24]+0x9C,arg4)`;
///   the `0x801C5820`/`0x801C4070`/`0x801C37C0`/`0x801C40B0`/`0x801C9A60` GX
///   block; `0x80294440(arg5,r1+0x88)` plus twelve words copied from `arg4` to
///   `r1+0x58..0x84`; a non-zero `[arg4+0x88]` runs `0x801C9900` and either
///   `0x801C1160`+`0x802960F0` or a direct `[r1+0x84] += [arg4+0x88]`;
///   `0x801C0540`/`0x801C9940` publish the matrix; virtual slots `+0x10`/`+0x14`
///   return the first-node and next-node callbacks (the `+0x800` bit of
///   `[arg5+0x24]+0x9C` is the mask); each node's `[+0x30]*[+0x38]` is
///   multiplied by `[[+0xC8]+0x5C]` after a four-way `+0x9C` bit select,
///   the `+0xAC..+0xC0` difference is normalised, its `*alpha` offset is
///   subtracted from the original point, `6.0`-quantised into the colour
///   index, sent to `0x8029BAB0`, and both triples go to the GX FIFO.
///
/// # Arguments
/// * `this` - material object owning the `+0x10`/`+0x14` iterator (r3).
/// * `arg4` - record copied to `r1+0x58` and read at `+0x88` (r4).
/// * `arg5` - state object whose `[+0x24]+0x9C` is the node record (r5).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, `arg4` and `arg5` must be live; the virtual callbacks must return
/// callable node addresses.
///
/// # Confidence
/// medium - every branch, offset, float operation and call is literal; the
/// material/node roles and the `+0x9C` bit pairs are inferred from the code.
pub unsafe fn draw_material_nodes_802a2310(this: u32, arg4: u32, arg5: u32) {
    let arg5_view = Obj8029f7e0Descriptor::at(arg5 as usize);
    let obj8029f7e0 = Obj8029f7e0::at(this as usize);
    let arg4_view = Obj802a2940Arg4::at(arg4 as usize);
    let frame = GuestLocal::at_frame_unwritten(0, [0u8; 0x130]);
    let frame_ptr = frame.as_ptr() as usize;
    let context = arg5_view.material().wrapping_add(0x9C);

    platform::call4(0x8029_B340, this, arg5, context, arg4);
    platform::call3(0x801C_5820, 0, 1, 1);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    let zero_flag = obj8029f7e0.unk_d0() != 0;
    if zero_flag {
        platform::call2(0x801C_37C0, 13, 1);
    }
    platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 4, 0);
    platform::call1(0x801C_9A60, 0);

    let zero_flag = obj8029f7e0.unk_d0() != 0;
    let context = arg5_view.material().wrapping_add(0x9C);
    let context_view = Obj8029f7e0Selection::at(context as usize);
    platform::call2(0x8029_4440, arg5, (frame_ptr + 0x88) as u32);
    let mut offset = 0usize;
    while offset < 0x30 {
        Obj802a2310FramePtr::at(frame_ptr).set_unk_58_by_1(
            offset,
            Obj802a2940Arg4::at(arg4 as usize).unk_0_by_1(offset),
        );
        offset += 4;
    }

    let environment = arg4_view.z_offset();
    if environment != 0.0 {
        platform::call1(0x801C_9900, (frame_ptr + 0x3C) as u32);
        let projection = read_f32(frame_ptr + 0x3C);
        let kind = if projection.is_nan() {
            i32::MIN
        } else {
            projection as i32
        };
        if kind == 0 {
            platform::call3(0x801C_1160, arg4, arg4 + 0x8C, (frame_ptr + 0x18) as u32);
            if platform::call2(
                0x8029_60F0,
                (frame_ptr + 0x18) as u32,
                (frame_ptr + 0x18) as u32,
            ) != 0
            {
                let z = read_f32(frame_ptr + 0x20);
                let dx = platform::fmuls(
                    read_f32(frame_ptr + 0x18) as f64,
                    arg4_view.z_offset() as f64,
                );
                let dy = platform::fmuls(
                    read_f32(frame_ptr + 0x1C) as f64,
                    arg4_view.z_offset() as f64,
                );
                let dz = platform::fmuls(z as f64, arg4_view.z_offset() as f64);
                let tx = read_f32(frame_ptr + 0x64) as f64;
                let ty = read_f32(frame_ptr + 0x74) as f64;
                let tz = read_f32(frame_ptr + 0x84) as f64;
                if z >= 0.0 {
                    write_f32(frame_ptr + 0x64, platform::fadds(tx, dx as f64));
                    write_f32(frame_ptr + 0x74, platform::fadds(ty, dy as f64));
                    write_f32(frame_ptr + 0x84, platform::fadds(tz, dz as f64));
                } else {
                    write_f32(frame_ptr + 0x64, platform::fsubs(tx, dx as f64));
                    write_f32(frame_ptr + 0x74, platform::fsubs(ty, dy as f64));
                    write_f32(frame_ptr + 0x84, platform::fsubs(tz, dz as f64));
                }
            } else {
                write_f32(
                    frame_ptr + 0x84,
                    platform::fadds(
                        read_f32(frame_ptr + 0x84) as f64,
                        arg4_view.z_offset() as f64,
                    ),
                );
            }
        } else if kind == 1 {
            write_f32(
                frame_ptr + 0x84,
                platform::fadds(
                    read_f32(frame_ptr + 0x84) as f64,
                    arg4_view.z_offset() as f64,
                ),
            );
        }
    }

    platform::call3(
        0x801C_0540,
        (frame_ptr + 0x58) as u32,
        (frame_ptr + 0x88) as u32,
        (frame_ptr + 0x58) as u32,
    );
    platform::call2(0x801C_9940, (frame_ptr + 0x58) as u32, 0);

    let vtable = obj8029f7e0.unk_0();
    let mask = context_view.flags() & 0x0800;
    let begin = read_u32(
        vtable as usize + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_FIRST_PARTICLE_FUNC,
    ) as usize;
    let first = platform::call2(begin, this, mask as u32);
    let vtable = obj8029f7e0.unk_0();
    let mask = context_view.flags() & 0x0800;
    let advance = read_u32(
        vtable as usize + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_NEXT_PARTICLE_FUNC,
    ) as usize;
    let pair = crate::platform::guest_fn!(advance, fn(u32, u32) -> u64)(this, mask as u32);
    let advance = (pair >> 32) as usize;
    let mut current = platform::call2(first as usize, arg5, pair as u32);
    let mut color_index = 0u32;
    let mut first_pass = 1u32;

    while current != 0 {
        let alpha = platform::fmuls(
            Obj802a2940Node::at(current as usize).size_x() as f64,
            Obj802a2940Node::at(current as usize).size_y() as f64,
        );
        let holder = Obj802a2940Node::at(current as usize).holder();
        let holder_view = Obj8029f7e0Descriptor::at(holder as usize);
        let alpha = platform::fmuls(alpha as f64, holder_view.scale_x() as f64);
        write_f32(frame_ptr + 8, alpha);
        if alpha < f32::EPSILON {
            current = platform::call2(advance, arg5, current);
            continue;
        }
        let object = holder_view.material();
        let object_view = Obj8029f7e0Material::at(object as usize);
        let mode = object_view.flags() & 0x6000;
        let selected = match mode {
            0x4000 => platform::fmuls(
                Obj802a2940Node::at(current as usize).unk_34() as f64,
                Obj802a2940Node::at(current as usize).size_y() as f64,
            ),
            0x2000 => platform::fmuls(
                Obj802a2940Node::at(current as usize).size_x() as f64,
                Obj802a2940Node::at(current as usize).unk_3c() as f64,
            ),
            0x6000 => platform::fmuls(
                Obj802a2940Node::at(current as usize).size_x() as f64,
                Obj802a2940Node::at(current as usize).size_y() as f64,
            ),
            _ => platform::fmuls(
                Obj802a2940Node::at(current as usize).unk_34() as f64,
                Obj802a2940Node::at(current as usize).unk_3c() as f64,
            ),
        };
        let scale = platform::fmuls(selected as f64, holder_view.scale_y() as f64);

        if !(scale < f32::EPSILON) {
            let ox = Obj802a2940Node::at(current as usize).unk_ac();
            let oy = Obj802a2940Node::at(current as usize).unk_b0();
            let oz = Obj802a2940Node::at(current as usize).unk_b4();
            let dx = platform::fsubs(
                ox as f64,
                Obj802a2940Node::at(current as usize).unk_b8() as f64,
            );
            let dy = platform::fsubs(
                oy as f64,
                Obj802a2940Node::at(current as usize).unk_bc() as f64,
            );
            let dz = platform::fsubs(
                oz as f64,
                Obj802a2940Node::at(current as usize).unk_c0() as f64,
            );
            let length2 = platform::fadds(
                platform::fmadds(
                    dx as f64,
                    dx as f64,
                    platform::fmuls(dy as f64, dy as f64) as f64,
                ) as f64,
                platform::fmuls(dz as f64, dz as f64) as f64,
            );
            if !(length2 < f32::EPSILON) {
                let inverse = crate::platform::guest_fn!(0x8023_7BA0usize, fn(f32) -> f32)(length2);
                let nx = platform::fmuls(dx as f64, inverse as f64);
                let ny = platform::fmuls(dy as f64, inverse as f64);
                let nz = platform::fmuls(dz as f64, inverse as f64);

                write_f32(
                    frame_ptr + 0x24,
                    platform::fsubs(ox as f64, platform::fmuls(nx as f64, scale as f64) as f64),
                );
                write_f32(
                    frame_ptr + 0x28,
                    platform::fsubs(oy as f64, platform::fmuls(ny as f64, scale as f64) as f64),
                );
                write_f32(
                    frame_ptr + 0x2C,
                    platform::fsubs(oz as f64, platform::fmuls(nz as f64, scale as f64) as f64),
                );
                write_f32(frame_ptr + 0x30, ox);
                write_f32(frame_ptr + 0x34, oy);
                write_f32(frame_ptr + 0x38, oz);

                let limit = read_f32(crate::boot::entry::SDA1_BASE - 0x5B98);
                let chosen = if alpha < limit { alpha } else { limit };
                let quantized = platform::fmuls(6.0, chosen as f64) as i32 as u32;
                let index = quantized & 0xFF;
                if index != 0 {
                    if (color_index & 0xFF) != index {
                        color_index = quantized;
                        platform::call2(0x801C_57A0, index, 5);
                        platform::call6(0x8029_BAB0, this, current, context, arg4, first_pass, 1);
                    } else {
                        platform::call6(0x8029_BAB0, this, current, context, arg4, first_pass, 0);
                    }
                    first_pass = 0;
                    platform::call3(0x801C_5570, 168, 0, 2);
                    write_f32(0xCC00_8000, read_f32(frame_ptr + 0x30));
                    write_f32(0xCC00_8000, read_f32(frame_ptr + 0x34));
                    write_f32(0xCC00_8000, read_f32(frame_ptr + 0x38));
                    if zero_flag {
                        write_f32(0xCC00_8000, 0.0);
                        write_f32(0xCC00_8000, 0.0);
                    }
                    write_f32(0xCC00_8000, read_f32(frame_ptr + 0x24));
                    write_f32(0xCC00_8000, read_f32(frame_ptr + 0x28));
                    write_f32(0xCC00_8000, read_f32(frame_ptr + 0x2C));
                    if zero_flag {
                        write_f32(0xCC00_8000, 0.0);
                        write_f32(0xCC00_8000, 1.0);
                    }
                }
            }
        }
        current = platform::call2(advance, arg5, current);
    }
}

// ---------------------------------------------------------------------------
// 0x8026E2B0 - NW4R MML sequence parser step
// ---------------------------------------------------------------------------

/// Parses and dispatches one MML sequence command (note or control event) from
/// `track`'s stream cursor at `+0x20`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026E2B0`.
/// - Address: `0x8026E2B0`, extent `1676` bytes, ending at `bclr 20,0` at
///   `0x8026E938`; the next start is `0x8026E940`.
/// - Table: unreferenced `.text` start (no pointer-table slot).
/// - Observed: `stwu r1,-0x30`; reads opcode bytes through `[track+0x20]`,
///   handles `0xA2` conditional prefix (`[track+0x24]`), `0xA3..0xA5` second
///   argument prefixes and `0xA0..0xA1` first argument overrides; notes
///   (`<0x80`) read velocity and length via `0x8026F2D0`, add signed
///   `[track+0x8C]` clamped to `0..=127`, call vtable `+0x0C` when
///   `[track+0x48]==0 && do_note_on!=0`, and update `[track+0x44]`/`+0x4A`
///   when `[track+0x25]!=0`; control opcodes (`>=0x80`) decode `0x80`/`0x81`/
///   `0x88`/`0x89`/`0x8A`, `0xB0..0xDF`, `0x90..0x9F`, `0xE0..0xEF`, and
///   `0xF0..0xFF` (`0xFE` skips 2 bytes, `0xFF` returns `1`, `0xF0` decodes
///   extended `0x8x`/`0x9x`/`0xEx` sub-commands and falls through to the
///   vtable `+0x08` dispatch).
///
/// # Arguments
/// * `this` - parser instance whose vtable provides `+0x08` (`CommandProc`)
///   and `+0x0C` (`NoteOnCommandProc`) (`r3`).
/// * `track` - sequence track holding the stream cursor at `+0x20` and player
///   pointer at `+0xC4` (`r4`).
/// * `do_note_on` - non-zero to emit note-on calls (`r5`).
///
/// # Returns
/// `1` on an executed `0xFF` (end-of-track) opcode, `0` otherwise.
///
/// # Safety
/// `this`, `track`, `[track+0x20]` and `[track+0xC4]` must be valid guest
/// addresses.
///
/// # Confidence
/// medium - every stream read, prefix override, branch, clamp and virtual call
/// is literal from the disassembly.
pub unsafe fn parse_sequence_command_8026e2b0(this: u32, track: u32, do_note_on: u32) -> u32 {
    let track_view = Obj8026e2b0::at(track as usize);
    let player = track_view.player();
    let mut second_arg_type = 0u32;
    let mut use_alt_arg = false;
    let mut alt_arg_type = 0u32;
    let mut exec_flag = 1u32;

    let ptr0 = track_view.stream_cursor();
    track_view.set_stream_cursor(ptr0.wrapping_add(1));
    let mut cmd = read_u8(ptr0 as usize) as u32;

    if cmd == 0xA2 {
        let cond = track_view.conditional() as u32;
        let ptr = track_view.stream_cursor();
        track_view.set_stream_cursor(ptr.wrapping_add(1));
        cmd = read_u8(ptr as usize) as u32;
        exec_flag = if cond != 0 { 1 } else { 0 };
    }

    if cmd == 0xA3 {
        let ptr = track_view.stream_cursor();
        second_arg_type = 2;
        track_view.set_stream_cursor(ptr.wrapping_add(1));
        cmd = read_u8(ptr as usize) as u32;
    } else if cmd == 0xA4 {
        let ptr = track_view.stream_cursor();
        second_arg_type = 4;
        track_view.set_stream_cursor(ptr.wrapping_add(1));
        cmd = read_u8(ptr as usize) as u32;
    } else if cmd == 0xA5 {
        let ptr = track_view.stream_cursor();
        second_arg_type = 5;
        track_view.set_stream_cursor(ptr.wrapping_add(1));
        cmd = read_u8(ptr as usize) as u32;
    }

    if cmd == 0xA0 {
        let ptr = track_view.stream_cursor();
        alt_arg_type = 4;
        use_alt_arg = true;
        track_view.set_stream_cursor(ptr.wrapping_add(1));
        cmd = read_u8(ptr as usize) as u32;
    } else if cmd == 0xA1 {
        let ptr = track_view.stream_cursor();
        alt_arg_type = 5;
        use_alt_arg = true;
        track_view.set_stream_cursor(ptr.wrapping_add(1));
        cmd = read_u8(ptr as usize) as u32;
    }

    if (cmd & 0x80) == 0 {
        let ptr = track_view.stream_cursor();
        track_view.set_stream_cursor(ptr.wrapping_add(1));
        let velocity = read_u8(ptr as usize) as u32;
        let arg_type = if use_alt_arg { alt_arg_type } else { 3 };
        let length = platform::call5(
            0x8026_F2D0,
            this,
            track.wrapping_add(0x20),
            player,
            track,
            arg_type,
        );
        let transpose = track_view.transpose() as i8 as i32;
        let key_sum = (cmd as i32).wrapping_add(transpose);
        if exec_flag == 0 {
            return 0;
        }
        let key = if key_sum > 127 {
            127u32
        } else if key_sum < 0 {
            0u32
        } else {
            key_sum as u32
        };
        if track_view.mute() == 0 && do_note_on != 0 {
            let note_len = if (length as i32) > 0 {
                length
            } else {
                0xFFFF_FFFF
            };
            let vtable = read_u32(this as usize);
            let tie_flag = track_view.unk_26() as u32;
            let fn_ptr = read_u32(vtable as usize + 0x0C) as usize;
            platform::call6(fn_ptr, this, track, key, velocity, note_len, tie_flag);
        }
        if track_view.unk_25() != 0 {
            track_view.set_unk_44(length);
            if length == 0 {
                track_view.set_unk_4a(1);
            }
        }
        return 0;
    }

    let mut arg1 = 0u32;
    let mut arg2 = 0u32;
    let high_nibble = cmd & 0xF0;

    match high_nibble {
        0x80 => match cmd {
            0x80 => {
                let arg_type = if use_alt_arg { alt_arg_type } else { 3 };
                let val = platform::call5(
                    0x8026_F2D0,
                    this,
                    track.wrapping_add(0x20),
                    player,
                    track,
                    arg_type,
                );
                if exec_flag != 0 {
                    track_view.set_unk_44(val);
                }
            }
            0x81 => {
                let arg_type = if use_alt_arg { alt_arg_type } else { 3 };
                let val = platform::call5(
                    0x8026_F2D0,
                    this,
                    track.wrapping_add(0x20),
                    player,
                    track,
                    arg_type,
                );
                if exec_flag != 0 {
                    let vtable = read_u32(this as usize);
                    let fn_ptr = read_u32(vtable as usize + 0x08) as usize;
                    platform::call5(fn_ptr, this, track, cmd, val, 0);
                }
            }
            0x88 => {
                let p0 = track_view.stream_cursor();
                let p1 = p0.wrapping_add(1);
                track_view.set_stream_cursor(p1);
                let b0 = read_u8(p0 as usize) as u32;
                let p2 = p1.wrapping_add(1);
                track_view.set_stream_cursor(p2);
                let b1 = read_u8(p1 as usize) as u32;
                let p3 = p2.wrapping_add(1);
                track_view.set_stream_cursor(p3);
                let b2 = read_u8(p2 as usize) as u32;
                let p4 = p3.wrapping_add(1);
                track_view.set_stream_cursor(p4);
                let b3 = read_u8(p3 as usize) as u32;
                let offset24 = (b1 << 16) | (b2 << 8) | b3;
                if exec_flag != 0 {
                    let vtable = read_u32(this as usize);
                    let fn_ptr = read_u32(vtable as usize + 0x08) as usize;
                    platform::call5(fn_ptr, this, track, cmd, b0, offset24);
                }
            }
            0x89 | 0x8A => {
                let p0 = track_view.stream_cursor();
                let p1 = p0.wrapping_add(1);
                track_view.set_stream_cursor(p1);
                let b0 = read_u8(p0 as usize) as u32;
                let p2 = p1.wrapping_add(1);
                track_view.set_stream_cursor(p2);
                let b1 = read_u8(p1 as usize) as u32;
                let p3 = p2.wrapping_add(1);
                track_view.set_stream_cursor(p3);
                let b2 = read_u8(p2 as usize) as u32;
                let offset24 = (b0 << 16) | (b1 << 8) | b2;
                if exec_flag != 0 {
                    let vtable = read_u32(this as usize);
                    let fn_ptr = read_u32(vtable as usize + 0x08) as usize;
                    platform::call5(fn_ptr, this, track, cmd, offset24, 0);
                }
            }
            _ => {}
        },
        0xB0 | 0xC0 | 0xD0 => {
            let arg_type = if use_alt_arg { alt_arg_type } else { 1 };
            let val1 = platform::call5(
                0x8026_F2D0,
                this,
                track.wrapping_add(0x20),
                player,
                track,
                arg_type,
            );
            if second_arg_type != 0 {
                arg2 = platform::call5(
                    0x8026_F2D0,
                    this,
                    track.wrapping_add(0x20),
                    player,
                    track,
                    second_arg_type,
                );
            }
            if exec_flag != 0 {
                let a1 = if cmd.wrapping_sub(0xC3) <= 1 {
                    (val1 as u8 as i8 as i32) as u32
                } else {
                    val1 & 0xFF
                };
                let vtable = read_u32(this as usize);
                let fn_ptr = read_u32(vtable as usize + 0x08) as usize;
                platform::call5(fn_ptr, this, track, cmd, a1, arg2);
            }
        }
        0x90 => {
            if exec_flag != 0 {
                let vtable = read_u32(this as usize);
                let fn_ptr = read_u32(vtable as usize + 0x08) as usize;
                platform::call5(fn_ptr, this, track, cmd, 0, 0);
            }
        }
        0xE0 => {
            let arg_type = if use_alt_arg { alt_arg_type } else { 2 };
            let val1 = platform::call5(
                0x8026_F2D0,
                this,
                track.wrapping_add(0x20),
                player,
                track,
                arg_type,
            );
            if exec_flag != 0 {
                let vtable = read_u32(this as usize);
                let fn_ptr = read_u32(vtable as usize + 0x08) as usize;
                platform::call5(fn_ptr, this, track, cmd, (val1 as i16 as i32) as u32, 0);
            }
        }
        0xF0 => {
            if cmd == 0xFE {
                let ptr = track_view.stream_cursor();
                track_view.set_stream_cursor(ptr.wrapping_add(2));
            } else if cmd == 0xFF {
                if exec_flag != 0 {
                    return 1;
                }
            } else {
                if cmd == 0xF0 {
                    let ptr = track_view.stream_cursor();
                    track_view.set_stream_cursor(ptr.wrapping_add(1));
                    let sub = read_u8(ptr as usize) as u32;
                    let sub_hi = sub & 0xF0;
                    if sub_hi == 0xE0 {
                        let arg_type = if use_alt_arg { alt_arg_type } else { 2 };
                        let val = platform::call5(
                            0x8026_F2D0,
                            this,
                            track.wrapping_add(0x20),
                            player,
                            track,
                            arg_type,
                        );
                        arg1 = val & 0xFFFF;
                        if exec_flag != 0 {
                            let vtable = read_u32(this as usize);
                            let fn_ptr = read_u32(vtable as usize + 0x08) as usize;
                            platform::call5(
                                fn_ptr,
                                this,
                                track,
                                (cmd << 8).wrapping_add(sub),
                                arg1,
                                0,
                            );
                        }
                    } else if sub_hi == 0x80 || sub_hi == 0x90 {
                        let p2 = track_view.stream_cursor();
                        track_view.set_stream_cursor(p2.wrapping_add(1));
                        arg1 = read_u8(p2 as usize) as u32;
                        let arg_type = if use_alt_arg { alt_arg_type } else { 2 };
                        let val = platform::call5(
                            0x8026_F2D0,
                            this,
                            track.wrapping_add(0x20),
                            player,
                            track,
                            arg_type,
                        );
                        arg2 = (val as i16 as i32) as u32;
                        if exec_flag != 0 {
                            let vtable = read_u32(this as usize);
                            let fn_ptr = read_u32(vtable as usize + 0x08) as usize;
                            platform::call5(
                                fn_ptr,
                                this,
                                track,
                                (cmd << 8).wrapping_add(sub),
                                arg1,
                                arg2,
                            );
                        }
                    }
                }
                if exec_flag != 0 {
                    let vtable = read_u32(this as usize);
                    let fn_ptr = read_u32(vtable as usize + 0x08) as usize;
                    platform::call5(fn_ptr, this, track, cmd, arg1, arg2);
                }
            }
        }
        _ => {}
    }

    0
}

// ---------------------------------------------------------------------------
// 0x8026E940 - NW4R MML command processor
// ---------------------------------------------------------------------------

/// Executes a decoded MML command (standard `0x81..=0xFD` via jump table at
/// `0x8034ECD8`, or extended `0xF0xx` variable/comparison/callback opcodes) on
/// `track` and its owning player at `[track+0xC4]`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026E940`.
/// - Address: `0x8026E940`, extent `2404` bytes, ending at `bclr 20,0` at
///   `0x8026F2A0`; the next start is `0x8026F2B0`.
/// - Table: data-ref site `0x8034EED8` (vtable slot for `CommandProc`).
/// - Observed: `stwu r1,-0x40`; `command <= 0xFF` indexes the 125-entry jump
///   table at `0x8034ECD8` for `command - 129` covering program/bank, track
///   open/jump/call/return/loop stack (`+0x24` depth, 3 slots at `+0x0C`),
///   volume/pan/pitch/surround ramps (`0xC0`/`0xC1`/`0xC4`/`0xD7`), LFO and
///   filter/envelope parameters, `0xD6` debug `printvar` (`0x8015F730`), and
///   tempo (`0xE1` clamped to `0..=1023`); `0x100..=0xFFFF` resolves a track
///   or player variable (`0x80271CE0`/`0x80273DB0`) for `0x80..0x8B` arithmetic
///   and `0x90..0x95` signed comparisons writing `[track+0x24]`, plus `0xE0`
///   calling `0x80271910`.
///
/// # Arguments
/// * `_this` - parser instance (`r3`, unused).
/// * `track` - sequence track (`r4`; parser parameter block starts at `+0x1C`).
/// * `command` - decoded MML opcode (`r5`).
/// * `arg1` - first command operand (`r6`).
/// * `arg2` - second command operand (`r7`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `track` and `[track+0xC4]` must be valid guest addresses.
///
/// # Confidence
/// medium - every jump-table target, ramp calculation, `.sdata2` constant and
/// extended variable opcode is literal from the disassembly.
pub unsafe fn execute_sequence_command_8026e940(_this: u32, track: u32, command: u32, arg1: u32, arg2: u32) {
    let track_view = Obj8026e2b0::at(track as usize);
    let player = track_view.player();
    let player_view = Obj8026e940Player::at(player as usize);
    let param = track.wrapping_add(0x1C) as usize;
    let param_view = Obj8026e940Param::at(param);

    if command <= 0xFF {
        match command {
            0x81 => {
                if (arg1 as i32) < 0x1_0000 {
                    param_view.set_unk_38(arg1 & 0xFFFF);
                }
            }
            0x88 => {
                let sub_track = platform::call2(0x8027_1B90, player, arg1);
                if sub_track != 0 && sub_track != track {
                    platform::call1(0x8027_3100, sub_track);
                    let base = param_view.base();
                    platform::call3(0x8027_30D0, sub_track, base, arg2);
                    platform::call1(0x8027_30E0, sub_track);
                }
            }
            0x89 => {
                let base = param_view.base();
                param_view.set_cursor(base.wrapping_add(arg1));
            }
            0x8A => {
                let depth = param_view.depth() as u32;
                if depth < 3 {
                    let slot = param.wrapping_add((depth << 3) as usize);
                    let cur = param_view.cursor();
                    Obj8026e940Slot::at(slot).set_saved_cursor(cur);
                    Obj8026e940Slot::at(slot).set_in_use(0);
                    let d2 = param_view.depth();
                    let base = param_view.base();
                    param_view.set_depth(d2.wrapping_add(1));
                    param_view.set_cursor(base.wrapping_add(arg1));
                }
            }
            0xB0 => player_view.set_unk_ea(arg1 as u8),
            0xB1 => param_view.set_unk_78((arg1 & 0xFF) as u16),
            0xB2 => {
                let flag = if arg1 != 0 { 1u8 } else { 0u8 };
                param_view.set_unk_b(flag);
                if flag != 0 {
                    platform::call2(0x8027_3430, track, 0xFFFF_FFFF);
                    platform::call1(0x8027_3AE0, track);
                }
            }
            0xB3 => param_view.set_unk_6d(arg1 as u8),
            0xB4 => param_view.set_unk_7e(arg1 as u8),
            0xB5 => {
                let v = (arg1 as i32) as f32;
                param_view.set_unk_84((v as f64 / 127.0_f32 as f64) as f32);
            }
            0xC0 => {
                let dur = param_view.unk_5c() as i16 as i32;
                let cnt = param_view.unk_5e() as i16 as i32;
                let cur = if cnt < dur {
                    let a = param_view.unk_5a() as i8 as i32;
                    let b = param_view.unk_5b() as i8 as i32;
                    a.wrapping_add(cnt.wrapping_mul(b.wrapping_sub(a)).wrapping_div(dur)) as u8
                } else {
                    param_view.unk_5b()
                };
                param_view.set_unk_5a(cur);
                param_view.set_unk_5b(arg1.wrapping_sub(64) as u8);
                param_view.set_unk_5c(arg2 as u16);
                param_view.set_unk_5e(0);
            }
            0xC1 => {
                let dur = param_view.unk_56() as i16 as i32;
                let cnt = param_view.unk_58() as i16 as i32;
                let cur = if cnt < dur {
                    let a = param_view.unk_54() as i32;
                    let b = param_view.unk_55() as i32;
                    a.wrapping_add(cnt.wrapping_mul(b.wrapping_sub(a)).wrapping_div(dur)) as u8
                } else {
                    param_view.unk_55()
                };
                param_view.set_unk_54(cur);
                param_view.set_unk_55(arg1 as u8);
                param_view.set_unk_56(arg2 as u16);
                param_view.set_unk_58(0);
            }
            0xC2 => player_view.set_unk_e8(arg1 as u8),
            0xC3 => param_view.set_unk_70(arg1 as u8),
            0xC4 => {
                let dur = param_view.unk_68() as i16 as i32;
                let cnt = param_view.unk_6a() as i16 as i32;
                let cur = if cnt < dur {
                    let a = param_view.unk_66() as i8 as i32;
                    let b = param_view.unk_67() as i8 as i32;
                    a.wrapping_add(cnt.wrapping_mul(b.wrapping_sub(a)).wrapping_div(dur)) as u8
                } else {
                    param_view.unk_67()
                };
                param_view.set_unk_66(cur);
                param_view.set_unk_67(arg1 as u8);
                param_view.set_unk_68(arg2 as u16);
                param_view.set_unk_6a(0);
            }
            0xC5 => param_view.set_unk_6e(arg1 as u8),
            0xC6 => param_view.set_unk_71(arg1 as u8),
            0xC7 => param_view.set_unk_9(if arg1 != 0 { 1 } else { 0 }),
            0xC8 => {
                param_view.set_unk_a(if arg1 != 0 { 1 } else { 0 });
                platform::call2(0x8027_3430, track, 0xFFFF_FFFF);
                platform::call1(0x8027_3AE0, track);
            }
            0xC9 => {
                let t = param_view.unk_70();
                param_view.set_unk_2f(1);
                param_view.set_unk_72((arg1 as u8).wrapping_add(t));
            }
            0xCA => {
                let v = (arg1 & 0xFF) as f32;
                param_view.set_unk_3c(platform::fmuls(v as f64, 0.0078125_f32 as f64));
            }
            0xCB => {
                let v = (arg1 & 0xFF) as f32;
                param_view.set_unk_40(platform::fmuls(0.390625_f32 as f64, v as f64));
            }
            0xCC => param_view.set_unk_4c(arg1 as u8),
            0xCD => param_view.set_unk_48(arg1 as u8),
            0xCE => param_view.set_unk_2f(if arg1 != 0 { 1 } else { 0 }),
            0xCF => param_view.set_unk_73(arg1 as u8),
            0xD0 => param_view.set_unk_74(arg1 as u8),
            0xD1 => param_view.set_unk_75(arg1 as u8),
            0xD2 => param_view.set_unk_76(arg1 as u8),
            0xD3 => param_view.set_unk_77(arg1 as u8),
            0xD4 => {
                let depth = param_view.depth() as u32;
                if depth < 3 {
                    let slot = param.wrapping_add((depth << 3) as usize);
                    let cur = param_view.cursor();
                    Obj8026e940Slot::at(slot).set_saved_cursor(cur);
                    Obj8026e940Slot::at(slot).set_repeat_count(arg1 as u8);
                    Obj8026e940Slot::at(slot).set_in_use(1);
                    let d2 = param_view.depth();
                    param_view.set_depth(d2.wrapping_add(1));
                }
            }
            0xD5 => param_view.set_unk_6c(arg1 as u8),
            0xD6 => {
                if read_u8(0x8042_AD18) != 0 {
                    let var_ptr = if (arg1 as i32) < 32 {
                        platform::call2(0x8027_1CE0, player, arg1)
                    } else if (arg1 as i32) < 48 {
                        platform::call2(0x8027_3DB0, track, arg1.wrapping_sub(32))
                    } else {
                        0
                    };
                    let local_idx = if (arg1 as i32) >= 32 {
                        arg1.wrapping_sub(32)
                    } else if (arg1 as i32) >= 16 {
                        arg1.wrapping_sub(16)
                    } else {
                        arg1
                    };
                    let prefix = if (arg1 as i32) >= 32 {
                        0x8042_9A58u32
                    } else if (arg1 as i32) >= 16 {
                        0x8042_9A5Cu32
                    } else {
                        0x8042_9A60u32
                    };
                    let val = read_u16(var_ptr as usize) as i16 as i32 as u32;
                    let track_no = track_view.unk_4() as u32;
                    platform::call7(
                        0x8015_F730,
                        0x8034_ECB0,
                        player,
                        track_no,
                        prefix,
                        local_idx,
                        arg1,
                        val,
                    );
                }
            }
            0xD7 => {
                let dur = param_view.unk_62() as i16 as i32;
                let cnt = param_view.unk_64() as i16 as i32;
                let cur = if cnt < dur {
                    let a = param_view.unk_60() as i8 as i32;
                    let b = param_view.unk_61() as i8 as i32;
                    a.wrapping_add(cnt.wrapping_mul(b.wrapping_sub(a)).wrapping_div(dur)) as u8
                } else {
                    param_view.unk_61()
                };
                param_view.set_unk_60(cur);
                param_view.set_unk_61(arg1 as u8);
                param_view.set_unk_62(arg2 as u16);
                param_view.set_unk_64(0);
            }
            0xD8 => {
                let v = (arg1.wrapping_sub(64) as i32) as f32;
                param_view.set_unk_80(platform::fmuls(v as f64, 0.015625_f32 as f64));
            }
            0xD9 => param_view.set_unk_7b(arg1 as u8),
            0xDA => param_view.set_unk_7c(arg1 as u8),
            0xDB => param_view.set_unk_7a(arg1 as u8),
            0xDC => param_view.set_unk_6f(arg1.wrapping_sub(64) as u8),
            0xDD => {
                platform::call2(0x8027_3C40, track, arg1);
            }
            0xDE => param_view.set_unk_7d(arg1 as u8),
            0xDF => param_view.set_unk_30(if (arg1 & 0xFF) >= 64 { 1 } else { 0 }),
            0xE0 => param_view.set_unk_44(arg1.wrapping_mul(5)),
            0xE1 => {
                let clamped = if (arg1 as i32) > 1023 {
                    1023
                } else if (arg1 as i32) < 0 {
                    0
                } else {
                    arg1 as i32
                };
                player_view.set_unk_ec(clamped as u16);
            }
            0xE3 => {
                let v = (arg1 as i32) as f32;
                param_view.set_unk_50(platform::fmuls(v as f64, 0.015625_f32 as f64));
            }
            0xFB => {
                param_view.set_unk_74(255);
                param_view.set_unk_75(255);
                param_view.set_unk_76(255);
                param_view.set_unk_77(255);
                param_view.set_unk_78(255);
            }
            0xFC => {
                let depth = param_view.depth() as u32;
                if depth != 0 {
                    let prev = depth.wrapping_sub(1);
                    let slot = param.wrapping_add((prev << 3) as usize);
                    if Obj8026e940Slot::at(slot).in_use() != 0 {
                        let mut count = Obj8026e940Slot::at(slot).repeat_count();
                        if count != 0 {
                            count = count.wrapping_sub(1);
                            if count == 0 {
                                param_view.set_depth(prev as u8);
                                return;
                            }
                        }
                        Obj8026e940Slot::at(slot).set_repeat_count(count);
                        let target = Obj8026e940Slot::at(slot).saved_cursor();
                        param_view.set_cursor(target);
                    }
                }
            }
            0xFD => {
                let mut found = 0usize;
                while param_view.depth() != 0 {
                    let prev = param_view.depth().wrapping_sub(1);
                    param_view.set_depth(prev);
                    let slot = param.wrapping_add(((prev as u32) << 3) as usize);
                    if Obj8026e940Slot::at(slot).in_use() == 0 {
                        found = slot.wrapping_add(0x0C);
                        break;
                    }
                }
                if found != 0 {
                    param_view.set_cursor(Obj8026e940Slot::at(found).unk_4());
                }
            }
            _ => {}
        }
        return;
    }

    if command > 0xFFFF {
        return;
    }

    let sub = command & 0xFF;
    let sub_hi = command & 0xF0;
    let mut var_ptr = 0u32;
    if sub_hi == 0x80 || sub_hi == 0x90 {
        var_ptr = if (arg1 as i32) < 32 {
            platform::call2(0x8027_1CE0, player, arg1)
        } else if (arg1 as i32) < 48 {
            platform::call2(0x8027_3DB0, track, arg1.wrapping_sub(32))
        } else {
            0
        };
        if var_ptr == 0 {
            return;
        }
    }

    let vp = var_ptr as usize;
    match sub {
        0x80 => write_u16(vp, arg2 as u16),
        0x81 => {
            let v = read_u16(vp) as i16 as i32;
            write_u16(vp, v.wrapping_add(arg2 as i32) as u16);
        }
        0x82 => {
            let v = read_u16(vp) as i16 as i32;
            write_u16(vp, v.wrapping_sub(arg2 as i32) as u16);
        }
        0x83 => {
            let v = read_u16(vp) as i16 as i32;
            write_u16(vp, v.wrapping_mul(arg2 as i32) as u16);
        }
        0x84 => {
            if arg2 != 0 {
                let v = read_u16(vp) as i16 as i32;
                write_u16(vp, v.wrapping_div(arg2 as i32) as u16);
            }
        }
        0x85 => {
            let v = read_u16(vp) as i16 as i32;
            let res = if (arg2 as i32) >= 0 {
                if (arg2 & 0x20) != 0 {
                    0
                } else {
                    (v as u32).wrapping_shl(arg2 & 0x1F) as i32
                }
            } else {
                let sh = 0u32.wrapping_sub(arg2);
                if (sh & 0x20) != 0 {
                    v >> 31
                } else {
                    v >> (sh & 0x1F)
                }
            };
            write_u16(vp, res as u16);
        }
        0x86 => {
            let mut neg = false;
            let mut bound = arg2 as i32;
            if bound < 0 {
                bound = (bound.wrapping_neg() as i16) as i32;
                neg = true;
            }
            let rnd = platform::guest_fn!(0x8028_3A30usize, fn() -> u32)();
            let mut val = (((rnd & 0xFFFF) as i32).wrapping_mul(bound.wrapping_add(1))) >> 16;
            if neg {
                val = val.wrapping_neg();
            }
            write_u16(vp, val as u16);
        }
        0x87 => {
            let v = read_u16(vp) as i16 as i32;
            write_u16(vp, (v & arg2 as i32) as u16);
        }
        0x88 => {
            let v = read_u16(vp) as i16 as i32;
            write_u16(vp, (v | arg2 as i32) as u16);
        }
        0x89 => {
            let v = read_u16(vp) as i16 as i32;
            write_u16(vp, (v ^ arg2 as i32) as u16);
        }
        0x8A => write_u16(vp, (!(arg2 & 0xFFFF)) as u16),
        0x8B => {
            if arg2 != 0 {
                let v = read_u16(vp) as i16 as i32;
                let q = v.wrapping_div(arg2 as i32);
                write_u16(vp, v.wrapping_sub(q.wrapping_mul(arg2 as i32)) as u16);
            }
        }
        0x90 => {
            let v = read_u16(vp) as i16 as i32;
            param_view.set_unk_8(u8::from(v == arg2 as i32));
        }
        0x91 => {
            let v = read_u16(vp) as i16 as i32;
            param_view.set_unk_8(u8::from(v >= arg2 as i32));
        }
        0x92 => {
            let v = read_u16(vp) as i16 as i32;
            param_view.set_unk_8(u8::from(v > arg2 as i32));
        }
        0x93 => {
            let v = read_u16(vp) as i16 as i32;
            param_view.set_unk_8(u8::from(v <= arg2 as i32));
        }
        0x94 => {
            let v = read_u16(vp) as i16 as i32;
            param_view.set_unk_8(u8::from(v < arg2 as i32));
        }
        0x95 => {
            let v = read_u16(vp) as i16 as i32;
            param_view.set_unk_8(u8::from(v != arg2 as i32));
        }
        0xE0 => {
            platform::call3(0x8027_1910, player, arg1 & 0xFFFF, track);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x80297980 - NW4R ef::EmitterFormDisc::Emission
// ---------------------------------------------------------------------------

/// Emits `count` particles from a disc emitter form into `manager`, computing
/// radial positions, velocities and per-particle scale factors.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80297980`.
/// - Address: `0x80297980`, extent `1332` bytes, ending at `bclr 20,0` at
///   `0x80297EB0`; the next start is `0x80297EC0`.
/// - Table: data-ref site `0x8034F670` (vtable slot for disc emission).
/// - Observed: `stwu r1,-0x1A0`; guards `count < 1`; clamps `params[0]` and
///   optional `params[4]` (when `(flags & 0x02000000) == 0`) to `f32::EPSILON`;
///   picks `angle_base` from `params[2]` (`flags & 0x00040000`) or LCG
///   `[emitter+0xEC]` (`*0x343FD + 0x269EC3`); computes uniform angular step
///   via `0x802E8614` (`fmod`) when `flags & 0x00020000` is set; per particle
///   samples radius (with `0x80237BA0` inverse-sqrt when `flags & 0x01000000`),
///   evaluates `0x802961E0` (sin/cos) and optional `0x80296160` diffusion,
///   calls `0x80296820` and `0x80296CE0`, and dispatches `manager` vtable
///   `[+0x1C]+0x14`.
///
/// # Arguments
/// * `this` - disc emitter-form object (`r3`).
/// * `emitter` - emitter state holding RNG seed at `+0xEC` (`r4`).
/// * `manager` - particle manager owning vtable at `+0x1C` (`r5`).
/// * `count` - number of particles to emit (`r6`).
/// * `flags` - emitter-form option bitmask (`r7`).
/// * `params` - float parameter array (`r8`).
/// * `life` - base particle lifetime (`r9`).
/// * `life_rnd` - lifetime randomness factor (`f1`).
/// * `matrix` - emitter transform matrix pointer (`r10`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, `emitter`, `manager`, `params` and `matrix` must be valid guest
/// pointers.
///
/// # Confidence
/// medium - every flag test, LCG step, `.sdata2` constant, stack vector and
/// callee invocation is literal from the disassembly.
pub unsafe fn emit_disc_form_records_80297980(
    this: u32,
    emitter: u32,
    manager: u32,
    count: i32,
    flags: u32,
    params: u32,
    life: u32,
    life_rnd: f32,
    matrix: u32,
) {
    let params_view = Obj80297980::at(params as usize);
    let emitter_view = Obj802972f0Emitter::at(emitter as usize);
    let manager_view = Obj802972f0Target::at(manager as usize);
    if count < 1 {
        return;
    }

    let frame = GuestLocal::at_frame_unwritten(0x08, [0u32; 23]);
    let frame_base = (frame.as_mut_ptr() as usize).wrapping_sub(0x08);

    let mut size_x = params_view.unk_0();
    if !(size_x.abs() > f32::EPSILON) {
        size_x = f32::EPSILON;
    }
    let size_z = if (flags & 0x0200_0000) != 0 {
        size_x
    } else {
        let mut sz = params_view.unk_10();
        if !(sz.abs() > f32::EPSILON) {
            sz = f32::EPSILON;
        }
        sz
    };

    let mut angle_offset = 0.0_f32;
    let mut angle_step = 0.0_f32;
    let angle_base = if (flags & 0x0004_0000) != 0 {
        params_view.unk_8()
    } else {
        let seed = emitter_view.rng_seed()
            .wrapping_mul(0x0003_43FD)
            .wrapping_add(0x0026_9EC3);
        emitter_view.set_rng_seed(seed);
        let r01 = (((seed >> 16) as f32) as f64 / 65536.0_f32 as f64) as f32;
        let pi = f32::from_bits(0x4049_0FDB);
        platform::fmuls(2.0_f32 as f64, platform::fmuls(pi as f64, r01 as f64) as f64)
    };

    let evenly_spaced = (flags & 0x0002_0000) != 0;
    if evenly_spaced {
        let span = platform::fsubs(
            params_view.unk_c() as f64,
            params_view.unk_8() as f64,
        );
        let rem = platform::guest_fn!(0x802E_8614usize, fn(f64, f64) -> f64)(
            span as f64,
            6.2831854820251465_f64,
        ) as f32;
        let denom_u16 = emitter_view.unk_32();
        let s = platform::fsubs(
            params_view.unk_c() as f64,
            params_view.unk_8() as f64,
        );
        if rem < 0.0001917476038215682_f32 || rem > 6.282993793487549_f32 || denom_u16 == 1 {
            angle_step = (s as f64 / (denom_u16 as f32) as f64) as f32;
        } else {
            angle_step = (s as f64 / ((denom_u16 as i32 - 1) as f32) as f64) as f32;
        }
    }

    let fixed_density = (flags & 0x0100_0000) != 0;
    let mut i = 0i32;
    while i < count {
        let seed = emitter_view.rng_seed()
            .wrapping_mul(0x0003_43FD)
            .wrapping_add(0x0026_9EC3);
        emitter_view.set_rng_seed(seed);
        let inner_ratio = (params_view.unk_4() as f64 / 100.0_f32 as f64) as f32;
        let r_val = (((seed >> 16) as f32) as f64 / 65536.0_f32 as f64) as f32;

        let r = if fixed_density {
            let t = platform::fadds(
                r_val as f64,
                platform::fmuls(
                    platform::fsubs(1.0_f32 as f64, r_val as f64) as f64,
                    platform::fmuls(inner_ratio as f64, inner_ratio as f64) as f64,
                ) as f64,
            );
            if t <= 0.0_f32 {
                0.0_f32
            } else {
                let inv = platform::guest_fn!(0x8023_7BA0usize, fn(f32) -> f32)(t);
                let t2 = platform::fadds(
                    r_val as f64,
                    platform::fmuls(
                        platform::fsubs(1.0_f32 as f64, r_val as f64) as f64,
                        platform::fmuls(inner_ratio as f64, inner_ratio as f64) as f64,
                    ) as f64,
                );
                platform::fmuls(t2 as f64, inv as f64)
            }
        } else {
            platform::fadds(
                r_val as f64,
                platform::fmuls(
                    inner_ratio as f64,
                    platform::fsubs(1.0_f32 as f64, r_val as f64) as f64,
                ) as f64,
            )
        };

        if !evenly_spaced {
            let seed2 = emitter_view.rng_seed()
                .wrapping_mul(0x0003_43FD)
                .wrapping_add(0x0026_9EC3);
            emitter_view.set_rng_seed(seed2);
            let span = platform::fsubs(
                params_view.unk_c() as f64,
                params_view.unk_8() as f64,
            );
            let u = (((seed2 >> 16) as f32) as f64 / 65536.0_f32 as f64) as f32;
            angle_offset = platform::fmuls(span as f64, u as f64);
        }

        let theta = platform::fadds(angle_base as f64, angle_offset as f64);
        platform::guest_fn!(0x8029_61E0usize, fn(u32, u32, f32))(
            (frame_base + 0x0C) as u32,
            (frame_base + 0x08) as u32,
            theta,
        );
        let cos_t = read_f32(frame_base + 0x08);
        let sin_t = read_f32(frame_base + 0x0C);
        let neg_cos = -cos_t;

        write_f32(frame_base + 0x40, sin_t);
        write_f32(frame_base + 0x44, 0.0_f32);
        write_f32(frame_base + 0x48, neg_cos);
        write_f32(frame_base + 0x34, sin_t);
        write_f32(frame_base + 0x38, 0.0_f32);
        write_f32(frame_base + 0x3C, neg_cos);

        write_f32(
            frame_base + 0x58,
            platform::fmuls(size_x as f64, platform::fmuls(sin_t as f64, r as f64) as f64),
        );
        write_f32(frame_base + 0x5C, 0.0_f32);
        write_f32(
            frame_base + 0x60,
            platform::fmuls(size_z as f64, platform::fmuls(neg_cos as f64, r as f64) as f64),
        );

        let diffusion = emitter_view.diffusion();
        if diffusion == 0.0_f32 {
            write_f32(frame_base + 0x28, 0.0_f32);
            write_f32(frame_base + 0x2C, 1.0_f32);
            write_f32(frame_base + 0x30, 0.0_f32);
        } else {
            platform::guest_fn!(0x8029_6160usize, fn(u32, f32))(
                (frame_base + 0x28) as u32,
                platform::fmuls(r as f64, diffusion as f64),
            );
            let c = read_f32(frame_base + 0x08);
            let d0 = read_f32(frame_base + 0x28);
            let s = read_f32(frame_base + 0x0C);
            write_f32(frame_base + 0x28, platform::fmuls(d0 as f64, s as f64));
            write_f32(frame_base + 0x30, platform::fmuls((-c) as f64, d0 as f64));
        }

        platform::call7(
            0x8029_6820,
            this,
            (frame_base + 0x4C) as u32,
            emitter,
            (frame_base + 0x58) as u32,
            (frame_base + 0x28) as u32,
            (frame_base + 0x34) as u32,
            (frame_base + 0x40) as u32,
        );

        let seed3 = emitter_view.rng_seed()
            .wrapping_mul(0x0003_43FD)
            .wrapping_add(0x0026_9EC3);
        emitter_view.set_rng_seed(seed3);
        let scale_rnd = (((seed3 >> 16) as f32) as f64 / 65536.0_f32 as f64) as f32;

        for word in 0..6usize {
            let val = Obj80297980FrameBase::at(frame_base).unk_4c_by_4(word);
            Obj80297980FrameBase::at(frame_base).set_unk_10_by_4(word, val);
        }

        let part_life = platform::guest_fn!(0x8029_6CE0usize, fn(u32, u32, u32, f32) -> u32)(
            this, life, emitter, life_rnd,
        );
        let scale_param = emitter_view.unk_67() as i8 as i32 as f32;
        let size_factor = platform::fadds(
            1.0_f32 as f64,
            platform::fmuls(
                platform::fmuls(0.01_f32 as f64, scale_param as f64) as f64,
                scale_rnd as f64,
            ) as f64,
        );
        let vtable = manager_view.callback();
        let emit_fn = read_u32(vtable as usize + 0x14) as usize;
        platform::guest_fn!(
            emit_fn,
            fn(u32, u32, u32, u32, u32, u32, u32, u32, f32)
        )(
            manager,
            part_life & 0xFFFF,
            (frame_base + 0x1C) as u32,
            (frame_base + 0x10) as u32,
            matrix,
            emitter.wrapping_add(0xFC),
            emitter_view.unk_f8(),
            emitter_view.unk_e8() as u32,
            size_factor,
        );

        if evenly_spaced {
            angle_offset = platform::fadds(angle_offset as f64, angle_step as f64);
        }
        i = i.wrapping_add(1);
    }
}

// ---------------------------------------------------------------------------
// 0x80297EC0 - NW4R ef::EmitterFormSphere::Emission
// ---------------------------------------------------------------------------

/// Emits particles from a sphere emitter form into `manager`, supporting both
/// evenly spaced latitude-ring distribution (`4*count*count + 2` particles)
/// and random spherical distribution (`count` particles).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80297EC0`.
/// - Address: `0x80297EC0`, extent `2132` bytes, ending at `bclr 20,0` at
///   `0x80298710`; the next start is `0x80298720`.
/// - Table: data-ref site `0x8034F680` (vtable slot for sphere emission).
/// - Observed: `stwu r1,-0x220`; guards `count < 1`; scales `params[1]/100.0`,
///   clamps `params[0]` and optional `params[4]`/`params[5]` (when
///   `(flags & 0x02000000) == 0`) to `f32::EPSILON`; adds random `2*pi` offset
///   to `params[2]` when `(flags & 0x00040000) == 0`; when
///   `flags & 0x00020000` is set, walks `4*count*count + 2` ring samples using
///   `0x802E8614` (`fmod`), `0x802961E0`, `0x80296160`, `0x802960F0` and
///   `0x802E7FBC` (`cos`); otherwise loops `count` random samples using two
///   `0x802961E0` and two `0x802960F0` calls; both branches invoke
///   `0x80296820`, `0x80296CE0`, and `manager` vtable `[+0x1C]+0x14`.
///
/// # Arguments
/// * `this` - sphere emitter-form object (`r3`).
/// * `emitter` - emitter state holding RNG seed at `+0xEC` (`r4`).
/// * `manager` - particle manager owning vtable at `+0x1C` (`r5`).
/// * `count` - particle count or ring density parameter (`r6`).
/// * `flags` - emitter-form option bitmask (`r7`).
/// * `params` - float parameter array (`r8`).
/// * `life` - base particle lifetime (`r9`).
/// * `life_rnd` - lifetime randomness factor (`f1`).
/// * `matrix` - emitter transform matrix pointer (`r10`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, `emitter`, `manager`, `params` and `matrix` must be valid guest
/// pointers.
///
/// # Confidence
/// medium - every branch, ring counter step, LCG update, `.sdata2` constant
/// and callee invocation is literal from the disassembly.
pub unsafe fn emit_sphere_form_records_80297ec0(
    this: u32,
    emitter: u32,
    manager: u32,
    count: i32,
    flags: u32,
    params: u32,
    life: u32,
    life_rnd: f32,
    matrix: u32,
) {
    let params_view = Obj80297ec0::at(params as usize);
    let emitter_view = Obj802972f0Emitter::at(emitter as usize);
    let manager_view = Obj802972f0Target::at(manager as usize);
    if count < 1 {
        return;
    }

    let frame = GuestLocal::at_frame_unwritten(0x08, [0u32; 40]);
    let frame_base = (frame.as_mut_ptr() as usize).wrapping_sub(0x08);

    let inner_ratio = (params_view.unk_4() as f64 / 100.0_f32 as f64) as f32;
    let mut size_x = params_view.unk_0();
    if !(size_x.abs() > f32::EPSILON) {
        size_x = f32::EPSILON;
    }
    let (size_y, size_z) = if (flags & 0x0200_0000) != 0 {
        (size_x, size_x)
    } else {
        let mut sy = params_view.unk_10();
        if !(sy.abs() > f32::EPSILON) {
            sy = f32::EPSILON;
        }
        let mut sz = params_view.unk_14();
        if !(sz.abs() > f32::EPSILON) {
            sz = f32::EPSILON;
        }
        (sy, sz)
    };

    let pi = f32::from_bits(0x4049_0FDB);
    let half_pi = f32::from_bits(0x3FC9_0FDB);

    let mut angle_base = params_view.unk_8();
    if (flags & 0x0004_0000) == 0 {
        let seed = emitter_view.rng_seed()
            .wrapping_mul(0x0003_43FD)
            .wrapping_add(0x0026_9EC3);
        emitter_view.set_rng_seed(seed);
        let r01 = (((seed >> 16) as f32) as f64 / 65536.0_f32 as f64) as f32;
        let rnd = platform::fmuls(2.0_f32 as f64, platform::fmuls(pi as f64, r01 as f64) as f64);
        angle_base = platform::fadds(angle_base as f64, rnd as f64);
    }

    let fixed_density = (flags & 0x0100_0000) != 0;

    if (flags & 0x0002_0000) != 0 {
        let lat_rings = count.wrapping_mul(2).wrapping_add(1);
        let span = platform::fsubs(
            params_view.unk_c() as f64,
            params_view.unk_8() as f64,
        );
        let mut lat_idx = 0i32;
        let mut ring_size = 1i32;
        let mut ring_pos = 0i32;
        let rem = platform::guest_fn!(0x802E_8614usize, fn(f64, f64) -> f64)(
            span as f64,
            6.2831854820251465_f64,
        ) as f32;
        let wrap_full = rem < 0.0001917476038215682_f32 || rem > 6.282993793487549_f32;
        let total = count.wrapping_mul(count.wrapping_mul(4)).wrapping_add(2);
        let neg_size_y = -size_y;
        let shell_width = platform::fsubs(1.0_f32 as f64, inner_ratio as f64);
        let lat_denom = (lat_rings - 1) as f32;
        let mut ring_double = 0i32;
        let mut i = 0i32;

        while i < total {
            let phi = platform::fadds(
                half_pi as f64,
                platform::fmuls(
                    pi as f64,
                    ((lat_idx as f32) as f64 / lat_denom as f64) as f32 as f64,
                ) as f64,
            );
            let theta = if ring_size == 1 {
                angle_base
            } else if wrap_full {
                platform::fadds(
                    angle_base as f64,
                    platform::fmuls(
                        span as f64,
                        ((ring_pos as f32) as f64 / (ring_size as f32) as f64) as f32 as f64,
                    ) as f64,
                )
            } else {
                platform::fadds(
                    angle_base as f64,
                    platform::fmuls(
                        span as f64,
                        ((ring_pos as f32) as f64 / ((ring_size - 1) as f32) as f64) as f32 as f64,
                    ) as f64,
                )
            };

            ring_pos = ring_pos.wrapping_add(1);
            if ring_pos == ring_size {
                ring_double = ring_double.wrapping_add(2);
                ring_pos = 0;
                lat_idx = lat_idx.wrapping_add(1);
                if ring_double < lat_rings {
                    ring_size = if ring_size == 1 {
                        ring_size.wrapping_add(3)
                    } else {
                        ring_size.wrapping_add(4)
                    };
                } else {
                    ring_size = if ring_size == 4 {
                        1
                    } else {
                        ring_size.wrapping_sub(4)
                    };
                }
            }

            let seed = emitter_view.rng_seed()
                .wrapping_mul(0x0003_43FD)
                .wrapping_add(0x0026_9EC3);
            emitter_view.set_rng_seed(seed);
            let mut u = (((seed >> 16) as f32) as f64 / 65536.0_f32 as f64) as f32;
            if fixed_density {
                u = platform::fsubs(
                    1.0_f32 as f64,
                    platform::fmuls(u as f64, platform::fmuls(u as f64, u as f64) as f64) as f64,
                );
            }
            let r = platform::fadds(
                inner_ratio as f64,
                platform::fmuls(u as f64, shell_width as f64) as f64,
            );

            write_f32(frame_base + 0x7C, 0.0_f32);
            platform::guest_fn!(0x8029_61E0usize, fn(u32, u32, f32))(
                (frame_base + 0x78) as u32,
                (frame_base + 0x80) as u32,
                theta,
            );
            let sin_t = platform::fmuls(read_f32(frame_base + 0x78) as f64, -1.0_f32 as f64);
            write_f32(frame_base + 0x78, sin_t);
            platform::guest_fn!(0x8029_6160usize, fn(u32, f32))((frame_base + 0xA0) as u32, phi);

            let p_y = read_f32(frame_base + 0xA0);
            let p_r = read_f32(frame_base + 0xA4);
            let cos_t = read_f32(frame_base + 0x80);
            let rx = platform::fmuls(size_x as f64, r as f64);
            let ry = platform::fmuls(neg_size_y as f64, r as f64);
            let rz = platform::fmuls(size_z as f64, r as f64);

            write_f32(
                frame_base + 0x9C,
                platform::fmuls(sin_t as f64, platform::fmuls(p_r as f64, rx as f64) as f64),
            );
            write_f32(frame_base + 0xA0, platform::fmuls(p_y as f64, ry as f64));
            write_f32(
                frame_base + 0xA4,
                platform::fmuls(p_r as f64, platform::fmuls(cos_t as f64, rz as f64) as f64),
            );

            platform::call2(
                0x8029_60F0,
                (frame_base + 0x84) as u32,
                (frame_base + 0x9C) as u32,
            );

            let cos_phi =
                platform::guest_fn!(0x802E_7FBCusize, fn(f64) -> f64)(phi as f64) as f32;
            if cos_phi < 0.0_f32 {
                write_f32(frame_base + 0x78, -read_f32(frame_base + 0x78));
                write_f32(frame_base + 0x80, -read_f32(frame_base + 0x80));
            }

            platform::call7(
                0x8029_6820,
                this,
                (frame_base + 0x90) as u32,
                emitter,
                (frame_base + 0x9C) as u32,
                (frame_base + 0x84) as u32,
                (frame_base + 0x84) as u32,
                (frame_base + 0x78) as u32,
            );

            let seed2 = emitter_view.rng_seed()
                .wrapping_mul(0x0003_43FD)
                .wrapping_add(0x0026_9EC3);
            emitter_view.set_rng_seed(seed2);
            let scale_rnd = (((seed2 >> 16) as f32) as f64 / 65536.0_f32 as f64) as f32;

            for word in 0..6usize {
                let val = Obj80297ec0FrameBase::at(frame_base).unk_90_by_4(word);
                Obj80297ec0FrameBase::at(frame_base).set_unk_30_by_4(word, val);
            }

            let part_life = platform::guest_fn!(0x8029_6CE0usize, fn(u32, u32, u32, f32) -> u32)(
                this, life, emitter, life_rnd,
            );
            let scale_param = emitter_view.unk_67() as i8 as i32 as f32;
            let size_factor = platform::fadds(
                1.0_f32 as f64,
                platform::fmuls(
                    platform::fmuls(0.01_f32 as f64, scale_param as f64) as f64,
                    scale_rnd as f64,
                ) as f64,
            );
            let vtable = manager_view.callback();
            let emit_fn = read_u32(vtable as usize + 0x14) as usize;
            platform::guest_fn!(
                emit_fn,
                fn(u32, u32, u32, u32, u32, u32, u32, u32, f32)
            )(
                manager,
                part_life & 0xFFFF,
                (frame_base + 0x3C) as u32,
                (frame_base + 0x30) as u32,
                matrix,
                emitter.wrapping_add(0xFC),
                emitter_view.unk_f8(),
                emitter_view.unk_e8() as u32,
                size_factor,
            );

            i = i.wrapping_add(1);
        }
    } else {
        let mut i = 0i32;
        while i < count {
            let seed1 = emitter_view.rng_seed()
                .wrapping_mul(0x0003_43FD)
                .wrapping_add(0x0026_9EC3);
            emitter_view.set_rng_seed(seed1);
            let ir = (params_view.unk_4() as f64 / 100.0_f32 as f64) as f32;
            let mut u1 = (((seed1 >> 16) as f32) as f64 / 65536.0_f32 as f64) as f32;
            if fixed_density {
                u1 = platform::fsubs(
                    1.0_f32 as f64,
                    platform::fmuls(u1 as f64, platform::fmuls(u1 as f64, u1 as f64) as f64) as f64,
                );
            }
            let r = platform::fadds(
                u1 as f64,
                platform::fmuls(
                    ir as f64,
                    platform::fsubs(1.0_f32 as f64, u1 as f64) as f64,
                ) as f64,
            );

            let seed2 = seed1.wrapping_mul(0x0003_43FD).wrapping_add(0x0026_9EC3);
            emitter_view.set_rng_seed(seed2);
            let seed3 = seed2.wrapping_mul(0x0003_43FD).wrapping_add(0x0026_9EC3);
            emitter_view.set_rng_seed(seed3);

            let span = platform::fsubs(
                params_view.unk_c() as f64,
                params_view.unk_8() as f64,
            );
            let u2 = (((seed2 >> 16) as f32) as f64 / 65536.0_f32 as f64) as f32;
            let u3 = (((seed3 >> 16) as f32) as f64 / 65536.0_f32 as f64) as f32;
            let theta = platform::fadds(angle_base as f64, platform::fmuls(span as f64, u2 as f64) as f64);
            let phi = platform::fadds(half_pi as f64, platform::fmuls(pi as f64, u3 as f64) as f64);

            platform::guest_fn!(0x8029_61E0usize, fn(u32, u32, f32))(
                (frame_base + 0x14) as u32,
                (frame_base + 0x10) as u32,
                phi,
            );
            platform::guest_fn!(0x8029_61E0usize, fn(u32, u32, f32))(
                (frame_base + 0x0C) as u32,
                (frame_base + 0x08) as u32,
                theta,
            );

            let cos_phi = read_f32(frame_base + 0x10);
            let sin_phi = read_f32(frame_base + 0x14);
            let sin_theta = read_f32(frame_base + 0x0C);
            let cos_theta = read_f32(frame_base + 0x08);
            let rx = platform::fmuls(size_x as f64, r as f64);
            let ry = platform::fmuls(size_y as f64, r as f64);
            let rz = platform::fmuls(size_z as f64, r as f64);

            write_f32(
                frame_base + 0x6C,
                platform::fmuls(
                    sin_theta as f64,
                    platform::fmuls((-cos_phi) as f64, rx as f64) as f64,
                ),
            );
            write_f32(frame_base + 0x70, platform::fmuls((-sin_phi) as f64, ry as f64));
            write_f32(
                frame_base + 0x74,
                platform::fmuls(
                    cos_theta as f64,
                    platform::fmuls(cos_phi as f64, rz as f64) as f64,
                ),
            );

            platform::call2(
                0x8029_60F0,
                (frame_base + 0x54) as u32,
                (frame_base + 0x6C) as u32,
            );

            write_u32(frame_base + 0x48, read_u32(frame_base + 0x6C));
            write_f32(frame_base + 0x4C, 0.0_f32);
            write_u32(frame_base + 0x50, read_u32(frame_base + 0x74));
            platform::call2(
                0x8029_60F0,
                (frame_base + 0x48) as u32,
                (frame_base + 0x48) as u32,
            );

            platform::call7(
                0x8029_6820,
                this,
                (frame_base + 0x60) as u32,
                emitter,
                (frame_base + 0x6C) as u32,
                (frame_base + 0x54) as u32,
                (frame_base + 0x54) as u32,
                (frame_base + 0x48) as u32,
            );

            let seed4 = emitter_view.rng_seed()
                .wrapping_mul(0x0003_43FD)
                .wrapping_add(0x0026_9EC3);
            emitter_view.set_rng_seed(seed4);
            let scale_rnd = (((seed4 >> 16) as f32) as f64 / 65536.0_f32 as f64) as f32;

            for word in 0..6usize {
                let val = Obj80297ec0FrameBase::at(frame_base).unk_60_by_4(word);
                Obj80297ec0FrameBase::at(frame_base).set_unk_18_by_4(word, val);
            }

            let part_life = platform::guest_fn!(0x8029_6CE0usize, fn(u32, u32, u32, f32) -> u32)(
                this, life, emitter, life_rnd,
            );
            let scale_param = emitter_view.unk_67() as i8 as i32 as f32;
            let size_factor = platform::fadds(
                1.0_f32 as f64,
                platform::fmuls(
                    platform::fmuls(0.01_f32 as f64, scale_param as f64) as f64,
                    scale_rnd as f64,
                ) as f64,
            );
            let vtable = manager_view.callback();
            let emit_fn = read_u32(vtable as usize + 0x14) as usize;
            platform::guest_fn!(
                emit_fn,
                fn(u32, u32, u32, u32, u32, u32, u32, u32, f32)
            )(
                manager,
                part_life & 0xFFFF,
                (frame_base + 0x24) as u32,
                (frame_base + 0x18) as u32,
                matrix,
                emitter.wrapping_add(0xFC),
                emitter_view.unk_f8(),
                emitter_view.unk_e8() as u32,
                size_factor,
            );

            i = i.wrapping_add(1);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x802A1A20 - NW4R ef::DrawFreeStrategy::Draw
// ---------------------------------------------------------------------------

/// Draws free-oriented particle quads for `manager`, setting up GX vertex
/// formats, view/emitter matrices (with optional `+0x88` Z-offset), per-node
/// Euler rotation matrices, pivot scaling and `0x802A18E0` quad emission.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A1A20`.
/// - Address: `0x802A1A20`, extent `2156` bytes, ending at `bclr 20,0` at
///   `0x802A2288`; the next start is `0x802A2290`.
/// - Table: data-ref site `0x8034F72C` (vtable slot for free-quad draw).
/// - Observed: `stwu r1,-0x210`; calls `0x8029B340`, configures GX vertex
///   descriptors (`0x801C5820`, `0x801C4780` with `0x80429AE0`, `0x801C4070`,
///   `0x801C37C0`, `0x801C40B0`, `0x801C9A60`), loads emitter matrix via
///   `0x80294440`, copies 12 words from `draw_info` to `r1+0xB8..0xE4` and
///   applies non-zero `[draw_info+0x88]` via `0x801C9900`/`0x801C1160`/
///   `0x802960F0`, publishes view*emitter via `0x801C0540`/`0x801C9940`, fetches
///   first/next callbacks from vtable `+0x10`/`+0x14`, and per particle checks
///   X/Y scale (`>= f32::EPSILON`), calls `0x8029BAB0`, builds an X/Y/Z or
///   full Euler rotation matrix via `0x802961E0`, scales and translates with
///   `+0xA9`/`+0xAA` pivot and `+0xAC..+0xB4` position, and emits quads via
///   `0x802A18E0` (`0x802FCC90` and, when `[desc+0xAD]==1`, `0x802FCCC0`).
///
/// # Arguments
/// * `this` - draw-strategy instance owning vtable `+0x10`/`+0x14` (`r3`).
/// * `draw_info` - camera/view matrix and Z-offset record (`r4`).
/// * `manager` - particle manager owning `[+0x24]+0x9C` descriptor (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, `draw_info`, `manager` and the iterated particle nodes must be
/// valid guest pointers.
///
/// # Confidence
/// medium - every GX setup call, matrix copy, Z-offset branch, Euler rotation
/// formula, pivot offset and quad emission call is literal from the
/// disassembly.
pub unsafe fn draw_rotated_quads_802a1a20(this: u32, draw_info: u32, manager: u32) {
    let manager_view = Obj8029f7e0Descriptor::at(manager as usize);
    let obj8029f7e0 = Obj8029f7e0::at(this as usize);
    let draw_info_view = Obj802a2940Arg4::at(draw_info as usize);
    let frame = GuestLocal::at_frame_unwritten(0x08, [0u32; 68]);
    let frame_base = (frame.as_mut_ptr() as usize).wrapping_sub(0x08);

    let desc0 = manager_view.material().wrapping_add(0x9C);
    platform::call4(0x8029_B340, this, manager, desc0, draw_info);

    platform::call3(0x801C_5820, 0, 1, 1);
    platform::call3(0x801C_4780, 13, 0x8042_9AE0, 2);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    if obj8029f7e0.unk_d0() != 0 {
        platform::call2(0x801C_37C0, 13, 2);
    }
    platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 0, 0);
    platform::call1(0x801C_9A60, 0);

    let has_tex = if obj8029f7e0.unk_d0() != 0 {
        1u32
    } else {
        0u32
    };
    let desc = manager_view.material().wrapping_add(0x9C);
    let desc_view = Obj8029f7e0Selection::at(desc as usize);

    platform::call2(0x8029_4440, manager, (frame_base + 0xE8) as u32);
    for word in 0..12usize {
        let val = Obj802a2940Arg4::at(draw_info as usize).unk_0_by_4(word);
        Obj802a1a20FrameBase::at(frame_base).set_unk_b8_by_4(word, val);
    }

    if draw_info_view.z_offset() != 0.0_f32 {
        platform::call1(0x801C_9900, (frame_base + 0x38) as u32);
        let proj_type = read_f32(frame_base + 0x38) as i32;
        if proj_type == 1 {
            write_f32(
                frame_base + 0xE4,
                platform::fadds(
                    read_f32(frame_base + 0xE4) as f64,
                    draw_info_view.z_offset() as f64,
                ),
            );
        } else if proj_type == 0 {
            platform::call3(
                0x801C_1160,
                draw_info,
                draw_info.wrapping_add(0x8C),
                (frame_base + 0x2C) as u32,
            );
            if platform::call2(
                0x8029_60F0,
                (frame_base + 0x2C) as u32,
                (frame_base + 0x2C) as u32,
            ) != 0
            {
                let vz = read_f32(frame_base + 0x34);
                let zo = draw_info_view.z_offset();
                let dx = platform::fmuls(read_f32(frame_base + 0x2C) as f64, zo as f64);
                let dy = platform::fmuls(read_f32(frame_base + 0x30) as f64, zo as f64);
                let dz = platform::fmuls(vz as f64, zo as f64);
                if vz >= 0.0_f32 {
                    write_f32(
                        frame_base + 0xC4,
                        platform::fadds(read_f32(frame_base + 0xC4) as f64, dx as f64),
                    );
                    write_f32(
                        frame_base + 0xD4,
                        platform::fadds(read_f32(frame_base + 0xD4) as f64, dy as f64),
                    );
                    write_f32(
                        frame_base + 0xE4,
                        platform::fadds(read_f32(frame_base + 0xE4) as f64, dz as f64),
                    );
                } else {
                    write_f32(
                        frame_base + 0xC4,
                        platform::fsubs(read_f32(frame_base + 0xC4) as f64, dx as f64),
                    );
                    write_f32(
                        frame_base + 0xD4,
                        platform::fsubs(read_f32(frame_base + 0xD4) as f64, dy as f64),
                    );
                    write_f32(
                        frame_base + 0xE4,
                        platform::fsubs(read_f32(frame_base + 0xE4) as f64, dz as f64),
                    );
                }
            } else {
                write_f32(
                    frame_base + 0xE4,
                    platform::fadds(
                        read_f32(frame_base + 0xE4) as f64,
                        draw_info_view.z_offset() as f64,
                    ),
                );
            }
        }
    }

    platform::call3(
        0x801C_0540,
        (frame_base + 0xB8) as u32,
        (frame_base + 0xE8) as u32,
        (frame_base + 0xB8) as u32,
    );
    platform::call2(0x801C_9940, (frame_base + 0xB8) as u32, 0);

    let pivot_x = ((desc_view.pivot_x() as i8 as i32 as f32) as f64 / 100.0_f32 as f64)
        as f32;
    let pivot_y = ((desc_view.pivot_y() as i8 as i32 as f32) as f64 / 100.0_f32 as f64)
        as f32;

    let vt0 = obj8029f7e0.unk_0();
    let mask0 = (desc_view.flags() & 0x0800) as u32;
    let get_first = platform::call2(read_u32(vt0 as usize + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_FIRST_PARTICLE_FUNC) as usize, this, mask0);
    let vt1 = obj8029f7e0.unk_0();
    let mask1 = (desc_view.flags() & 0x0800) as u32;
    let get_next = platform::call2(read_u32(vt1 as usize + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_NEXT_PARTICLE_FUNC) as usize, this, mask1);

    let mut particle = platform::call1(get_first as usize, manager);
    let mut first_pass = 1u32;

    while particle != 0 {
        let sx_raw = platform::fmuls(
            Obj802a2940Node::at(particle as usize).size_x() as f64,
            Obj802a2940Node::at(particle as usize).size_y() as f64,
        );
        let holder = Obj802a2940Node::at(particle as usize).holder();
        let holder_view = Obj8029f7e0Descriptor::at(holder as usize);
        let scale_x = platform::fmuls(sx_raw as f64, holder_view.scale_x() as f64);

        if !(scale_x < f32::EPSILON) {
            let obj = holder_view.material();
            let obj_view = Obj8029f7e0Material::at(obj as usize);
            let mode = obj_view.flags() & 0x6000;
            let sy_raw = match mode {
                0x4000 => platform::fmuls(
                    Obj802a2940Node::at(particle as usize).unk_34() as f64,
                    Obj802a2940Node::at(particle as usize).size_y() as f64,
                ),
                0x2000 => platform::fmuls(
                    Obj802a2940Node::at(particle as usize).size_x() as f64,
                    Obj802a2940Node::at(particle as usize).unk_3c() as f64,
                ),
                0x6000 => sx_raw,
                _ => platform::fmuls(
                    Obj802a2940Node::at(particle as usize).unk_34() as f64,
                    Obj802a2940Node::at(particle as usize).unk_3c() as f64,
                ),
            };
            let holder2 = Obj802a2940Node::at(particle as usize).holder();
            let holder2_view = Obj8029f7e0Descriptor::at(holder2 as usize);
            let scale_y = platform::fmuls(sy_raw as f64, holder2_view.scale_y() as f64);

            if !(scale_y < f32::EPSILON) {
                platform::call6(0x8029_BAB0, this, particle, desc, draw_info, first_pass, 0);
                first_pass = 0;

                let mut rot_x = Obj802a2940Node::at(particle as usize).unk_40();
                let mut rot_y = Obj802a2940Node::at(particle as usize).unk_44();
                let mut rot_z = Obj802a2940Node::at(particle as usize).unk_48();
                let rot_axis = desc_view.rot_axis();
                let angle_unit = 0.02454369328916073_f32;

                let bx = Obj802a2940Node::at(particle as usize).spin_x();
                if bx != 0 {
                    rot_x = platform::fadds(
                        rot_x as f64,
                        platform::fmuls(angle_unit as f64, (bx as f32) as f64) as f64,
                    );
                }
                let by = Obj802a2940Node::at(particle as usize).spin_y();
                if by != 0 {
                    rot_y = platform::fadds(
                        rot_y as f64,
                        platform::fmuls(angle_unit as f64, (by as f32) as f64) as f64,
                    );
                }
                let bz = Obj802a2940Node::at(particle as usize).spin_z();
                if bz != 0 {
                    rot_z = platform::fadds(
                        rot_z as f64,
                        platform::fmuls(angle_unit as f64, (bz as f32) as f64) as f64,
                    );
                }

                let holder3 = Obj802a2940Node::at(particle as usize).holder();
                let holder3_view = Obj8029f7e0Descriptor::at(holder3 as usize);
                rot_x = platform::fadds(rot_x as f64, holder3_view.rot_offset_x() as f64);
                rot_y = platform::fadds(rot_y as f64, holder3_view.rot_offset_y() as f64);
                rot_z = platform::fadds(rot_z as f64, holder3_view.rot_offset_z() as f64);

                let (m00, m01, m02, m10, m11, m12, m20, m21, m22) = match rot_axis {
                    0 => {
                        platform::guest_fn!(0x8029_61E0usize, fn(u32, u32, f32))(
                            (frame_base + 0x08) as u32,
                            (frame_base + 0x0C) as u32,
                            rot_x,
                        );
                        let sx = read_f32(frame_base + 0x08);
                        let cx = read_f32(frame_base + 0x0C);
                        (1.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, cx, -sx, 0.0_f32, sx, cx)
                    }
                    1 => {
                        platform::guest_fn!(0x8029_61E0usize, fn(u32, u32, f32))(
                            (frame_base + 0x10) as u32,
                            (frame_base + 0x14) as u32,
                            rot_y,
                        );
                        let sy = read_f32(frame_base + 0x10);
                        let cy = read_f32(frame_base + 0x14);
                        (cy, 0.0_f32, sy, 0.0_f32, 1.0_f32, 0.0_f32, -sy, 0.0_f32, cy)
                    }
                    2 => {
                        platform::guest_fn!(0x8029_61E0usize, fn(u32, u32, f32))(
                            (frame_base + 0x18) as u32,
                            (frame_base + 0x1C) as u32,
                            rot_z,
                        );
                        let sz = read_f32(frame_base + 0x18);
                        let cz = read_f32(frame_base + 0x1C);
                        (cz, -sz, 0.0_f32, sz, cz, 0.0_f32, 0.0_f32, 0.0_f32, 1.0_f32)
                    }
                    _ => {
                        platform::guest_fn!(0x8029_61E0usize, fn(u32, u32, f32))(
                            (frame_base + 0x08) as u32,
                            (frame_base + 0x0C) as u32,
                            rot_x,
                        );
                        platform::guest_fn!(0x8029_61E0usize, fn(u32, u32, f32))(
                            (frame_base + 0x10) as u32,
                            (frame_base + 0x14) as u32,
                            rot_y,
                        );
                        platform::guest_fn!(0x8029_61E0usize, fn(u32, u32, f32))(
                            (frame_base + 0x18) as u32,
                            (frame_base + 0x1C) as u32,
                            rot_z,
                        );
                        let sx = read_f32(frame_base + 0x08);
                        let cx = read_f32(frame_base + 0x0C);
                        let sy = read_f32(frame_base + 0x10);
                        let cy = read_f32(frame_base + 0x14);
                        let sz = read_f32(frame_base + 0x18);
                        let cz = read_f32(frame_base + 0x1C);

                        let cx_sy = platform::fmuls(cx as f64, sy as f64);
                        let sx_sy = platform::fmuls(sx as f64, sy as f64);

                        let r00 = platform::fmuls(cy as f64, cz as f64);
                        let r01 = platform::fsubs(
                            platform::fmuls(sx_sy as f64, cz as f64) as f64,
                            platform::fmuls(cx as f64, sz as f64) as f64,
                        );
                        let r02 = platform::fadds(
                            platform::fmuls(cx_sy as f64, cz as f64) as f64,
                            platform::fmuls(sx as f64, sz as f64) as f64,
                        );
                        let r10 = platform::fmuls(cy as f64, sz as f64);
                        let r11 = platform::fadds(
                            platform::fmuls(sx_sy as f64, sz as f64) as f64,
                            platform::fmuls(cx as f64, cz as f64) as f64,
                        );
                        let r12 = platform::fsubs(
                            platform::fmuls(cx_sy as f64, sz as f64) as f64,
                            platform::fmuls(sx as f64, cz as f64) as f64,
                        );
                        let r20 = -sy;
                        let r21 = platform::fmuls(cy as f64, sx as f64);
                        let r22 = platform::fmuls(cx as f64, cy as f64);
                        (r00, r01, r02, r10, r11, r12, r20, r21, r22)
                    }
                };

                let px_sx = platform::fmuls(scale_x as f64, pivot_x as f64);
                let py_sy = platform::fmuls(scale_y as f64, pivot_y as f64);

                write_f32(frame_base + 0x58, platform::fmuls(m00 as f64, scale_x as f64));
                write_f32(frame_base + 0x5C, platform::fmuls(m01 as f64, scale_y as f64));
                write_f32(frame_base + 0x60, platform::fmuls(m02 as f64, scale_x as f64));
                let tx = platform::fadds(
                    pivot_x as f64,
                    platform::fsubs(
                        platform::fmuls((-m00) as f64, px_sx as f64) as f64,
                        platform::fmuls(m01 as f64, py_sy as f64) as f64,
                    ) as f64,
                );
                write_f32(
                    frame_base + 0x64,
                    platform::fadds(tx as f64, Obj802a2940Node::at(particle as usize).unk_ac() as f64),
                );

                write_f32(frame_base + 0x68, platform::fmuls(m10 as f64, scale_x as f64));
                write_f32(frame_base + 0x6C, platform::fmuls(m11 as f64, scale_y as f64));
                write_f32(frame_base + 0x70, platform::fmuls(m12 as f64, scale_x as f64));
                let ty = platform::fadds(
                    pivot_y as f64,
                    platform::fsubs(
                        platform::fmuls((-m10) as f64, px_sx as f64) as f64,
                        platform::fmuls(m11 as f64, py_sy as f64) as f64,
                    ) as f64,
                );
                write_f32(
                    frame_base + 0x74,
                    platform::fadds(ty as f64, Obj802a2940Node::at(particle as usize).unk_b0() as f64),
                );

                write_f32(frame_base + 0x78, platform::fmuls(m20 as f64, scale_x as f64));
                write_f32(frame_base + 0x7C, platform::fmuls(m21 as f64, scale_y as f64));
                write_f32(frame_base + 0x80, platform::fmuls(m22 as f64, scale_x as f64));
                let tz = platform::fsubs(
                    platform::fmuls((-m20) as f64, px_sx as f64) as f64,
                    platform::fmuls(m21 as f64, py_sy as f64) as f64,
                );
                write_f32(
                    frame_base + 0x84,
                    platform::fadds(tz as f64, Obj802a2940Node::at(particle as usize).unk_b4() as f64),
                );

                platform::call3(0x802A_18E0, (frame_base + 0x58) as u32, 0x802F_CC90, has_tex);
                if desc_view.selector() == 1 {
                    platform::call3(
                        0x802A_18E0,
                        (frame_base + 0x58) as u32,
                        0x802F_CCC0,
                        has_tex,
                    );
                }
            }
        }

        particle = platform::call2(get_next as usize, manager, particle);
    }
}
// ===========================================================================
// The final two first-pool `stwu` starts: `0x802A4F70` and `0x802A9E10`
// ===========================================================================
//
// `candidates-stwu.tsv` listed these two as the last untranscribed standard
// prologue bodies (558/560). Both are one-shot pointer-table targets
// (`0x8034F774`, `0x8034F794`) in the particle/effect cluster. They share the
// same shape: copy the caller's twelve-word record to the stack, adjust every
// fourth float by a probed direction, transform it, walk the descriptor's node
// chain writing `+0xCC..+0xD4`, then dispatch a render or a default body on
// `descriptor+0xB2 & 7`.

/// Copies twelve caller words into a stack record (the listing copies
/// `0..0x2C` in eight pairs).
///
/// # Safety
/// `src` must be readable through `+0x2C`; `dst` writable through `+0x2C`.
unsafe fn p15_copy12(dst: usize, src: usize) {
    for i in 0..12 {
        RecP15Copy12Dst::at(dst).set_unk_0_by_4(i, RecP15Copy12Src::at(src).unk_0_by_4(i));
    }
}

/// The repeated `0x501C..0x512C` / `0x5260..0x5370` block: probe a direction,
/// fold it into the caller record's `+0x88` scale, and add or subtract the
/// three products from the fourth component of each of three stack vectors.
///
/// The listing calls `0x801C9900` on `base + probe`, truncates the first float
/// to an int (`fctiwz`), and treats kind 0 specially: `0x801C1160(record,
/// record+0x8C, base+tmp)` and `0x802960F0(base+tmp, base+tmp)`; a zero result
/// adds only the `+0x88` scale to the third vector's fourth component, while a
/// non-zero result multiplies the three `tmp` floats by `+0x88` and adds them
/// when the third float is `<= 0.0`, subtracts otherwise. Kind 1 adds the scale
/// directly; other kinds do nothing.
///
/// # Safety
/// `record` readable through `+0x8C`; `base` has room for `probe`, `tmp` and
/// the twelve-float record at `dst`.
unsafe fn p15_adjust_fourth(base: usize, record: usize, probe: usize, tmp: usize, dst: usize) {
    let record_view = Obj802a2940Arg4::at(record);
    platform::call1(0x801C_9900, (base + probe) as u32);
    let kind = RecP15AdjustFourthBase::at(base).unk_0_by_1(probe) as i32;
    if kind == 0 {
        platform::call3(
            0x801C_1160,
            record as u32,
            (record + 0x8C) as u32,
            (base + tmp) as u32,
        );
        let got = platform::call2(0x8029_60F0, (base + tmp) as u32, (base + tmp) as u32);
        if got != 0 {
            let scale = record_view.z_offset();
            let dx = platform::fmuls(RecP15AdjustFourthBase::at(base).unk_0_by_1(tmp) as f64, scale as f64);
            let dy = platform::fmuls(RecP15AdjustFourthBase::at(base).unk_4_by_1(tmp) as f64, scale as f64);
            let dz = platform::fmuls(RecP15AdjustFourthBase::at(base).unk_8_by_1(tmp) as f64, scale as f64);
            if RecP15AdjustFourthBase::at(base).unk_8_by_1(tmp) >= 0.0 {
                RecP15AdjustFourthBase::at(base).set_unk_c_by_1(dst, platform::fadds(RecP15AdjustFourthBase::at(base).unk_c_by_1(dst) as f64, dx as f64));
                RecP15AdjustFourthBase::at(base).set_unk_1c_by_1(dst, platform::fadds(RecP15AdjustFourthBase::at(base).unk_1c_by_1(dst) as f64, dy as f64));
                RecP15AdjustFourthBase::at(base).set_unk_2c_by_1(dst, platform::fadds(RecP15AdjustFourthBase::at(base).unk_2c_by_1(dst) as f64, dz as f64));
            } else {
                RecP15AdjustFourthBase::at(base).set_unk_c_by_1(dst, platform::fsubs(RecP15AdjustFourthBase::at(base).unk_c_by_1(dst) as f64, dx as f64));
                RecP15AdjustFourthBase::at(base).set_unk_1c_by_1(dst, platform::fsubs(RecP15AdjustFourthBase::at(base).unk_1c_by_1(dst) as f64, dy as f64));
                RecP15AdjustFourthBase::at(base).set_unk_2c_by_1(dst, platform::fsubs(RecP15AdjustFourthBase::at(base).unk_2c_by_1(dst) as f64, dz as f64));
            }
            return;
        }
    } else if kind != 1 {
        return;
    }
    RecP15AdjustFourthBase::at(base).set_unk_2c_by_1(dst, platform::fadds(
            RecP15AdjustFourthBase::at(base).unk_2c_by_1(dst) as f64,
            record_view.z_offset() as f64,
        ));
}

/// Normalises a three-float vector without a fallback: below `epsilon` the
/// vector is left untouched (the listing branches straight past the three
/// `ps_muls0` stores).
///
/// # Safety
/// The vector lives in guest memory; `0x80237BA0` must be the reciprocal square
/// root helper.
unsafe fn p15_normalize_keep(v: &mut [f32; 3], epsilon: f32) {
    let length2 = vector_square_length(v);
    if !(length2 < epsilon) {
        let rsqrt = crate::platform::guest_fn!(0x8023_7BA0usize, fn(f32) -> f32);
        let scale = rsqrt(length2);
        v[0] = platform::fmuls(v[0] as f64, scale as f64);
        v[1] = platform::fmuls(v[1] as f64, scale as f64);
        v[2] = platform::fmuls(v[2] as f64, scale as f64);
    }
}

/// Updates one effect record from a probed direction and dispatches its nodes.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A4F70`.
/// - Address: `0x802A4F70`, extent `0x89C` bytes, ending at the `bclr 20,0` at
///   `0x802A580C`; the next start is `0x802A5810`.
/// - Table: `0x8034F774` names this address; `candidates-stwu.tsv` row
///   `802a4f70 9421fd50 1 8034f774`.
/// - Observed: `lhz r30,0x50(r5)` is the row count and `r31 = *(r5+0x24)+0x9C`
///   the state block; the caller record is the twelve words at `r4+0..0x2C`
///   plus the float at `+0x88`. The record is copied to `r1+0x170`, the probed
///   fourth components are adjusted, `0x8029CFC0` builds the matrix at
///   `r1+0x1A0`, `0x80238420` projects `r1+0x1C8/0x1B8/0x1A8`, and
///   `0x802A5810` produces `r1+0x98`. The node walk starts at `*(r5+0x3C)`,
///   steps by the `+0x42` halfword and stops at the first `+0xCC >= 0.0`.
///   The same copy/adjust block then runs again on `r1+0x140` before
///   `0x801C0540`. `descriptor+0xB2 & 7` and the row count choose between the
///   vtable-worker render loop (`+0x18`/`+0x10`/`+0x14`) and the default
///   `0x8029B340` path, which ends in `0x802A2DE0` when `+0xAD != 3` or in
///   `0x802A47C0` when it is.
///
/// # Arguments
/// * `this` - dispatch object whose vtable supplies the three workers (`r3`).
/// * `record` - twelve-word source record plus the `+0x88` scale (`r4`).
/// * `descriptor` - node-chain descriptor (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// All three objects must be live; the record must be readable through `+0x8C`
/// and the descriptor's node chain null-terminated at the `+0x42` stride.
pub unsafe fn update_and_render_nodes_802a4f70(this: usize, record: usize, descriptor: usize) {
    let descriptor_view = Obj8029f7e0Descriptor::at(descriptor);
    let record_view = Obj802a2940Arg4::at(record);
    let obj8029f7e0 = Obj8029f7e0::at(this);
    let count = descriptor_view.count() as u32;
    let state = descriptor_view.material() as usize + 0x9C;
    let state_view = Obj8029f7e0Selection::at(state);
    if count == 0 {
        return;
    }

    let mut scratch = GuestLocal::new([0u8; 0x2C0]);
    let base = scratch.as_mut_ptr() as usize;
    let base_view = Obj802a4f70Base::at(base);

    p15_copy12(base + 0x170, record);
    if record_view.z_offset() != 0.0 {
        p15_adjust_fourth(base, record, 0xC0, 0x38, 0x170);
    }

    platform::call3(
        0x8029_CFC0,
        (base + 0x1A0) as u32,
        (base + 0x170) as u32,
        descriptor as u32,
    );
    base_view.set_unk_2c(base_view.unk_1a8());
    base_view.set_unk_30(base_view.unk_1b8());
    base_view.set_unk_34(base_view.unk_1c8());
    platform::call3(
        0x8023_8420,
        (base + 0x25C) as u32,
        (base + 0x208) as u32,
        (base + 0x2C) as u32,
    );
    platform::call4(
        0x802A_5810,
        (base + 0x98) as u32,
        this as u32,
        state as u32,
        (base + 0x1A0) as u32,
    );

    let stride = descriptor_view.stride() as usize;
    let mut node = descriptor_view.first_root() as usize;
    while node != 0 {
        if Obj802a2940Node::at(node).direction() <= 1.0 {
            break;
        }
        Obj802a2940Node::at(node).set_direction(base_view.unk_98());
        Obj802a2940Node::at(node).set_unk_d0(base_view.unk_9c());
        Obj802a2940Node::at(node).set_unk_d4(base_view.unk_a0());
        node = Obj802a4f70Node::at(node).unk_0_by_1(stride) as usize;
    }

    let word0 = state_view.flags();
    let selector = state_view.selector();
    let bit = (word0 as u32) & 0x800;
    let mut flags = if selector == 2 { 8u32 } else { 0 };
    if bit != 0 {
        flags |= 0x10;
    }

    p15_copy12(base + 0x140, record);
    if record_view.z_offset() != 0.0 {
        p15_adjust_fourth(base, record, 0xA4, 0x20, 0x140);
    }
    platform::call3(
        0x801C_0540,
        (base + 0x140) as u32,
        (base + 0x1D8) as u32,
        (base + 0x140) as u32,
    );

    if flags & 8 != 0 {
        if platform::call2(0x801C_07A0, (base + 0x140) as u32, (base + 0x110) as u32) != 0 {
            let x = base_view.unk_118();
            let y = base_view.unk_128();
            let z = base_view.unk_138();
            base_view.set_unk_80(x);
            base_view.set_unk_84(y);
            base_view.set_unk_88(z);
            base_view.set_unk_268(x);
            base_view.set_unk_26c(y);
            base_view.set_unk_270(z);
        } else {
            base_view.set_unk_74(0.0);
            base_view.set_unk_78(0.0);
            base_view.set_unk_7c(1.0);
            base_view.set_unk_268(0.0);
            base_view.set_unk_26c(0.0);
            base_view.set_unk_270(1.0);
        }
    }

    let mode = state_view.mode() & 7;
    let render = (mode == 1 && count < 3) || (mode == 0 && count < 2);

    if render {
        let vtable = obj8029f7e0.unk_0() as usize;
        let worker = platform::call2(
            read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_CALC_AHEAD_FUNC) as usize,
            this as u32,
            descriptor as u32,
        ) as usize;
        let first = platform::call2(read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_FIRST_PARTICLE_FUNC) as usize, this as u32, bit) as usize;
        let second = platform::call2(read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_NEXT_PARTICLE_FUNC) as usize, this as u32, bit) as usize;

        let mut node = platform::call1(first, descriptor as u32) as usize;
        if node == 0 {
            return;
        }
        loop {
            platform::call3(
                worker,
                (base + 0x8C) as u32,
                (base + 0x1A0) as u32,
                node as u32,
            );
            let source = if flags & 8 != 0 {
                base + 0x268
            } else {
                node + 0xCC
            };
            platform::call3(
                0x801C_1530,
                (base + 0x8C) as u32,
                source as u32,
                (base + 0x08) as u32,
            );

            let mut v = [
                base_view.unk_8(),
                base_view.unk_c(),
                base_view.unk_10(),
            ];
            vector_normalize3(
                &mut v,
                read_f32(VEC_EPSILON_62),
                [
                    base_view.unk_25c(),
                    base_view.unk_260(),
                    base_view.unk_264(),
                ],
            );
            base_view.set_unk_8(v[0]);
            base_view.set_unk_c(v[1]);
            base_view.set_unk_10(v[2]);

            platform::call3(
                0x801C_1530,
                (base + 0x08) as u32,
                (base + 0x8C) as u32,
                (base + 0x14) as u32,
            );
            let mut v2 = [
                base_view.unk_14(),
                base_view.unk_18(),
                base_view.unk_1c(),
            ];
            p15_normalize_keep(&mut v2, read_f32(VEC_EPSILON_62));
            base_view.set_unk_14(v2[0]);
            base_view.set_unk_18(v2[1]);
            base_view.set_unk_1c(v2[2]);

            Obj802a2940Node::at(node).set_direction(v2[0]);
            Obj802a2940Node::at(node).set_unk_d0(v2[1]);
            Obj802a2940Node::at(node).set_unk_d4(v2[2]);

            let block = [
                base_view.unk_8(),
                base_view.unk_8c(),
                base_view.unk_14(),
                Obj802a2940Node::at(node).unk_ac(),
                base_view.unk_c(),
                base_view.unk_90(),
                base_view.unk_18(),
                Obj802a2940Node::at(node).unk_b0(),
                base_view.unk_10(),
                base_view.unk_94(),
                base_view.unk_1c(),
                Obj802a2940Node::at(node).unk_b4(),
            ];
            for (index, value) in block.iter().enumerate() {
                Obj802a4f70Base::at(base).set_unk_e0_by_4(index, *value);
            }

            node = platform::call2(second, descriptor as u32, node as u32) as usize;
            if node == 0 {
                break;
            }
        }
        return;
    }

    platform::call4(
        0x8029_B340,
        this as u32,
        descriptor as u32,
        (descriptor_view.material() + 0x9C) as u32,
        record as u32,
    );
    platform::call3(0x801C_5820, 0, 1, 1);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    if obj8029f7e0.unk_d0() != 0 {
        platform::call2(0x801C_37C0, 13, 1);
    }
    platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 4, 0);
    platform::call1(0x801C_9A60, 0);
    platform::call2(0x801C_9940, (base + 0x140) as u32, 0);

    let vtable = obj8029f7e0.unk_0() as usize;
    let worker = platform::call2(read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_FIRST_PARTICLE_FUNC) as usize, this as u32, bit) as usize;
    if obj8029f7e0.unk_d0() != 0 {
        flags |= 1;
    }
    let node = platform::call1(worker, descriptor as u32) as usize;
    platform::call6(
        0x8029_BAB0,
        this as u32,
        node as u32,
        state as u32,
        record as u32,
        1,
        0,
    );

    let selector = state_view.selector();
    if selector == 3 {
        let word0 = state_view.flags() as u32;
        let mut extra = 0u32;
        if word0 & 8 != 0 {
            extra = 1;
        } else {
            let p = read_u32(node + 0xC8) as usize;
            let p = Obj802a4f70::at(p).unk_20() as usize;
            let p = Obj802a4f70::at(p).unk_bc() as usize;
            let p = Obj802a4f70::at(p).unk_20() as usize;
            if read_u8(p + 0x10000 - 0x3F9C) == 0 {
                extra = 1;
            }
        }
        platform::call4(
            0x802A_47C0,
            this as u32,
            (base + 0x1A0) as u32,
            flags,
            extra,
        );
        return;
    }

    base_view.set_unk_5c(-1.0);
    base_view.set_unk_60(0.0);
    base_view.set_unk_64(0.0);
    base_view.set_unk_68(1.0);
    base_view.set_unk_6c(0.0);
    base_view.set_unk_70(0.0);
    platform::call5(
        0x802A_2DE0,
        this as u32,
        (base + 0x1A0) as u32,
        flags,
        (base + 0x68) as u32,
        (base + 0x5C) as u32,
    );

    if selector == 1 {
        base_view.set_unk_44(0.0);
        base_view.set_unk_48(0.0);
        base_view.set_unk_4c(1.0);
        base_view.set_unk_50(0.0);
        base_view.set_unk_54(0.0);
        base_view.set_unk_58(-1.0);
        platform::call5(
            0x802A_2DE0,
            this as u32,
            (base + 0x1A0) as u32,
            flags,
            (base + 0x50) as u32,
            (base + 0x44) as u32,
        );
    }
}

/// Byte-level twin of [`update_and_render_nodes_802a4f70`] for the second pointer-table entry.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A9E10`.
/// - Address: `0x802A9E10`, extent `0xA14` bytes, ending at the `bclr 20,0` at
///   `0x802AA824`; the next start is `0x802AA830`.
/// - Table: `0x8034F794` names this address; `candidates-stwu.tsv` row
///   `802a9e10 9421fd80 1 8034f794`.
/// - Observed: same record/descriptor split as [`update_and_render_nodes_802a4f70`], but one
///   copy/adjust block (`r1+0x140`, probe `+0x90`, temporary `+0x38`), the node
///   walk stops at `+0xCC >= 1.0` (`0x8042F02C`), and the render loop's first
///   worker receives `record+0x5C` with the matrix at `r1+0x170`. The default
///   path additionally initialises the four direction triples at
///   `0x80423810/381C/3828/3834` from the `r13-0x48C8` flags, then dispatches
///   `0x802A7CA0`/`0x802A8020`/`0x802A8440` on `*(*(r1+0x170)+0x24)+0x14E & 7`,
///   repeating with the second triple pair when `+0xAD == 1`, and reaches
///   `0x802A9640` when `+0xAD == 3`.
///
/// # Arguments
/// * `this` - dispatch object whose vtable supplies the three workers (`r3`).
/// * `record` - twelve-word source record plus the `+0x88` scale (`r4`).
/// * `descriptor` - node-chain descriptor (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same as [`update_and_render_nodes_802a4f70`].
pub unsafe fn update_and_render_nodes_802a9e10(this: usize, record: usize, descriptor: usize) {
    let descriptor_view = Obj8029f7e0Descriptor::at(descriptor);
    let record_view = Obj802a2940Arg4::at(record);
    let obj8029f7e0 = Obj8029f7e0::at(this);
    let count = descriptor_view.count() as u32;
    let state = descriptor_view.material() as usize + 0x9C;
    let state_view = Obj8029f7e0Selection::at(state);
    if count == 0 {
        return;
    }

    let mut scratch = GuestLocal::new([0u8; 0x2C0]);
    let base = scratch.as_mut_ptr() as usize;
    let base_view = Obj802a9e10::at(base);

    p15_copy12(base + 0x140, record);
    if record_view.z_offset() != 0.0 {
        p15_adjust_fourth(base, record, 0x90, 0x38, 0x140);
    }

    platform::call3(
        0x8029_CFC0,
        (base + 0x170) as u32,
        (base + 0x140) as u32,
        descriptor as u32,
    );
    base_view.set_unk_2c(base_view.unk_178());
    base_view.set_unk_30(base_view.unk_188());
    base_view.set_unk_34(base_view.unk_198());
    platform::call3(
        0x8023_8420,
        (base + 0x22C) as u32,
        (base + 0x1D8) as u32,
        (base + 0x2C) as u32,
    );
    platform::call4(
        0x802A_A830,
        (base + 0x68) as u32,
        this as u32,
        state as u32,
        (base + 0x170) as u32,
    );

    let stride = descriptor_view.stride() as usize;
    let mut node = descriptor_view.first_root() as usize;
    while node != 0 {
        if Obj802a2940Node::at(node).direction() <= 1.0 {
            break;
        }
        Obj802a2940Node::at(node).set_direction(base_view.unk_68());
        Obj802a2940Node::at(node).set_unk_d0(base_view.unk_6c());
        Obj802a2940Node::at(node).set_unk_d4(base_view.unk_70());
        node = Obj802a9e10Node::at(node).unk_0_by_1(stride) as usize;
    }

    let word0 = state_view.flags();
    let selector = state_view.selector();
    let bit = (word0 as u32) & 0x800;
    let mut flags = if selector == 2 { 8u32 } else { 0 };
    if bit != 0 {
        flags |= 0x10;
    }

    p15_copy12(base + 0x110, record);
    if record_view.z_offset() != 0.0 {
        p15_adjust_fourth(base, record, 0x74, 0x20, 0x110);
    }
    platform::call3(
        0x801C_0540,
        (base + 0x110) as u32,
        (base + 0x1A8) as u32,
        (base + 0x110) as u32,
    );

    if flags & 8 != 0 {
        if platform::call2(0x801C_07A0, (base + 0x110) as u32, (base + 0xE0) as u32) != 0 {
            let x = base_view.unk_e8();
            let y = base_view.unk_f8();
            let z = base_view.unk_108();
            base_view.set_unk_50(x);
            base_view.set_unk_54(y);
            base_view.set_unk_58(z);
            base_view.set_unk_238(x);
            base_view.set_unk_23c(y);
            base_view.set_unk_240(z);
        } else {
            base_view.set_unk_44(0.0);
            base_view.set_unk_48(0.0);
            base_view.set_unk_4c(1.0);
            base_view.set_unk_238(0.0);
            base_view.set_unk_23c(0.0);
            base_view.set_unk_240(1.0);
        }
    }

    let mode = state_view.mode() & 7;
    if (mode == 1 && count < 3) || (mode == 0 && count < 2) {
        let vtable = obj8029f7e0.unk_0() as usize;
        let worker = platform::call2(
            read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_CALC_AHEAD_FUNC) as usize,
            this as u32,
            descriptor as u32,
        ) as usize;
        let first = platform::call2(read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_FIRST_PARTICLE_FUNC) as usize, this as u32, bit) as usize;
        let second = platform::call2(read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_NEXT_PARTICLE_FUNC) as usize, this as u32, bit) as usize;

        let mut node = platform::call1(first, descriptor as u32) as usize;
        if node == 0 {
            return;
        }
        loop {
            platform::call3(
                worker,
                (base + 0x5C) as u32,
                (base + 0x170) as u32,
                node as u32,
            );
            let source = if flags & 8 != 0 {
                base + 0x238
            } else {
                node + 0xCC
            };
            platform::call3(
                0x801C_1530,
                (base + 0x5C) as u32,
                source as u32,
                (base + 0x08) as u32,
            );

            let mut v = [
                base_view.unk_8(),
                base_view.unk_c(),
                base_view.unk_10(),
            ];
            vector_normalize3(
                &mut v,
                read_f32(VEC_EPSILON_AB),
                [
                    base_view.unk_22c(),
                    base_view.unk_230(),
                    base_view.unk_234(),
                ],
            );
            base_view.set_unk_8(v[0]);
            base_view.set_unk_c(v[1]);
            base_view.set_unk_10(v[2]);

            platform::call3(
                0x801C_1530,
                (base + 0x08) as u32,
                (base + 0x5C) as u32,
                (base + 0x14) as u32,
            );
            let mut v2 = [
                base_view.unk_14(),
                base_view.unk_18(),
                base_view.unk_1c(),
            ];
            p15_normalize_keep(&mut v2, read_f32(VEC_EPSILON_AB));
            base_view.set_unk_14(v2[0]);
            base_view.set_unk_18(v2[1]);
            base_view.set_unk_1c(v2[2]);

            Obj802a2940Node::at(node).set_direction(v2[0]);
            Obj802a2940Node::at(node).set_unk_d0(v2[1]);
            Obj802a2940Node::at(node).set_unk_d4(v2[2]);

            let block = [
                base_view.unk_8(),
                base_view.unk_5c(),
                base_view.unk_14(),
                Obj802a2940Node::at(node).unk_ac(),
                base_view.unk_c(),
                base_view.unk_60(),
                base_view.unk_18(),
                Obj802a2940Node::at(node).unk_b0(),
                base_view.unk_10(),
                base_view.unk_64(),
                base_view.unk_1c(),
                Obj802a2940Node::at(node).unk_b4(),
            ];
            for (index, value) in block.iter().enumerate() {
                Obj802a9e10::at(base).set_unk_b0_by_4(index, *value);
            }

            node = platform::call2(second, descriptor as u32, node as u32) as usize;
            if node == 0 {
                break;
            }
        }
        return;
    }

    platform::call4(
        0x8029_B340,
        this as u32,
        descriptor as u32,
        (descriptor_view.material() + 0x9C) as u32,
        record as u32,
    );
    platform::call3(0x801C_5820, 0, 1, 1);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    if obj8029f7e0.unk_d0() != 0 {
        platform::call2(0x801C_37C0, 13, 1);
    }
    platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 4, 0);
    platform::call1(0x801C_9A60, 0);
    platform::call2(0x801C_9940, (base + 0x110) as u32, 0);

    let vtable = obj8029f7e0.unk_0() as usize;
    let worker = platform::call2(read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_FIRST_PARTICLE_FUNC) as usize, this as u32, bit) as usize;
    if obj8029f7e0.unk_d0() != 0 {
        flags |= 1;
    }
    let node = platform::call1(worker, descriptor as u32) as usize;
    platform::call6(
        0x8029_BAB0,
        this as u32,
        node as u32,
        state as u32,
        record as u32,
        1,
        0,
    );

    // One-time direction triples at `0x80423810/381C/3828/3834`.
    let flags_base = 0x8042_ADB8usize;
    let triples: [(usize, [f32; 3]); 4] = [
        (0x8042_3810, [1.0, 0.0, 0.0]),
        (0x8042_381C, [-1.0, 0.0, 0.0]),
        (0x8042_3828, [0.0, 0.0, 1.0]),
        (0x8042_3834, [0.0, 0.0, -1.0]),
    ];
    for (index, (address, values)) in triples.iter().enumerate() {
        if Obj802a9e10FlagsBase::at(flags_base).unk_0_by_1(index) as i8 == 0 {
            write_f32(*address, values[0]);
            write_f32(*address + 4, values[1]);
            write_f32(*address + 8, values[2]);
            Obj802a9e10FlagsBase::at(flags_base).set_unk_0_by_1(index, 1);
        }
    }

    let mut size = state_view.unk_b1();
    if size == 0 {
        size = 1;
    }
    let selector = state_view.selector();

    if selector != 3 {
        let holder = base_view.unk_170() as usize;
        let holder_view = Obj8029f7e0Descriptor::at(holder);
        let object = holder_view.material() as usize;
        let object_view = Obj8029f7e0Material::at(object);
        let kind = object_view.draw_mode() & 7;
        let function = if kind == 1 {
            0x802A_8020usize
        } else if kind == 2 {
            0x802A_8440usize
        } else {
            0x802A_7CA0usize
        };
        platform::call6(
            function,
            this as u32,
            (base + 0x170) as u32,
            size as u32,
            flags,
            0x8042_3810,
            0x8042_381C,
        );
        if selector == 1 {
            platform::call6(
                function,
                this as u32,
                (base + 0x170) as u32,
                size as u32,
                flags,
                0x8042_3828,
                0x8042_3834,
            );
        }
        return;
    }

    let word0 = state_view.flags() as u32;
    let mut extra = 0u32;
    if word0 & 8 != 0 {
        extra = 1;
    } else {
        let p = read_u32(node + 0xC8) as usize;
        let p = Obj802a4f70::at(p).unk_20() as usize;
        let p = Obj802a4f70::at(p).unk_bc() as usize;
        let p = Obj802a4f70::at(p).unk_20() as usize;
        if read_u8(p + 0x10000 - 0x3F9C) == 0 {
            extra = 1;
        }
    }
    platform::call5(
        0x802A_9640,
        this as u32,
        (base + 0x170) as u32,
        size as u32,
        flags,
        extra,
    );
}


/// Empty `blr` leaf at `0x802DD0DC`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802DD0DC`.
/// - Address: `0x802DD0DC`, extent `4` bytes, the single word `blr` at
///   `0x802DD0DC`; the preceding word is a terminator or zero padding.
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
pub unsafe fn noop_802dd0dc() {}

/// Empty `blr` leaf at `0x802E8BA4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802E8BA4`.
/// - Address: `0x802E8BA4`, extent `4` bytes, the single word `blr` at
///   `0x802E8BA4`; the preceding word is a terminator or zero padding.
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
pub unsafe fn noop_802e8ba4() {}

/// Draws one range's quads: walks the material nodes of the scene, builds a
/// rotated (or basis-aligned) quad per node and pushes it through the GX FIFO.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8029D340`.
/// - Address: `0x8029D340`, extent `0x9F8` bytes, ending at the `bclr 20,0` at
///   `0x8029DD34`; two zero words follow and the next start is `0x8029DD40`.
/// - Table: none - unreferenced `.text` start. No word of the image points at
///   `0x8029D340`; the preceding word is the empty leaf `0x8029D338`.
/// - Prologue: `__savegprlr_14` (`0x802DCD40`) and `__restgprlr_14`
///   (`0x802DCD8C`) register-save folds, dropped here as in the rest of the
///   reconstruction; the `stwu r1,0xFFFFFD20` frame is the `GuestLocal` below.
/// - Observed: `r3`/`r4`/`r5` land in `r15`/`r16`/`r17`; `r22` is
///   `[scene+0x24]+0x9C`; `bl 0x8029ED70(owner,arg4,scene)`; the signed bytes
///   `+0xA9`/`+0xAA` of that record become `+0x10`/`+0x14` through the
///   `0x4330`/`2^52+2^31` pair divided by `100.0`; two virtual calls on the
///   owner vtable (`+0x10`, `+0x14`) return the begin/next function pointers,
///   both invoked with `r4 = hw[r22] & 0x800`.
///
/// # Observed
/// The body is a renderer for `0x8029BAB0`-style material nodes, in five
/// stages. (1) Twelve words of `arg4` are copied to frame `+0x110` (a 3x4
/// matrix) and the two `0x43300000` int-to-double bias words are planted at
/// `+0x140`/`+0x148`. (2) When `f32[arg4+0x88]` is non-zero, `0x801C9900`
/// fills the seven-word record at `+0x90`, the float at its head is truncated
/// and dispatched: mode 0 transforms `arg4+0x8C` by the `arg4` matrix
/// (`0x801C1160`), normalises it in place (`0x802960F0`, flag in `r3`) and adds
/// or subtracts `normal * scale` on the `+0x11C`/`+0x12C`/`+0x13C` translation
/// column, the sign following the sign of the normal's z; mode 1 only adds
/// `scale` to `+0x13C`; any other mode does nothing. (3) `0x8029ED70` runs with
/// the three incoming registers, then the record bytes `+0xA9`/`+0xAA` (signed)
/// become `x/100` and `y/100` at `+0x10`/`+0x14`, and `[owner+0xD0] != 0` is
/// latched into `r21` (it gates the index byte of every emitted vertex).
/// (4) `0x80294440(scene,+0xE0)` fetches the scene matrix, `PSMTXConcat`
/// multiplies the copied `arg4` matrix by it into `+0xE0` (output aliases the
/// second operand, as in the original), and `0x802966F0` returns the lengths of
/// columns 0 and 1 of the product. The roll comes from `m01`/`m11`:
/// `len² = m01² + m11²`, `len = len² * rsqrt(len²)` when `len² > 0`, then a
/// single `fres` Newton step (`2e - len*e²`) unless the record's `+0xAD` byte
/// is `3` or the length is `0`, in which case `(sin,cos) = (0,1)` is kept.
/// (5) The owner vtable slots `+0x10` and `+0x14` are called with
/// `(owner, hw[r22] & 0x800)`; the first result is called with the scene to
/// produce the first node handle and the second walks the list, so the loop is
/// `for node in begin(scene) { ... node = next(scene, node) }`. Per node: the
/// shape product of `+0x30`/`+0x38` (or its axis-selected variants under the
/// `0x6000` mask of `[material+0x24]+0x9C`) times `[material+0x58]` and
/// `[material+0x5C]` gives the two extents, each gated against sdata2
/// `1.1920929e-7`; then `0x8029BAB0(owner,node,r22,arg4,force,0)` runs with
/// `force = 1` only on the first node that passes the gates; the position is
/// `node+0x40..+0x48` shifted by `byte * 2π/256` on every axis whose
/// `+0x9A/+0x9B/+0x9C` byte is set, then by `[material+0x60..0x68]`. When z is
/// non-zero the quad is the rotated form: `0x801C1160` maps `node+0xAC` through
/// the scene matrix, `0x802961E0` gives the sin/cos of `-z`, the two column
/// lengths, the sin/cos pair and the extents build four `center ± u ± w`
/// corners whose z is the transformed vector's z, and the third corner is left
/// in the frame at `+0x30`; when z is zero the quad is built directly from the
/// scene matrix rows and the extents (`center ± u ± w`, common z). Both arms
/// finish with `GXBegin(0x80 /*GX_QUADS*/, 0, 4)` (`0x801C5570`) and four
/// vertices of three floats each pushed to `0xCC008000`, followed by an index
/// byte 0..3 whenever `r21` is set.
///
/// # Arguments
/// * `this` - render/range owner (`r3`, kept in `r15`): its vtable slots
///   `+0x10`/`+0x14` hand out the node iterators and its byte `+0xD0` decides
///   whether the vertex index byte is emitted.
/// * `arg4` - source actor (`r4`, kept in `r16`): 3x4 matrix at `+0x00`, float
///   offset at `+0x88` and a 3-vector at `+0x8C`.
/// * `arg5` - scene/container (`r5`, kept in `r17`): `[arg5+0x24]+0x9C` is the
///   attribute record read for every gate.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x801C9900`, `0x801C1160` (twice), `0x802960F0`, `0x8029ED70`,
/// `0x80294440`, `0x801C0540`, `0x802966F0` (twice), `0x802961E0`,
/// `0x8029BAB0` (once per drawn node) and `0x801C5570` (twice); the frame slots
/// above; the two owner vtable calls with their returned function pointers; and
/// up to 32 write-gather FIFO stores per node.
///
/// # Safety
/// `arg4` must be readable for `0x30` bytes plus `+0x88..+0x90`; `arg5` must
/// hold a live object at `+0x24` whose `+0x9C` record is readable for `0xAE`
/// bytes; `this` must carry a vtable with valid `+0x10`/`+0x14` slots and be
/// readable at `+0xD0`; every node the iterator yields must be readable through
/// `+0xC8` and every material through `+0x24 -> +0x9C`; the GX FIFO must exist.
///
/// # Confidence
/// medium - the structure, guards, masks, call shapes and store order are literal
/// in `work/dol/main.elf` at `0x8029D340..0x8029DD34`, and the five callees
/// (`0x8029BAB0`, `0x80294440`, `0x802960F0`, `0x802961E0`, `0x802966F0`) are
/// documented in `render::gx_band`; `0x8029ED70` is unclassified (`// unknown:`)
/// and the quad's geometric meaning is inferred from the corner signs.
pub unsafe fn draw_material_quads_8029d340(this: u32, arg4: u32, arg5: u32) {
    let arg4_view = Obj802a2940Arg4::at(arg4 as usize);
    let arg5_view = Obj8029f7e0Descriptor::at(arg5 as usize);
    let obj8029f7e0 = Obj8029f7e0::at(this as usize);
    // Write-gather FIFO: `lis r31,0xCC01` with `stfs ...,-0x8000(r31)`.
    const GX_FIFO: usize = 0xCC00_8000;
    // sdata2 constants this body reads (`r2 = 0x80433080`).
    const TWO52: f64 = 4503599627370496.0; // 0x8042EF68
    const TWO52_31: f64 = 4503601774854144.0; // 0x8042EF60, 2^52 + 2^31
    const EPS: f64 = 1.1920928955078125e-7; // 0x8042EF54, 0x34000000
    const ANGLE_STEP: f32 = 0.024543693; // 0x8042EF58, 0x3CC90FDB = 2*pi/256

    let rsqrt = platform::guest_fn!(0x8023_7BA0, fn(f32) -> f32);
    let column_length = platform::guest_fn!(0x8029_66F0, fn(u32, u32) -> f32);
    let sincos = platform::guest_fn!(0x8029_61E0, fn(u32, u32, f32));

    let frame = GuestLocal::at_frame_unwritten(0, [0u8; 0x2E0]);
    let f = frame.as_ptr() as u32;
    let fw = |offset: u32| (f + offset) as usize;

    // 0x8029D3E4: the source matrix copy plus the two int-to-double biases.
    let mut i = 0u32;
    while i < 12 {
        write_u32(fw(0x110 + 4 * i), read_u32((arg4 + 4 * i) as usize));
        i += 1;
    }
    write_u32(fw(0x140), 0x4330_0000);
    write_u32(fw(0x148), 0x4330_0000);

    // 0x8029D458: the translation-offset arm is skipped for a zero scale.
    if arg4_view.z_offset() != 0.0 {
        // 0x8029D46C: seven-word projection record, then dispatch on its head.
        platform::call1(0x801C_9900, f + 0x90);
        match read_f32(fw(0x90)) as i32 {
            0 => {
                // 0x8029D4A0: transform the node vector by the source matrix.
                platform::call3(0x801C_1160, arg4, arg4 + 0x8C, f + 0x84);
                let normal = platform::call2(0x8029_60F0, f + 0x84, f + 0x84);
                if normal != 0 {
                    let scale = arg4_view.z_offset();
                    let z = read_f32(fw(0x8C));
                    let sx = platform::fmuls(read_f32(fw(0x84)) as f64, scale as f64);
                    let sy = platform::fmuls(read_f32(fw(0x88)) as f64, scale as f64);
                    let sz = platform::fmuls(z as f64, scale as f64);
                    // 0x8029D4CC: a positive z takes the subtracting arm.
                    if !(z >= 0.0) {
                        write_f32(
                            fw(0x11C),
                            platform::fsubs(read_f32(fw(0x11C)) as f64, sx as f64),
                        );
                        write_f32(
                            fw(0x12C),
                            platform::fsubs(read_f32(fw(0x12C)) as f64, sy as f64),
                        );
                        write_f32(
                            fw(0x13C),
                            platform::fsubs(read_f32(fw(0x13C)) as f64, sz as f64),
                        );
                    } else {
                        write_f32(
                            fw(0x11C),
                            platform::fadds(read_f32(fw(0x11C)) as f64, sx as f64),
                        );
                        write_f32(
                            fw(0x12C),
                            platform::fadds(read_f32(fw(0x12C)) as f64, sy as f64),
                        );
                        write_f32(
                            fw(0x13C),
                            platform::fadds(read_f32(fw(0x13C)) as f64, sz as f64),
                        );
                    }
                } else {
                    // 0x8029D558: the vector collapsed, so only z moves.
                    write_f32(
                        fw(0x13C),
                        platform::fadds(
                            read_f32(fw(0x13C)) as f64,
                            arg4_view.z_offset() as f64,
                        ),
                    );
                }
            }
            1 => {
                // 0x8029D56C: the same z-only arm, a second literal copy.
                write_f32(
                    fw(0x13C),
                    platform::fadds(
                        read_f32(fw(0x13C)) as f64,
                        arg4_view.z_offset() as f64,
                    ),
                );
            }
            _ => {}
        }
    }

    // 0x8029D57C: per-frame setup hook and the attribute record.
    let record = arg5_view.material().wrapping_add(0x9C);
    let record_view = Obj8029f7e0Selection::at(record as usize);
    // unknown: `0x8029ED70` is a three-argument wrapper (it forwards to
    // `0x8029B340` with `[r5+0x24]+0x9C`); its role is not established.
    platform::call3(0x8029_ED70, this, arg4, arg5);

    // 0x8029D594: the record's two signed bytes as hundredths, in x/y order (`xoris r0,r0,0x8000`).
    let byte_a9 = record_view.pivot_x() as i8 as i32 as u32;
    let byte_aa = record_view.pivot_y() as i8 as i32 as u32;
    write_u32(fw(0x144), byte_a9 ^ 0x8000_0000);
    write_u32(fw(0x14C), byte_aa ^ 0x8000_0000);
    let offset_x = platform::fsubs(
        f64::from_bits(0x4330_0000_0000_0000 | (byte_a9 ^ 0x8000_0000) as u64),
        TWO52_31,
    ) / 100.0;
    let offset_y = platform::fsubs(
        f64::from_bits(0x4330_0000_0000_0000 | (byte_aa ^ 0x8000_0000) as u64),
        TWO52_31,
    ) / 100.0;
    write_f32(fw(0x10), offset_x);
    write_f32(fw(0x14), offset_y);

    // 0x8029D5C0: `[this+0xD0] != 0`, latched for the vertex index bytes.
    let indexed = obj8029f7e0.unk_d0() != 0;

    // 0x8029D5F4: scene matrix, then `arg4`'s copy times it into `+0xE0`.
    platform::call2(0x8029_4440, arg5, f + 0xE0);
    platform::call3(0x801C_0540, f + 0x110, f + 0xE0, f + 0xE0);
    let length_0 = column_length(f + 0xE0, 0);
    let length_1 = column_length(f + 0xE0, 1);

    // 0x8029D624: the roll comes from the y entries of the first two rows.
    let y_0 = read_f32(fw(0x114));
    let y_1 = read_f32(fw(0x124));
    let y_0_sq = platform::fmuls(y_0 as f64, y_0 as f64) as f64;
    let y_1_sq = platform::fmuls(y_1 as f64, y_1 as f64) as f64;
    let length_sq = platform::fadds(y_0_sq, y_1_sq);
    let mut length = 0.0f32;
    if length_sq > 0.0 {
        // `fcmpo`/`cror`/`bt` guard, then `x * rsqrt(x)` per `0x80237BA0`.
        length = platform::fmuls(length_sq as f64, rsqrt(length_sq) as f64);
    }

    // 0x8029D65C: mode 3 (or a zero length) keeps the identity pair.
    let mut roll_sin = 0.0f32;
    let mut roll_cos = 1.0f32;
    if record_view.selector() != 3 && length != 0.0 {
        // 0x8029D680: `fres` plus one Newton-Raphson step.
        let estimate = 1.0f32 / length;
        let square = platform::fmuls(estimate as f64, estimate as f64) as f64;
        let inverse = platform::fnmsubs(
            length as f64,
            square,
            platform::fadds(estimate as f64, estimate as f64) as f64,
        );
        roll_sin = platform::fmuls(-y_0 as f64, inverse as f64);
        roll_cos = platform::fmuls(y_1 as f64, inverse as f64);
    }

    // 0x8029D6A4: the owner hands out the begin/next function pointers.
    let vtable = obj8029f7e0.unk_0() as usize;
    let attribute_mask = (record_view.flags() & 0x800) as u32;
    let begin = platform::call2(read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_FIRST_PARTICLE_FUNC) as usize, this, attribute_mask) as usize;
    let next = platform::call2(read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_NEXT_PARTICLE_FUNC) as usize, this, attribute_mask) as usize;
    // r4 is the leftover mask for this call, so only r3 is modelled.
    let mut node = platform::call1(begin, arg5);

    // 0x8029DC88: walk the node list until the next handle is null.
    let mut force = 1u32;
    while node != 0 {
        'node: {
            let material = Obj802a2940Node::at(node as usize).holder();
            let material_view = Obj8029f7e0Descriptor::at(material as usize);
            let size_x = Obj802a2940Node::at(node as usize).size_x();
            let size_y = Obj802a2940Node::at(node as usize).size_y();
            let shape = platform::fmuls(size_x as f64, size_y as f64);
            let extent_a = platform::fmuls(
                shape as f64,
                material_view.scale_x() as f64,
            );
            // 0x8029D75C: below sdata2 FLT_EPSILON the node is skipped.
            if (extent_a as f64) < EPS {
                break 'node;
            }

            // 0x8029D760: the axis selector picks which size pair to use.
            let holder = material_view.material() as usize;
            let holder_view = Obj8029f7e0Material::at(holder);
            let axis = holder_view.flags() & 0x6000;
            let extent = match axis {
                0x4000 => platform::fmuls(
                    Obj802a2940Node::at(node as usize).unk_34() as f64,
                    size_y as f64,
                ),
                0x2000 => platform::fmuls(
                    size_x as f64,
                    Obj802a2940Node::at(node as usize).unk_3c() as f64,
                ),
                0x6000 => platform::fmuls(size_x as f64, size_y as f64),
                _ => platform::fmuls(
                    Obj802a2940Node::at(node as usize).unk_34() as f64,
                    Obj802a2940Node::at(node as usize).unk_3c() as f64,
                ),
            };
            let extent_b = platform::fmuls(
                extent as f64,
                material_view.scale_y() as f64,
            );
            if (extent_b as f64) < EPS {
                break 'node;
            }

            // 0x8029D7DC: material setup; `force` is only set on the first pass.
            platform::call6(0x8029_BAB0, this, node, record, arg4, force, 0);
            force = 0;

            // 0x8029D7E8: the node position, then the per-axis byte angles.
            write_f32(fw(0x18), Obj802a2940Node::at(node as usize).unk_40());
            write_f32(fw(0x1C), Obj802a2940Node::at(node as usize).unk_44());
            write_f32(fw(0x20), Obj802a2940Node::at(node as usize).unk_48());

            let angle_x = Obj802a2940Node::at(node as usize).spin_x() as u32;
            if angle_x != 0 {
                // 0x8029D808: low word at `+0x144`, bias word already at `+0x140`.
                write_u32(fw(0x144), angle_x);
                let radians = platform::fsubs(
                    f64::from_bits(0x4330_0000_0000_0000 | angle_x as u64),
                    TWO52,
                );
                let radians = platform::fmuls(ANGLE_STEP as f64, radians as f64);
                write_f32(
                    fw(0x18),
                    platform::fadds(read_f32(fw(0x18)) as f64, radians as f64),
                );
            }
            let angle_y = Obj802a2940Node::at(node as usize).spin_y() as u32;
            if angle_y != 0 {
                write_u32(fw(0x14C), angle_y);
                let radians = platform::fsubs(
                    f64::from_bits(0x4330_0000_0000_0000 | angle_y as u64),
                    TWO52,
                );
                let radians = platform::fmuls(ANGLE_STEP as f64, radians as f64);
                write_f32(
                    fw(0x1C),
                    platform::fadds(read_f32(fw(0x1C)) as f64, radians as f64),
                );
            }
            let angle_z = Obj802a2940Node::at(node as usize).spin_z() as u32;
            if angle_z != 0 {
                write_u32(fw(0x144), angle_z);
                let radians = platform::fsubs(
                    f64::from_bits(0x4330_0000_0000_0000 | angle_z as u64),
                    TWO52,
                );
                let radians = platform::fmuls(ANGLE_STEP as f64, radians as f64);
                write_f32(
                    fw(0x20),
                    platform::fadds(read_f32(fw(0x20)) as f64, radians as f64),
                );
            }

            // 0x8029D870: the material's own translate offsets.
            let material_z = platform::fadds(
                read_f32(fw(0x20)) as f64,
                material_view.rot_offset_z() as f64,
            );
            let material_x = platform::fadds(
                read_f32(fw(0x18)) as f64,
                material_view.rot_offset_x() as f64,
            );
            let material_y = platform::fadds(
                read_f32(fw(0x1C)) as f64,
                material_view.rot_offset_y() as f64,
            );
            write_f32(fw(0x18), material_x);
            write_f32(fw(0x1C), material_y);
            write_f32(fw(0x20), material_z);

            if material_z != 0.0 {
                // 0x8029D8AC: rotated quad about the transformed node vector.
                platform::call3(0x801C_1160, f + 0xE0, node + 0xAC, f + 0x24);
                let half_a = platform::fmuls(length_0 as f64, roll_cos as f64);
                let half_b = platform::fmuls(length_0 as f64, roll_sin as f64);
                let delta_x = read_f32(fw(0x10));
                let half_c = platform::fmuls(length_1 as f64, roll_cos as f64);
                let delta_y = read_f32(fw(0x14));
                let half_d = platform::fmuls(length_1 as f64, roll_sin as f64);
                // 0x8029D8D8: sin/cos of `-z`; r3 is the sine, r4 the cosine.
                sincos(f + 0x0C, f + 0x08, -material_z);
                let cos = read_f32(fw(0x08));
                let sin = read_f32(fw(0x0C));

                let term_a = platform::fmuls(cos as f64, extent_a as f64);
                let position_x = read_f32(fw(0x24));
                let term_b = platform::fmuls(sin as f64, extent_a as f64);
                let position_z = read_f32(fw(0x2C));
                let term_c = platform::fmuls(cos as f64, extent_b as f64);
                let position_y = read_f32(fw(0x28));
                let term_d = platform::fmuls(sin as f64, extent_b as f64);

                let scaled_a = platform::fmuls(term_a as f64, delta_x as f64);
                write_f32(fw(0x38), position_z);
                let scaled_b = platform::fmuls(term_b as f64, delta_x as f64);
                let rest_x = platform::fsubs(delta_x as f64, scaled_a as f64);
                let scaled_d = platform::fmuls(term_d as f64, delta_y as f64);
                write_f32(fw(0x44), 0.0);
                let rest_y = platform::fadds(delta_y as f64, scaled_b as f64);
                let scaled_c = platform::fmuls(term_c as f64, delta_y as f64);
                write_f32(fw(0x50), 0.0);
                let cross = platform::fsubs(rest_x as f64, scaled_d as f64);
                let side_a = platform::fmuls(half_a as f64, term_a as f64);
                let along = platform::fsubs(rest_y as f64, scaled_c as f64);
                let side_b = platform::fmuls(half_a as f64, term_d as f64);
                let arm_a = platform::fmuls(half_a as f64, cross as f64);
                let corner_a = platform::fmuls(half_d as f64, along as f64);
                let arm_b = platform::fmuls(half_b as f64, cross as f64);
                let corner_b = platform::fmuls(half_c as f64, along as f64);
                let sum_a = platform::fadds(arm_a as f64, corner_a as f64);
                let diff_a = platform::fsubs(side_a as f64, side_b as f64);
                let sum_b = platform::fadds(side_a as f64, side_b as f64);
                let diff_b = platform::fsubs(arm_b as f64, corner_b as f64);
                // 0x8029D908/D918 store the two scalars as doubles (`stfd`) at
                // `+0x160`/`+0x168`; 0x8029D974/D998 load them back.
                let double_x = (position_x as f64).to_bits();
                let double_y = (position_y as f64).to_bits();
                write_u32(fw(0x160), (double_x >> 32) as u32);
                write_u32(fw(0x164), double_x as u32);
                write_u32(fw(0x168), (double_y >> 32) as u32);
                write_u32(fw(0x16C), double_y as u32);
                let term_e = platform::fmuls(half_b as f64, term_a as f64);
                let term_f = platform::fmuls(half_b as f64, term_d as f64);
                let corner_x = platform::fadds(position_x as f64, sum_a as f64);
                let half_e = platform::fmuls(half_d as f64, term_b as f64);
                let half_f = platform::fmuls(half_c as f64, term_b as f64);
                write_f32(fw(0x30), corner_x);
                let minus_e = platform::fsubs(term_e as f64, term_f as f64);
                let plus_e = platform::fadds(term_e as f64, term_f as f64);
                let half_g = platform::fmuls(half_c as f64, term_c as f64);
                let corner_y = platform::fadds(position_y as f64, diff_b as f64);
                // observed 0x8029D9AC: `stfs f28,0x34(r1)`, the corner's y; the
                // vertex block below reads it back.
                write_f32(fw(0x34), corner_y);
                let half_h = platform::fmuls(half_d as f64, term_c as f64);
                let first_x = platform::fsubs(diff_a as f64, half_e as f64);
                let second_x = platform::fsubs(sum_b as f64, half_e as f64);
                let shift_a = platform::fadds(half_f as f64, minus_e as f64);
                let shift_b = platform::fadds(half_f as f64, plus_e as f64);
                let third_x = platform::fsubs(first_x as f64, half_h as f64);
                let fourth_x = platform::fadds(half_h as f64, second_x as f64);
                let first_y = platform::fadds(half_g as f64, shift_a as f64);
                write_f32(fw(0x3C), third_x);
                let first_z = platform::fsubs(shift_b as f64, half_g as f64);
                write_f32(fw(0x40), first_y);
                write_f32(fw(0x48), fourth_x);
                write_f32(fw(0x4C), first_z);

                // 0x8029D9DC: `GXBegin(GX_QUADS, GX_VTXFMT0, 4)`.
                platform::call3(0x801C_5570, 0x80, 0, 4);

                // vertex 0 = frame+0x30 - frame+0x3C
                write_f32(
                    fw(0x78),
                    platform::fsubs(read_f32(fw(0x30)) as f64, read_f32(fw(0x3C)) as f64),
                );
                write_f32(
                    fw(0x7C),
                    platform::fsubs(read_f32(fw(0x34)) as f64, read_f32(fw(0x40)) as f64),
                );
                write_f32(
                    fw(0x80),
                    platform::fsubs(read_f32(fw(0x38)) as f64, read_f32(fw(0x44)) as f64),
                );
                write_f32(GX_FIFO, read_f32(fw(0x78)));
                write_f32(GX_FIFO, read_f32(fw(0x7C)));
                write_f32(GX_FIFO, read_f32(fw(0x80)));
                if indexed {
                    write_u8(GX_FIFO, 0);
                }

                // vertex 1 = frame+0x30 - frame+0x48
                write_f32(
                    fw(0x6C),
                    platform::fsubs(read_f32(fw(0x30)) as f64, read_f32(fw(0x48)) as f64),
                );
                write_f32(
                    fw(0x70),
                    platform::fsubs(read_f32(fw(0x34)) as f64, read_f32(fw(0x4C)) as f64),
                );
                write_f32(
                    fw(0x74),
                    platform::fsubs(read_f32(fw(0x38)) as f64, read_f32(fw(0x50)) as f64),
                );
                write_f32(GX_FIFO, read_f32(fw(0x6C)));
                write_f32(GX_FIFO, read_f32(fw(0x70)));
                write_f32(GX_FIFO, read_f32(fw(0x74)));
                if indexed {
                    write_u8(GX_FIFO, 1);
                }

                // vertex 2 = frame+0x30 + frame+0x3C
                write_f32(
                    fw(0x60),
                    platform::fadds(read_f32(fw(0x30)) as f64, read_f32(fw(0x3C)) as f64),
                );
                write_f32(
                    fw(0x64),
                    platform::fadds(read_f32(fw(0x34)) as f64, read_f32(fw(0x40)) as f64),
                );
                write_f32(
                    fw(0x68),
                    platform::fadds(read_f32(fw(0x38)) as f64, read_f32(fw(0x44)) as f64),
                );
                write_f32(GX_FIFO, read_f32(fw(0x60)));
                write_f32(GX_FIFO, read_f32(fw(0x64)));
                write_f32(GX_FIFO, read_f32(fw(0x68)));
                if indexed {
                    write_u8(GX_FIFO, 2);
                }

                // vertex 3 = frame+0x30 + frame+0x48
                write_f32(
                    fw(0x54),
                    platform::fadds(read_f32(fw(0x30)) as f64, read_f32(fw(0x48)) as f64),
                );
                write_f32(
                    fw(0x58),
                    platform::fadds(read_f32(fw(0x34)) as f64, read_f32(fw(0x4C)) as f64),
                );
                write_f32(
                    fw(0x5C),
                    platform::fadds(read_f32(fw(0x38)) as f64, read_f32(fw(0x50)) as f64),
                );
                write_f32(GX_FIFO, read_f32(fw(0x54)));
                write_f32(GX_FIFO, read_f32(fw(0x58)));
                write_f32(GX_FIFO, read_f32(fw(0x5C)));
                if indexed {
                    write_u8(GX_FIFO, 3);
                }
            } else {
                // 0x8029DB04: flat quad straight from the scene matrix rows.
                let vector_x = Obj802a2940Node::at(node as usize).unk_ac();
                let vector_y = Obj802a2940Node::at(node as usize).unk_b0();
                let vector_z = Obj802a2940Node::at(node as usize).unk_b4();
                let m00 = read_f32(fw(0xE0));
                let m01 = read_f32(fw(0xE4));
                let m02 = read_f32(fw(0xE8));
                let m03 = read_f32(fw(0xEC));
                let m10 = read_f32(fw(0xF0));
                let m11 = read_f32(fw(0xF4));
                let m12 = read_f32(fw(0xF8));
                let m13 = read_f32(fw(0xFC));
                let m20 = read_f32(fw(0x100));
                let m21 = read_f32(fw(0x104));
                let m22 = read_f32(fw(0x108));
                let m23 = read_f32(fw(0x10C));

                // `ps_mul`/`ps_madd`/`ps_sum0`: `psq_l f1,0xB4(r18),1,0` loads
                // `(z, 1.0)`, so lane 1 adds the row's translation `m*3`.
                let row0 = platform::fadds(
                    platform::fmadds(
                        m02 as f64,
                        vector_z as f64,
                        platform::fmuls(m00 as f64, vector_x as f64) as f64,
                    ) as f64,
                    platform::fmadds(
                        m03 as f64,
                        1.0,
                        platform::fmuls(m01 as f64, vector_y as f64) as f64,
                    ) as f64,
                );
                let row1 = platform::fadds(
                    platform::fmadds(
                        m12 as f64,
                        vector_z as f64,
                        platform::fmuls(m10 as f64, vector_x as f64) as f64,
                    ) as f64,
                    platform::fmadds(
                        m13 as f64,
                        1.0,
                        platform::fmuls(m11 as f64, vector_y as f64) as f64,
                    ) as f64,
                );
                let row2 = platform::fadds(
                    platform::fmadds(
                        m22 as f64,
                        vector_z as f64,
                        platform::fmuls(m20 as f64, vector_x as f64) as f64,
                    ) as f64,
                    platform::fmadds(
                        m23 as f64,
                        1.0,
                        platform::fmuls(m21 as f64, vector_y as f64) as f64,
                    ) as f64,
                );

                // `ps_muls0`/`ps_merge01`/`ps_muls1`/`ps_merge10` pairs.
                // f20 is column 1's length and f21 column 0's (`fmr` after
                // each `bl 0x802966F0`): f24 = (sin, cos) * f20, f25 = * f21.
                let pair_a0 = platform::fmuls(roll_sin as f64, length_1 as f64);
                let pair_a1 = platform::fmuls(roll_cos as f64, length_1 as f64);
                // `ps_merge01 f24,f24,-f24`: (sin*l1, -(cos*l1)).
                let merged_a = (pair_a0, -pair_a1);
                let pair_b0 = platform::fmuls(roll_sin as f64, length_0 as f64);
                let pair_b1 = platform::fmuls(roll_cos as f64, length_0 as f64);
                let merged_b = (pair_b1, pair_b0);

                // `ps_nmsub` over the (extent_a, extent_b) pair and the deltas.
                let residual = (
                    platform::fsubs(
                        offset_x as f64,
                        platform::fmuls(extent_a as f64, offset_x as f64) as f64,
                    ),
                    platform::fsubs(
                        offset_y as f64,
                        platform::fmuls(extent_b as f64, offset_y as f64) as f64,
                    ),
                );
                let term_0 = (
                    platform::fmuls(merged_b.0 as f64, extent_a as f64),
                    platform::fmuls(merged_b.1 as f64, extent_a as f64),
                );
                let term_1 = (
                    platform::fmuls(merged_a.0 as f64, extent_b as f64),
                    platform::fmuls(merged_a.1 as f64, extent_b as f64),
                );
                let sum_term = (
                    platform::fadds(term_0.0 as f64, term_1.0 as f64),
                    platform::fadds(term_0.1 as f64, term_1.1 as f64),
                );
                let diff_term = (
                    platform::fadds(term_0.0 as f64, (-term_1.0) as f64),
                    platform::fadds(term_0.1 as f64, (-term_1.1) as f64),
                );
                // `ps_madds0 f26,f25,f27,f14` adds the transformed (row0, row1)
                // (`ps_merge00 f14,f6,f12`), before f14 becomes the sum term.
                let biased = (
                    platform::fmadds(merged_b.0 as f64, residual.0 as f64, row0 as f64),
                    platform::fmadds(merged_b.1 as f64, residual.0 as f64, row1 as f64),
                );
                let centre = (
                    platform::fmadds(merged_a.0 as f64, residual.1 as f64, biased.0 as f64),
                    platform::fmadds(merged_a.1 as f64, residual.1 as f64, biased.1 as f64),
                );

                // 0x8029DB9C: four corners sharing the row-2 z.
                write_f32(
                    fw(0xB0),
                    platform::fsubs(centre.0 as f64, diff_term.0 as f64),
                );
                write_f32(
                    fw(0xB4),
                    platform::fsubs(centre.1 as f64, diff_term.1 as f64),
                );
                write_f32(fw(0xB8), row2);
                write_f32(
                    fw(0xBC),
                    platform::fsubs(centre.0 as f64, sum_term.0 as f64),
                );
                write_f32(
                    fw(0xC0),
                    platform::fsubs(centre.1 as f64, sum_term.1 as f64),
                );
                write_f32(fw(0xC4), row2);
                write_f32(
                    fw(0xC8),
                    platform::fadds(centre.0 as f64, diff_term.0 as f64),
                );
                write_f32(
                    fw(0xCC),
                    platform::fadds(centre.1 as f64, diff_term.1 as f64),
                );
                write_f32(fw(0xD0), row2);
                write_f32(
                    fw(0xD4),
                    platform::fadds(centre.0 as f64, sum_term.0 as f64),
                );
                write_f32(
                    fw(0xD8),
                    platform::fadds(centre.1 as f64, sum_term.1 as f64),
                );
                write_f32(fw(0xDC), row2);

                // 0x8029DBCC: `GXBegin(GX_QUADS, GX_VTXFMT0, 4)`.
                platform::call3(0x801C_5570, 0x80, 0, 4);

                write_f32(GX_FIFO, read_f32(fw(0xB0)));
                write_f32(GX_FIFO, read_f32(fw(0xB4)));
                write_f32(GX_FIFO, read_f32(fw(0xB8)));
                if indexed {
                    write_u8(GX_FIFO, 0);
                }
                write_f32(GX_FIFO, read_f32(fw(0xBC)));
                write_f32(GX_FIFO, read_f32(fw(0xC0)));
                write_f32(GX_FIFO, read_f32(fw(0xC4)));
                if indexed {
                    write_u8(GX_FIFO, 1);
                }
                write_f32(GX_FIFO, read_f32(fw(0xC8)));
                write_f32(GX_FIFO, read_f32(fw(0xCC)));
                write_f32(GX_FIFO, read_f32(fw(0xD0)));
                if indexed {
                    write_u8(GX_FIFO, 2);
                }
                write_f32(GX_FIFO, read_f32(fw(0xD4)));
                write_f32(GX_FIFO, read_f32(fw(0xD8)));
                write_f32(GX_FIFO, read_f32(fw(0xDC)));
                if indexed {
                    write_u8(GX_FIFO, 3);
                }
            }
        }
        // 0x8029DC70: `next(scene, node)`, then the null test at 0x8029DC88.
        node = platform::call2(next, arg5, node);
    }
}

/// Draws one immediate-mode particle quad set for `manager`: folds the
/// caller's `+0x88` camera offset into a twelve-word matrix copy, loads the
/// node pose, then walks the particle chain building four scaled, rotated
/// corner rows per node and pushing them through the GX FIFO.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8029DD40`.
/// - Address: `0x8029DD40`, extent `0x864` bytes, ending at the `bclr 20,0` at
///   `0x8029E5A0`; the next start is `0x8029E5B0`.
/// - Table: none - no pointer-table word holds `0x8029DD40`. The only
///   reference in the image is the tail branch `b 0x8029DD40` at `0x8029D330`,
///   the `[[manager+0x24]+0x149] == 1` arm of the draw-mode dispatch (its mode
///   `2` arm tail-branches to `0x8029E5B0`).
/// - Removed: the modelled `_savegpr_14` prologue call (`0x802DCD40`) and the
///   `_restgpr_14` epilogue call (`0x802DCD8C`), the eighteen `f18..f31` spill
///   slots and the `0x43300000` int-to-float seed words at `r1+0x110`/`0x118`.
/// - Observed: `stwu r1,-0x250`. The caller's twelve words (`r4+0x00..0x2C`)
///   are copied to `r1+0xE0`; when `[r4+0x88] != 0` the projection-kind block
///   runs - `0x801C9900` writes a kind to `r1+0x90` (`fctiwz`), kind `0` takes
///   `0x801C1160(r4, r4+0x8C, r1+0x84)` then `0x802960F0` and adds, or
///   subtracts when `[r1+0x8C] > 0`, the three `tmp * +0x88` products into the
///   third column at `r1+0xEC/0xFC/0x10C`; kind `1` adds `+0x88` to
///   `r1+0x10C`; other kinds do nothing. That is the block
///   [`p15_adjust_fourth`] models here and in `update_and_render_nodes_802a4f70`/`update_and_render_nodes_802a9e10`.
///   Then `state = [[r5+0x24]+0x9C]`, `0x8029ED70(this, r4, r5)` sets the GX
///   state, the signed descriptor bytes `state+0xA9/+0xAA` become the pivots
///   (divided by the `100.0f` at `0x8042EF4C`), `[this+0xD0] != 0` is decided
///   by the `neg`/`or`/`rlwinm 1,31,31` bit test, `0x80294440(r5, r1+0xB0)`
///   loads the node pose, `0x801C0540(r1+0xE0, r1+0xB0, r1+0xB0)` writes
///   pose*pose over the copy, and two `0x802966F0(r1+0xB0, 0/1)` calls give the
///   pose column lengths. From `matrix[+0xF4]`/`[+0x104]` the listing forms
///   `len2 = x*x + y*y` (the constant at `0x8042EF48` is `0.0f`), takes
///   `len2 * frsqrte(len2)` only when `len2 > 0`, and then a `fres` Newton
///   step `2a - len*a*a`; when `len2` is zero it uses the `1.0f` at
///   `0x8042EF50` and leaves the other component `0.0f`. The vtable `+0x10`
///   and `+0x14` closures are fetched twice with `state[0] & 0x800`, the
///   first is called with `manager` and the walk advances with
///   `second(manager, node)`. Each node with `+0x0C == 1` yields
///   `scale_x = [+0x30] * [+0x38] * holder[+0x58]` and a `scale_y` selected by
///   `[holder+0x24] {halfword +0x9C} & 0x6000` (`0x4000`, `0x2000`, `0x6000`
///   and default arms) times `holder[+0x5C]`; below `f32::EPSILON` the node is
///   skipped at the `fcmpo`/`bc 12,0` pair. `0x8029BAB0(this, node, state,
///   draw_info, first, 0)` runs once per accepted node, the rotation triples
///   at `+0x40/44/48` take `2*pi/256` (`0x8042EF58`) per byte at
///   `+0x9A/9B/9C`, the holder offsets `+0x60/64/68` are added, and
///   `0x801C1160(pose, node+0xAC, r1+0x24)` transforms the node position.
///   Rows land at `r1+0x30..0x50`: with `z != 0` the `sin`/`cos` of `-z` come
///   from `0x802961E0` and rows 1/2 are the scaled rotation; with `z == 0` the
///   identity form is used. `0x801C5570(0x80, 0, 4)` opens the quad attribute,
///   then `row0-row1`, `row0-row2`, `row0+row1`, `row0+row2` are written as
///   three floats each to `0xCC008000` with a trailing byte `0..3` when
///   `[this+0xD0] != 0`. `r3` is `0` at every exit (`mr r18,r3` plus the
///   `while node != 0` test).
///
/// # Arguments
/// * `this` - draw strategy: vtable `+0x10`/`+0x14` yield the first/next
///   particle closures; byte `+0xD0` is the textured-quad flag (`r3`).
/// * `draw_info` - camera record: the twelve-word matrix at `+0x00..0x2C` and
///   the `+0x88` projection offset (`r4`).
/// * `manager` - particle manager; `[[manager+0x24]+0x9C]` is the descriptor
///   (`r5` is also forwarded as the node-walk payload).
///
/// # Returns
/// Nothing. `r3` is `0` at every exit - the walk's last result is `0` when the
/// loop test fails.
///
/// # Side effects
/// GX state setup (`0x8029ED70`, `0x801C5570`), up to four matrix operations,
/// one GX attribute write, four `0x8029BAB0` calls and a stream of
/// `0xCC008000` FIFO words (three floats plus one optional byte per corner).
///
/// # Safety
/// `this`, `draw_info`, `manager`, the descriptor at `[[manager+0x24]+0x9C]`,
/// every walked node (readable through `+0xC8` and its holder through `+0x68`)
/// and the GX hardware must be live; the strategy vtable slots `+0x10`/`+0x14`
/// must return callable particle closures.
///
/// # Confidence
/// medium - every call, constant, mask, branch polarity and store is literal
/// from the listing. The roles of the `+0x58`/`+0x5C`/`+0x60` holder floats,
/// the two `0x802966F0` column lengths and the row formulas' geometry are
/// inferred from the sibling draw bodies and from `0x802966F0` itself.
pub unsafe fn draw_posed_quads_8029dd40(this: usize, draw_info: usize, manager: usize) {
    let draw_info_view = Obj802a2940Arg4::at(draw_info);
    let manager_view = Obj8029f7e0Descriptor::at(manager);
    let obj8029f7e0 = Obj8029f7e0::at(this);
    // The 0x250-byte frame: probe at +0x90, tmp vector at +0x84, node position
    // at +0x24, angle scratch at +0x08/+0x0C, pivot pair at +0x10/+0x14, three
    // corner rows at +0x30..+0x50, quad slots at +0x54..+0x80, pose at +0xB0,
    // record copy at +0xE0. The highest touched slot is the +0x120 `fctiwz`
    // scratch, so the local spans +0x08..+0x127.
    let frame = GuestLocal::at_frame_unwritten(0x08, [0u32; 72]);
    let base = (frame.as_mut_ptr() as usize).wrapping_sub(0x08);
    let base_view = Obj8029dd40::at(base);

    // 0x8029DDC4: twelve caller words, then the +0x88 offset block.
    p15_copy12(base + 0xE0, draw_info);
    if draw_info_view.z_offset() != 0.0 {
        p15_adjust_fourth(base, draw_info, 0x90, 0x84, 0xE0);
    }

    // r22 = [[manager+0x24]+0x9C]; the state descriptor.
    let state = manager_view.material() as usize + 0x9C;
    let state_view = Obj8029f7e0Selection::at(state);

    // 0x8029DF70.
    platform::call3(
        0x8029_ED70,
        this as u32,
        draw_info as u32,
        manager as u32,
    );

    // Signed hundredths at +0xA9/+0xAA, scaled by the 100.0f at 0x8042EF4C.
    let pivot_x = (state_view.pivot_x() as i8 as f32) / 100.0_f32;
    let pivot_y = (state_view.pivot_y() as i8 as f32) / 100.0_f32;
    base_view.set_unk_10(pivot_x);
    base_view.set_unk_14(pivot_y);
    // `neg`/`or`/`rlwinm r21,r0,1,31,31`: bit 30 of ((-b) | b), i.e. b != 0.
    let has_tex = obj8029f7e0.unk_d0() != 0;

    // 0x8029DFD4: node pose, then the pose squared into the record slot.
    platform::call2(0x8029_4440, manager as u32, (base + 0xB0) as u32);
    platform::call3(
        0x801C_0540,
        (base + 0xE0) as u32,
        (base + 0xB0) as u32,
        (base + 0xB0) as u32,
    );

    // 0x8029DFF0 / 0x8029E000: the pose's column lengths, returned in `f1`.
    let pose_len_x = platform::guest_fn!(0x8029_66F0usize, fn(u32, u32) -> f32)(
        (base + 0xB0) as u32,
        0,
    );
    let pose_len_y = platform::guest_fn!(0x8029_66F0usize, fn(u32, u32) -> f32)(
        (base + 0xB0) as u32,
        1,
    );

    // 0x8029E004: the direction pair at matrix +0xF4 / +0x104.
    let m5 = base_view.unk_f4();
    let m9 = base_view.unk_104();
    let len2 = platform::fadds(
        platform::fmuls(m5 as f64, m5 as f64) as f64,
        platform::fmuls(m9 as f64, m9 as f64) as f64,
    );
    let length = if len2 > 0.0 {
        // `frsqrte` then `fmuls`, the standard `__fsqrt` inline.
        let estimate = platform::guest_fn!(0x8023_7BA0usize, fn(f32) -> f32)(len2);
        platform::fmuls(len2 as f64, estimate as f64)
    } else {
        len2
    };

    // 0x8029E03C: one `fres` Newton step; a zero length falls back to 1.0/0.0.
    let (n9, n5) = if length == 0.0 {
        (1.0_f32, 0.0_f32)
    } else {
        let recip = 1.0_f32 / length;
        let square = platform::fmuls(recip as f64, recip as f64);
        let corrected = platform::fnmsubs(
            length as f64,
            square as f64,
            (recip + recip) as f64,
        );
        (
            platform::fmuls(m9 as f64, corrected as f64),
            platform::fmuls(m5 as f64, corrected as f64),
        )
    };
    let a = platform::fmuls(pose_len_y as f64, n5 as f64);
    let b = platform::fmuls(pose_len_y as f64, n9 as f64);

    // 0x8029E070: the two particle closures, then the seeded walk.
    let vtable = obj8029f7e0.unk_0() as usize;
    let mask = (state_view.flags() & 0x0800) as u32;
    let first = platform::call2(read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_FIRST_PARTICLE_FUNC) as usize, this as u32, mask);
    let vtable = obj8029f7e0.unk_0() as usize;
    let mask = (state_view.flags() & 0x0800) as u32;
    let second = platform::call2(read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_NEXT_PARTICLE_FUNC) as usize, this as u32, mask);

    let mut node = platform::call1(first as usize, manager as u32);
    let mut first_pass = 1u32;

    while node != 0 {
        if Obj802a2940Node::at(node as usize).unk_c() == 1 {
            let holder = Obj802a2940Node::at(node as usize).holder() as usize;
            let sx_raw = platform::fmuls(
                Obj802a2940Node::at(node as usize).size_x() as f64,
                Obj802a2940Node::at(node as usize).size_y() as f64,
            );
            let scale_x = platform::fmuls(
                sx_raw as f64,
                Obj8029f7e0Descriptor::at(holder).scale_x() as f64,
            );

            if !(scale_x < f32::EPSILON) {
                // `[holder+0x24] {halfword +0x9C} & 0x6000` selects the Y arm.
                let obj = Obj8029f7e0Descriptor::at(holder).material() as usize;
                let obj_view = Obj8029f7e0Material::at(obj);
                let mode = obj_view.flags() & 0x6000;
                let sy_raw = match mode {
                    0x4000 => platform::fmuls(
                        Obj802a2940Node::at(node as usize).unk_34() as f64,
                        Obj802a2940Node::at(node as usize).size_y() as f64,
                    ),
                    0x2000 => platform::fmuls(
                        Obj802a2940Node::at(node as usize).size_x() as f64,
                        Obj802a2940Node::at(node as usize).unk_3c() as f64,
                    ),
                    0x6000 => sx_raw,
                    _ => platform::fmuls(
                        Obj802a2940Node::at(node as usize).unk_34() as f64,
                        Obj802a2940Node::at(node as usize).unk_3c() as f64,
                    ),
                };
                let holder = Obj802a2940Node::at(node as usize).holder() as usize;
                let scale_y = platform::fmuls(
                    sy_raw as f64,
                    Obj8029f7e0Descriptor::at(holder).scale_y() as f64,
                );

                if !(scale_y < f32::EPSILON) {
                    // 0x8029E1A8.
                    platform::call6(
                        0x8029_BAB0,
                        this as u32,
                        node,
                        state as u32,
                        draw_info as u32,
                        first_pass,
                        0,
                    );
                    first_pass = 0;

                    // 0x8029E1AC: the three rotation triples.
                    let mut rot_x = Obj802a2940Node::at(node as usize).unk_40();
                    let mut rot_y = Obj802a2940Node::at(node as usize).unk_44();
                    let mut rot_z = Obj802a2940Node::at(node as usize).unk_48();
                    let angle_unit = 0.02454369328916073_f32;

                    let bx = Obj802a2940Node::at(node as usize).spin_x();
                    if bx != 0 {
                        rot_x = platform::fadds(
                            rot_x as f64,
                            platform::fmuls(angle_unit as f64, bx as f32 as f64) as f64,
                        );
                    }
                    let by = Obj802a2940Node::at(node as usize).spin_y();
                    if by != 0 {
                        rot_y = platform::fadds(
                            rot_y as f64,
                            platform::fmuls(angle_unit as f64, by as f32 as f64) as f64,
                        );
                    }
                    let bz = Obj802a2940Node::at(node as usize).spin_z();
                    if bz != 0 {
                        rot_z = platform::fadds(
                            rot_z as f64,
                            platform::fmuls(angle_unit as f64, bz as f32 as f64) as f64,
                        );
                    }

                    // 0x8029E23C: the holder's +0x60/+0x64/+0x68 offsets.
                    let holder = Obj802a2940Node::at(node as usize).holder() as usize;
                    let z = platform::fadds(
                        rot_z as f64,
                        Obj8029f7e0Descriptor::at(holder).rot_offset_z() as f64,
                    );
                    let y = platform::fadds(
                        rot_y as f64,
                        Obj8029f7e0Descriptor::at(holder).rot_offset_y() as f64,
                    );
                    let x = platform::fadds(
                        rot_x as f64,
                        Obj8029f7e0Descriptor::at(holder).rot_offset_x() as f64,
                    );
                    base_view.set_unk_18(x);
                    base_view.set_unk_1c(y);
                    base_view.set_unk_20(z);

                    // 0x8029E27C: transform node+0xAC by the pose into +0x24.
                    platform::call3(
                        0x801C_1160,
                        (base + 0xB0) as u32,
                        (node as usize + 0xAC) as u32,
                        (base + 0x24) as u32,
                    );

                    let p0 = base_view.unk_24();
                    let p1 = base_view.unk_28();
                    let p2 = base_view.unk_2c();
                    let pivot_x = base_view.unk_10();
                    let pivot_y = base_view.unk_14();

                    if z != 0.0 {
                        // 0x8029E29C: sin/cos of the negated z angle.
                        platform::guest_fn!(0x8029_61E0usize, fn(u32, u32, f32))(
                            (base + 0x08) as u32,
                            (base + 0x0C) as u32,
                            -z,
                        );
                        let sin = base_view.unk_8();
                        let cos = base_view.unk_c();

                        let c_sx = platform::fmuls(cos as f64, scale_x as f64);
                        let s_sx = platform::fmuls(sin as f64, scale_x as f64);
                        let c_sy = platform::fmuls(cos as f64, scale_y as f64);
                        let s_sy = platform::fmuls(sin as f64, scale_y as f64);
                        let s_sx_px = platform::fmuls(s_sx as f64, pivot_x as f64);
                        let c_sx_px = platform::fmuls(c_sx as f64, pivot_x as f64);
                        let c_sy_py = platform::fmuls(c_sy as f64, pivot_y as f64);
                        let row_y = platform::fsubs((-pivot_y) as f64, s_sx_px as f64);
                        let cross_x = platform::fsubs(pivot_x as f64, c_sx_px as f64);
                        let s_sy_py = platform::fmuls(s_sy as f64, pivot_y as f64);
                        let shift_y = platform::fadds(row_y as f64, c_sy_py as f64);
                        let plus = platform::fadds(s_sx as f64, c_sy as f64);
                        let shift_x = platform::fsubs(cross_x as f64, s_sy_py as f64);
                        let minus = platform::fsubs(s_sx as f64, c_sy as f64);
                        let d0 = platform::fmuls(a as f64, shift_y as f64);
                        let d1 = platform::fmuls(b as f64, shift_y as f64);
                        let c0 = platform::fmuls(pose_len_x as f64, shift_x as f64);
                        let e0 = platform::fsubs(c_sx as f64, s_sy as f64);
                        let e1 = platform::fadds(c_sx as f64, s_sy as f64);

                        base_view.set_unk_30(platform::fadds(p0 as f64, c0 as f64));
                        let r10 = platform::fmuls(pose_len_x as f64, e0 as f64);
                        let r20 = platform::fmuls(pose_len_x as f64, e1 as f64);
                        base_view.set_unk_34(platform::fadds(p1 as f64, d0 as f64));
                        let r11 = platform::fmuls(a as f64, plus as f64);
                        let r12 = platform::fmuls(b as f64, plus as f64);
                        base_view.set_unk_38(platform::fadds(p2 as f64, d1 as f64));
                        let r21 = platform::fmuls(a as f64, minus as f64);
                        let r22 = platform::fmuls(b as f64, minus as f64);
                        base_view.set_unk_3c(r10);
                        base_view.set_unk_40(r11);
                        base_view.set_unk_44(r12);
                        base_view.set_unk_48(r20);
                        base_view.set_unk_4c(r21);
                        base_view.set_unk_50(r22);
                    } else {
                        // 0x8029E35C: the z == 0 identity form.
                        let px_sx = platform::fmuls(pivot_x as f64, scale_x as f64);
                        let py_sy = platform::fmuls(pivot_y as f64, scale_y as f64);
                        let lx_sx = platform::fmuls(pose_len_x as f64, scale_x as f64);
                        let py_term = platform::fsubs(py_sy as f64, pivot_y as f64);
                        let px_term = platform::fsubs(pivot_x as f64, px_sx as f64);
                        let ty = platform::fmuls(a as f64, py_term as f64);
                        let tx = platform::fmuls(pose_len_x as f64, px_term as f64);
                        let tz = platform::fmuls(b as f64, py_term as f64);

                        base_view.set_unk_3c(lx_sx);
                        base_view.set_unk_48(lx_sx);
                        base_view.set_unk_34(platform::fadds(p1 as f64, ty as f64));
                        base_view.set_unk_30(platform::fadds(p0 as f64, tx as f64));
                        base_view.set_unk_38(platform::fadds(p2 as f64, tz as f64));
                        base_view.set_unk_40(platform::fmuls(a as f64, scale_y as f64));
                        base_view.set_unk_44(platform::fmuls(b as f64, scale_y as f64));
                        base_view.set_unk_4c(platform::fmuls((-a) as f64, scale_y as f64));
                        base_view.set_unk_50(platform::fmuls((-b) as f64, scale_y as f64));
                    }

                    let row0 = [
                        base_view.unk_30(),
                        base_view.unk_34(),
                        base_view.unk_38(),
                    ];
                    let row1 = [
                        base_view.unk_3c(),
                        base_view.unk_40(),
                        base_view.unk_44(),
                    ];
                    let row2 = [
                        base_view.unk_48(),
                        base_view.unk_4c(),
                        base_view.unk_50(),
                    ];

                    // 0x8029E3D0: GX attribute selector, then four corners.
                    platform::call3(0x801C_5570, 0x80, 0, 4);
                    for (slot, tex, corner) in [
                        (
                            0x78usize,
                            0u8,
                            [
                                platform::fsubs(row0[0] as f64, row1[0] as f64),
                                platform::fsubs(row0[1] as f64, row1[1] as f64),
                                platform::fsubs(row0[2] as f64, row1[2] as f64),
                            ],
                        ),
                        (
                            0x6C,
                            1,
                            [
                                platform::fsubs(row0[0] as f64, row2[0] as f64),
                                platform::fsubs(row0[1] as f64, row2[1] as f64),
                                platform::fsubs(row0[2] as f64, row2[2] as f64),
                            ],
                        ),
                        (
                            0x60,
                            2,
                            [
                                platform::fadds(row0[0] as f64, row1[0] as f64),
                                platform::fadds(row0[1] as f64, row1[1] as f64),
                                platform::fadds(row0[2] as f64, row1[2] as f64),
                            ],
                        ),
                        (
                            0x54,
                            3,
                            [
                                platform::fadds(row0[0] as f64, row2[0] as f64),
                                platform::fadds(row0[1] as f64, row2[1] as f64),
                                platform::fadds(row0[2] as f64, row2[2] as f64),
                            ],
                        ),
                    ] {
                        for (index, value) in corner.iter().enumerate() {
                            Obj8029dd40Base::at(base + index * 0x4).set_unk_0_by_1(slot, *value);
                        }
                        for index in 0..3 {
                            write_f32(0xCC00_8000, Obj8029dd40Base::at(base + index * 0x4).unk_0_by_1(slot));
                        }
                        if has_tex {
                            write_u8(0xCC00_8000, tex);
                        }
                    }
                }
            }
        }

        // 0x8029E4FC: advance with the `+0x14` closure.
        node = platform::call2(second as usize, manager as u32, node);
    }
}

/// Draws the descriptor's record list as camera-facing quads in one GX stream.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8029E5B0`.
/// - Address: `0x8029E5B0`, extent `0x7C0` bytes, ending at the `bclr 20,0` at
///   `0x8029ED6C`; the next start is `0x8029ED70`.
/// - Table: none observed - no word in the loaded image holds `0x8029E5B0`
///   (the `0x8035_xxxx` tables are bss and filled at run time).
///
/// # Observed
/// `stwu r1,-0x300(r1)` plus `bl 0x802DCD40`/`bl 0x802DCD8C`, which are only the
/// MSL `_savegpr_14`/`_restgpr_14` spill helpers (`stw r14,-0x48(r11)` ladder),
/// so the frame saves carry no semantics. Stage 1 copies the twelve floats at
/// `record+0x00..0x2C` to `r1+0xF0` and, while `record+0x88` differs from the
/// `sdata2` zero (`fcmpu` + `beq`, unordered counts as equal), folds a probed
/// direction into elements 3/7/11: `0x801C9900` writes the mode word at
/// `r1+0xA0`, `fctiwz` + `cmpi 0`/`cmpi 1` selects the arms, mode 0 runs
/// `0x801C1160(record, record+0x8C, r1+0x7C)` then `0x802960F0` in place and
/// mode 1 (or a zero-length normalise) only adds `+0x88` to `r1+0x11C`. Stage 2
/// reads `state = *(descriptor+0x24)+0x9C`, calls `0x8029ED70(this, record,
/// descriptor)`, converts the two `extsb` bytes `state+0xA9`/`state+0xAA`
/// through the `0x4330_0000`/`xoris 0x8000` pair and `fdivs 100.0f`, turns
/// `this+0xD0` into a 0/1 word (`neg`/`or`/`rlwinm 1,31,31`), fills `r1+0xC0`
/// with `0x80294440(descriptor, r1+0xC0)`, multiplies with `0x801C0540` whose
/// destination is `r5` (so `r1+0xC0 = record matrix * world` while the copy at
/// `r1+0xF0` survives), takes the two basis lengths with `0x802966F0` and builds
/// the `r1+0x120` draw object with `0x8029CFC0`. Stage 3 issues three virtual
/// calls on `this`: `+0x18` returns the per-record projector, `+0x10`/`+0x14`
/// return the begin/next iterator factories, both fed `*(u16*)state & 0x800`,
/// and the factory results are themselves called with `(descriptor)` and
/// `(descriptor, entry)`. Stage 4 walks the list: `+0xC == 1`, two
/// `blt`-against-`FLT_EPSILON` gates over `(item+0x30*item+0x38)*holder+0x58`
/// and `span*holder+0x5C`, a `& 0x6000` two-bit dispatch choosing which pair of
/// `+0x30..0x3C` forms the span (the `0x6000` case reuses the first product),
/// `0x8029BAB0(this, entry, state, record, first, 0)`, the projector into
/// `r1+0x94`, `0x80238420(out, world, out)`, the `x²+y²` direction with
/// `0x80237BA0` and `fres` + one fused `ps_nmsub`, the optional `state+0xB0`
/// crown term `1.0 + 0.5*|d|^3/depth` from the `+0xAC`/`+0xB8` difference, the
/// four corner offsets from both basis lengths and both angle fractions, then
/// `GXBegin(0x80, 0, 4)` and four `x,y,z` `stfs` to `0xCC008000`, each followed
/// by a `stb` corner index only while `this+0xD0` is set.
///
/// # Arguments
/// * `this` - dispatch object: vtable at `+0x00`, the skinning byte at `+0xD0`
///   (`r3`).
/// * `record` - caller record: the twelve-word matrix at `+0x00..0x2C`, the
///   fold scale at `+0x88` and the probe vector at `+0x8C` (`r4`).
/// * `descriptor` - list owner; `*(descriptor+0x24)+0x9C` is the state block
///   (`r5`).
///
/// # Returns
/// Nothing - the guest never writes `r3` before the epilogue.
///
/// # Side effects
/// Writes the `r1+0xF0` matrix copy, the `r1+0xC0` world matrix, the `r1+0x120`
/// draw object, and streams four vertices into the GX FIFO at `0xCC008000`.
///
/// # Safety
/// `this` must expose a live vtable with `+0x10`, `+0x14` and `+0x18`, the
/// descriptor a readable state block through `+0x9C` and `+0xB0`, and every
/// record a readable `+0xC8` holder. The frame slots must not alias the
/// callees' own stack use; the FIFO must be open for an attribute write.
///
/// # Confidence
/// medium - the copy, both scale gates, the `& 0x6000` dispatch, every product,
/// the FIFO stores and the vertex-index byte are literal; the roles of
/// `0x8029ED70`, `0x8029BAB0`, `0x8029CFC0`, `0x80294440` and the three vtable
/// slots are inferred from their argument registers only.
pub unsafe fn draw_basis_quads_8029e5b0(this: usize, record: usize, descriptor: usize) {
    let record_view = Obj802a2940Arg4::at(record);
    let descriptor_view = Obj8029f7e0Descriptor::at(descriptor);
    let obj8029f7e0 = Obj8029f7e0::at(this);
    // observed 0x8029E63C..0x8029E700: `sdata2` at `r2-0x4138` and `r2-0x40D0`.
    let zero = read_f32(0x8042_EF48) as f64; // 0.0f
    let percent = read_f32(0x8042_EF4C) as f64; // 100.0f
    let one = read_f32(0x8042_EF50) as f64; // 1.0f
    let epsilon = read_f32(0x8042_EF54) as f64; // 1.1920929e-7f
    let half = read_f32(0x8042_EF70) as f64; // 0.5f

    // Frame slots: mode word 0xA0, angle fractions 0x08/0x0C, direction 0x7C,
    // projected point 0x10, record position 0x94, world 0xC0, matrix copy 0xF0,
    // prepared object 0x120; the MSL spill at 0x1F8..0x23C is not modelled.
    let frame = GuestLocal::at_frame(0x0008, [0u8; 0x238]);
    let frame_addr = frame.as_mut_ptr() as usize;

    // observed 0x8029E624..0x8029E690: twelve `lwz`/`stw` pairs.
    p15_copy12(frame_addr + 0xF0, record);
    // observed 0x8029E694..0x8029E7AC: `fcmpu` against zero, then the block that
    // folds the probed direction into the fourth component of each row.
    if record_view.z_offset() != 0.0 {
        p15_adjust_fourth(frame_addr, record, 0xA0, 0x7C, 0xF0);
    }

    // observed 0x8029E7B0..0x8029E7C4: `r22 = *(descriptor+0x24)+0x9C`, then
    // `bl 0x8029ED70` with `r3 = this`, `r4 = record`, `r5 = descriptor`.
    // unknown: 0x8029ED70 binds the sprite's GX state before the batch.
    let state = descriptor_view.material() as usize + 0x9C;
    let state_view = Obj8029f7e0Selection::at(state);
    platform::call3(
        0x8029_ED70,
        this as u32,
        record as u32,
        descriptor as u32,
    );

    // observed 0x8029E7C8..0x8029E830: two `lbz`+`extsb` bytes become singles
    // through the `0x4330_0000`/`xoris 0x8000` pair, then `fdivs` by 100.0f.
    let angle_a = ((state_view.pivot_x() as i8 as f32) as f64 / percent) as f32;
    let angle_b = ((state_view.pivot_y() as i8 as f32) as f64 / percent) as f32;
    // observed 0x8029E7DC..0x8029E80C: `neg r6,r7` / `or` / `rlwinm 1,31,31`.
    let skinned = obj8029f7e0.unk_d0() != 0;

    // observed 0x8029E814..0x8029E834: `r4 = r1+0xC0`, `r3` still `descriptor`.
    // unknown: 0x80294440 fills the owner's 3x4 matrix into its second argument.
    platform::call2(0x8029_4440, descriptor as u32, (frame_addr + 0xC0) as u32);
    // observed 0x8029E838..0x8029E844: `0x801C0540(r1+0xF0, r1+0xC0, r1+0xC0)`;
    // the helper stores through `r5`, so `r1+0xC0` receives the product.
    platform::call3(
        0x801C_0540,
        (frame_addr + 0xF0) as u32,
        (frame_addr + 0xC0) as u32,
        (frame_addr + 0xC0) as u32,
    );
    // observed 0x8029E848..0x8029E864: `0x802966F0(world, 0)` and `(world, 1)`
    // return the lengths of the first two basis columns.
    let column0 =
        crate::platform::guest_fn!(0x8029_66F0usize, fn(u32, u32) -> f32)(
            (frame_addr + 0xC0) as u32,
            0,
        );
    let column1 =
        crate::platform::guest_fn!(0x8029_66F0usize, fn(u32, u32) -> f32)(
            (frame_addr + 0xC0) as u32,
            1,
        );
    // observed 0x8029E868..0x8029E874: `(r1+0x120, r1+0xF0, descriptor)`.
    // unknown: 0x8029CFC0 builds a 0xC0-byte draw object; the projector fills it.
    platform::call3(
        0x8029_CFC0,
        (frame_addr + 0x120) as u32,
        (frame_addr + 0xF0) as u32,
        descriptor as u32,
    );

    // observed 0x8029E878..0x8029E8E4: three virtual calls on `this`; the last
    // two receive `*(u16 *)state & 0x800`, the first receives `descriptor`.
    let vtable = obj8029f7e0.unk_0() as usize;
    let projector = platform::call2(
        read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_CALC_AHEAD_FUNC) as usize,
        this as u32,
        descriptor as u32,
    ) as usize;
    let mask = (state_view.flags() & 0x0800) as u32;
    let vtable = obj8029f7e0.unk_0() as usize;
    let begin = platform::call2(read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_FIRST_PARTICLE_FUNC) as usize, this as u32, mask) as usize;
    let vtable = obj8029f7e0.unk_0() as usize;
    let next = platform::call2(read_u32(vtable + crate::game::vslot::NW4R_EF_DRAW_STRATEGY_GET_NEXT_PARTICLE_FUNC) as usize, this as u32, mask) as usize;
    // observed 0x8029E8D8..0x8029E8E4 and 0x8029ECD8..0x8029ECEC: the two
    // factories return function pointers, called with one and two arguments.
    let begin = crate::platform::guest_fn!(begin, fn(u32) -> u32);
    let next = crate::platform::guest_fn!(next, fn(u32, u32) -> u32);

    let mut entry = begin(descriptor as u32) as usize;
    let mut first = 1u32; // r19, cleared after the first `0x8029BAB0`
    while entry != 0 {
        // observed 0x8029E924..0x8029E92C: `cmpi 1` on the record state.
        if Obj802a2940Node::at(entry).unk_c() == 1 {
            let holder = Obj802a2940Node::at(entry).holder() as usize;
            let holder_view = Obj8029f7e0Descriptor::at(holder);
            let width = Obj802a2940Node::at(entry).size_x();
            let height = Obj802a2940Node::at(entry).size_y();
            let pair = platform::fmuls(width as f64, height as f64);
            // observed 0x8029E938..0x8029E94C: `fmuls` by `holder+0x58`, `blt`
            // against `FLT_EPSILON` skips the record.
            let area = platform::fmuls(pair as f64, holder_view.scale_x() as f64);
            if !((area as f64) < epsilon) {
                // observed 0x8029E950..0x8029E99C: `lhz 0x9C` masked to bits
                // 17..18, `cmpi 0x4000`/`0x2000`/`0x6000`, default last.
                let mode = read_u16(holder_view.material() as usize + 0x9C) & 0x6000;
                let span = match mode {
                    0x4000 => platform::fmuls(Obj802a2940Node::at(entry).unk_34() as f64, height as f64),
                    0x2000 => platform::fmuls(width as f64, Obj802a2940Node::at(entry).unk_3c() as f64),
                    0x6000 => pair,
                    _ => platform::fmuls(
                        Obj802a2940Node::at(entry).unk_34() as f64,
                        Obj802a2940Node::at(entry).unk_3c() as f64,
                    ),
                };
                // observed 0x8029E9A0..0x8029E9AC: `fmuls` by `holder+0x5C`.
                let depth = platform::fmuls(span as f64, holder_view.scale_y() as f64);
                if !((depth as f64) < epsilon) {
                    // observed 0x8029E9B0..0x8029E9C8: `r7 = r19` (first flag).
                    // unknown: 0x8029BAB0 submits one record (`r8 = 0`).
                    platform::call6(
                        0x8029_BAB0,
                        this as u32,
                        entry as u32,
                        state as u32,
                        record as u32,
                        first,
                        0,
                    );
                    first = 0;
                    // observed 0x8029E9CC..0x8029E9E4: `r21` writes the record
                    // position to `r1+0x94` from the `r1+0x120` object.
                    platform::call3(
                        projector,
                        (frame_addr + 0x94) as u32,
                        (frame_addr + 0x120) as u32,
                        entry as u32,
                    );
                    // observed 0x8029E9E8..0x8029E9F4: `(out, world, out)`.
                    platform::call3(
                        0x8023_8420,
                        (frame_addr + 0x94) as u32,
                        (frame_addr + 0xC0) as u32,
                        (frame_addr + 0x94) as u32,
                    );

                    // observed 0x8029E9F8..0x8029EA28: `x²+y²`, `fcmpo`+`cror
                    // 2,0,2`, then `0x80237BA0` and `len²*root` when positive.
                    let x = read_f32(frame_addr + 0x94);
                    let y = read_f32(frame_addr + 0x98);
                    let planar = platform::fadds(
                        platform::fmuls(x as f64, x as f64) as f64,
                        platform::fmuls(y as f64, y as f64) as f64,
                    ) as f64;
                    let length = if planar > zero {
                        let root =
                            crate::platform::guest_fn!(0x8023_7BA0usize, fn(f32) -> f32)(
                                planar as f32,
                            );
                        platform::fmuls(planar, root as f64) as f64
                    } else {
                        zero
                    };
                    // observed 0x8029EA2C..0x8029EA60: `fcmpu` against zero picks
                    // the `(0.0, 1.0)` fallback, otherwise one `fres` and one
                    // fused `ps_nmsub` give the reciprocal.
                    let mut across = zero;
                    let mut rise = one;
                    if length != zero {
                        let estimate = (1.0 / length) as f32 as f64; // `fres`
                        let doubled = platform::fadds(estimate, estimate) as f64;
                        let squared = platform::fmuls(estimate, estimate) as f64;
                        let inverse = platform::fnmsubs(squared, length, doubled) as f64;
                        across = platform::fmuls(
                            -(read_f32(frame_addr + 0x94) as f64),
                            inverse,
                        ) as f64;
                        rise = platform::fmuls(read_f32(frame_addr + 0x98) as f64, inverse) as f64;
                    }

                    // observed 0x8029EA64..0x8029EAEC: the `state+0xB0` byte gates
                    // `1.0 + 0.5*|d|^3/depth`, with `d` the difference of the two
                    // record vectors at `+0xAC` and `+0xB8`.
                    let mut height_factor = one;
                    if state_view.unk_b0() != 0 {
                        let dx = platform::fsubs(
                            Obj802a2940Node::at(entry).unk_ac() as f64,
                            Obj802a2940Node::at(entry).unk_b8() as f64,
                        );
                        let dy = platform::fsubs(
                            Obj802a2940Node::at(entry).unk_b0() as f64,
                            Obj802a2940Node::at(entry).unk_bc() as f64,
                        );
                        let dz = platform::fsubs(
                            Obj802a2940Node::at(entry).unk_b4() as f64,
                            Obj802a2940Node::at(entry).unk_c0() as f64,
                        );
                        let length2 = platform::fadds(
                            platform::fmadds(
                                dx as f64,
                                dx as f64,
                                platform::fmuls(dy as f64, dy as f64) as f64,
                            ) as f64,
                            platform::fmuls(dz as f64, dz as f64) as f64,
                        ) as f64;
                        let bulge = if length2 > zero {
                            let root =
                                crate::platform::guest_fn!(0x8023_7BA0usize, fn(f32) -> f32)(
                                    length2 as f32,
                                );
                            platform::fmuls(length2, root as f64) as f64
                        } else {
                            zero
                        };
                        let quarter = platform::fmuls(half, bulge) as f64;
                        height_factor =
                            platform::fadds(height_factor, (quarter / depth as f64)) as f64;
                    }

                    // observed 0x8029EAF0..0x8029EAFC: the `+0xAC` vector through
                    // the rotation part of the world matrix into `r1+0x10`.
                    platform::call3(
                        0x801C_1160,
                        (frame_addr + 0xC0) as u32,
                        (entry + 0xAC) as u32,
                        (frame_addr + 0x10) as u32,
                    );

                    // observed 0x8029EB00..0x8029EBB0: the corner offsets, one
                    // `fmuls` per product; `f25` is `area`, `f24` is `depth`.
                    let a = angle_a as f64;
                    let b = angle_b as f64;
                    let side = platform::fmuls(column0 as f64, rise) as f64; // f11
                    let axis = platform::fmuls(column0 as f64, across) as f64; // f0
                    let other_side = platform::fmuls(column1 as f64, rise) as f64; // f10
                    let other_axis = platform::fmuls(column1 as f64, across) as f64; // f9
                    let tilt =
                        platform::fsubs(platform::fadds(height_factor, b) as f64, one) as f64;
                    let depth_step =
                        platform::fsubs(platform::fmuls(depth as f64, tilt) as f64, b) as f64;
                    let fade =
                        platform::fsubs(a, platform::fmuls(area as f64, a) as f64) as f64;
                    let along = platform::fmuls(side as f64, fade) as f64; // f5
                    let across_fade = platform::fmuls(axis as f64, fade) as f64; // f8
                    let side_out = platform::fmuls(other_side as f64, depth_step) as f64; // f7
                    let other_out = platform::fmuls(other_axis as f64, depth_step) as f64; // f4
                    let other_depth = platform::fmuls(other_side as f64, depth as f64) as f64; // f2
                    let side_area = platform::fmuls(side as f64, area as f64) as f64; // f10
                    let other_axis_depth =
                        platform::fmuls(other_axis as f64, depth as f64) as f64; // f1
                    let side_rise = platform::fmuls(height_factor, other_axis_depth) as f64; // f9
                    let other_rise = platform::fmuls(height_factor, other_depth) as f64; // f0
                    let axis_area = platform::fmuls(axis as f64, area as f64) as f64; // f4
                    let cx = platform::fadds(
                        read_f32(frame_addr + 0x10) as f64,
                        platform::fadds(along, other_out) as f64,
                    );
                    let cy = platform::fadds(
                        read_f32(frame_addr + 0x14) as f64,
                        platform::fsubs(across_fade, side_out) as f64,
                    );
                    let ux = platform::fsubs(side_area, side_rise);
                    let uy = platform::fadds(axis_area, other_rise);
                    let vx = platform::fadds(side_area, side_rise);
                    let vy = platform::fsubs(axis_area, other_rise);
                    let z = read_f32(frame_addr + 0x18);

                    // observed 0x8029EB5C..0x8029ECCC: `GXBegin(0x80,0,4)` then the
                    // four `x,y,z` triples (`ps_sub`/`ps_add` are single precision)
                    // and, while `r30` is set, the `stb` corner index 0..3.
                    platform::call3(0x801C_5570, 0x80, 0, 4);
                    let corners = [
                        (cx - ux, cy - uy),
                        (cx - vx, cy - vy),
                        (cx + ux, cy + uy),
                        (cx + vx, cy + vy),
                    ];
                    for (index, (corner_x, corner_y)) in corners.iter().enumerate() {
                        write_f32(0xCC00_8000, *corner_x);
                        write_f32(0xCC00_8000, *corner_y);
                        write_f32(0xCC00_8000, z);
                        if skinned {
                            write_u8(0xCC00_8000, index as u8);
                        }
                    }
                }
            }
        }
        // observed 0x8029ECD8..0x8029ECEC: every record advances, drawn or not.
        entry = next(descriptor as u32, entry as u32) as usize;
    }
}

/// Builds a stream-view object over the reader's word at `+0x108`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026E000`.
/// - Address: `0x8026E000`, extent `96` bytes, ending at the `bclr 20,0` at
///   `0x8026E05C`; the next start is the eight-byte `li r3,0`/`bclr` stub at
///   `0x8026E060` (slot 5 of the same vtable).
/// - Table: slot `4` of the six-word method array at `0x8034EC98` (header
///   `0x8034EC90`, the `SIBLING_READER_VTABLE` that `0x8026DD60` installs in
///   `src/resource/archive.rs`); slot 3 is `0x8026E070` (`li r3,0x20` +
///   `bclr`, the `0x20` this body bounds-checks `r5` against).
///   `docs/UNTABLED_POINTER_TABLES.md` records the address as the
///   call-site-only gap `gap:0x8026e000` (group 7, entry `0x8026E2B0`,
///   1,676 B), so no pointer word names the body itself.
/// - Observed: `lwz r0,0x108(r3)` + `cmpi 0` + `bne` return `0` when the
///   reader's `+0x108` word is null; `cmpli r5,0x20` + `bge` return `0` when
///   `r5` is at least `0x20`; `cmpi r4,0` + `mr r3,r4` + `beqlr` return a null
///   destination unchanged. The success path loads `0x8035EC30` with
///   `lis`/`addi` into `r5`, `li r8,0`, computes `r0 = r6 + word(reader+0x108)`
///   with `add r0,r6,r0`, then stores: `0x8035EC30` at `+0`, a zero byte at
///   `+4`, zero words at `+0xC`, `+0x10` and `+0x1C`, `r0` at `+0x14` and `r7`
///   at `+0x18`, and returns `r4`. The neighbouring leaf `0x8026E080` clears
///   exactly `+0x14`, `+0x18` and `+0x1C` again.
///
/// # Arguments
/// * `reader` - sibling archive reader (`r3`); only its word at `+0x108` is
///   read. That word is the one `0x8026DE90` clears before `0x802756E0`, and
///   `0x8026DD60` clears when it constructs the reader.
/// * `object` - destination record, at least `0x20` bytes (`r4`); may be null.
/// * `index` - must be below the `0x20` that slot 3 returns (`r5`); not stored.
/// * `offset` - added to the `+0x108` word and stored at `+0x14` (`r6`).
/// * `value` - stored verbatim at `+0x18` (`r7`).
///
/// # Returns
/// `object`, or `0` on a null `+0x108` word, an out-of-range `index`, or a null
/// `object`.
///
/// # Safety
/// `reader` must be readable at `+0x108` and `object` writable through
/// `+0x1F`. `// unknown:` whether the `+0x108` word is the mount-stream block
/// base or the current stream offset; the archive notes describe it as an
/// offset word that the reader resets, while the DVD sibling keeps its block at
/// `+0x108`.
///
/// # Confidence
/// medium - guards, the `lis`/`addi` constant, all seven stores and the
/// `r3 = r4` return are literal; only the meaning of the `+0x108` word and of
/// `index` is inferred.
pub unsafe fn init_stream_view_8026e000(
    reader: usize,
    object: usize,
    index: u32,
    offset: u32,
    value: u32,
) -> usize {
    let reader_view = Obj8026e000Reader::at(reader);
    let object_view = Obj8026e0a0::at(object);
    let stream = reader_view.stream();
    if stream == 0 {
        return 0;
    }
    if index < 0x20 {
        return 0;
    }
    if object == 0 {
        return object;
    }
    object_view.set_unk_0(0x8034_EC30);
    object_view.set_unk_4(0);
    object_view.set_unk_c(0);
    object_view.set_unk_10(0);
    object_view.set_start(offset.wrapping_add(stream));
    object_view.set_end(value);
    object_view.set_cursor(0);
    object
}

/// Returns the direction routine selected by the node state byte.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8029EE40`.
/// - Address: `0x8029EE40`, extent `124` bytes, ending at the `bclr 20,0` at
///   `0x8029EEB8`; a zero word at `0x8029EEBC` precedes the next start
///   `0x8029EEC0` (`normalise_vector_difference_8029eec0`).
/// - Table: slot `4` of the five-word method array at `0x8034F6E8` (header
///   `0x8034F6E0`, installed by the constructor at `0x8029D2C0`). Slot 0 is
///   the staged deleting destructor `free_if_flagged_8029f420`,
///   slot 1 is the state dispatcher `0x8029D300` (whose `+0x149` ladder
///   tail-branches to the three bodies of call-site-only group 1 in
///   `docs/UNTABLED_POINTER_TABLES.md`), slots 2/3 are `0x8029CE80` and
///   `0x8029CEA0`. The doc has no run-inventory row for this array; the
///   neighbouring `0x8034F708` row (5 words, 1 entry, 268 B) is the same
///   family.
/// - Observed: `lwz r3,0x24(r4)` then `lbz r0,0x14A(r3)`; a
///   `cmpi`/`bc 12,2` ladder of 0..4 with a final `b 0x8029EEB0`, each arm a
///   `lis r3,0x802A` + `addi` pair: 0 -> `-4416` = `0x8029EEC0`,
///   1 -> `-4192` = `0x8029EFA0`, 2 -> `-4000` = `0x8029F060` (untranslated),
///   3 -> `-3968` = `0x8029F080`, 4 -> `-3680` = `0x8029F1A0`, default ->
///   `0x8029EEC0`. The doc's unreferenced group 13 (`gap:0x8029ee40`, 4
///   entries) lists exactly four of those five targets.
///
/// # Arguments
/// * `_this` - r3; never read, because the vtable slot receives the queried
///   object in `r4`.
/// * `object` - r4; its word at `+0x24` names the node whose byte `+0x14A` is
///   the state.
///
/// # Returns
/// The address of the direction routine for states 0..4; every other state
/// returns `0x8029EEC0` (the two-triple tangent).
///
/// # Safety
/// `object` must be readable at `+0x24` and the word there must name a node
/// readable at `+0x14A`; the returned pointer must only be called with the
/// `(out, owner, points)` triple its sibling bodies expect.
///
/// # Confidence
/// high - the load, the byte read, five compares and five `lis`/`addi` targets
/// are literal; only the "state" name is inferred from the sibling dispatcher.
pub unsafe fn select_routine_by_state_8029ee40(_this: usize, object: usize) -> usize {
    let object_view = Obj8029f7e0Descriptor::at(object);
    let node = object_view.material() as usize;
    let node_view = Obj8029f7e0Material::at(node);
    match node_view.unk_14a() {
        0 => 0x8029_EEC0,
        1 => 0x8029_EFA0,
        2 => 0x8029_F060,
        3 => 0x8029_F080,
        4 => 0x8029_F1A0,
        _ => 0x8029_EEC0,
    }
}

/// Returns the direction routine selected by the node state byte.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A1790`.
/// - Address: `0x802A1790`, extent `152` bytes, ending at the `bclr 20,0` at
///   `0x802A1824`; one zero word at `0x802A1828` precedes the next start
///   `0x802A1830` (`copy_vector_b0_802a1830`). `set9.txt` listed the padding word
///   `0x802A178C` in front of it.
/// - Table: slot `4` of the five-word method array at `0x8034F708` (header
///   `0x8034F700`, installed by the constructor at `0x8029F460`).
///   `docs/UNTABLED_POINTER_TABLES.md` "Complete run inventory" row
///   `0x8034f708` gives 5 words / 1 entry / 268 B; slot 0 `0x802A1860` is the
///   array's deleting destructor and slot 1 is `0x8029F7E0`.
/// - Observed: `lwz r3,0x24(r4)` + `lbz r0,0x14A(r3)` then the same ladder as
///   [`select_routine_by_state_8029ee40`] with two extra arms: `cmpi 5` and `cmpi 7` both branch to
///   the `addi 6192` arm (`0x802A1830`, the plain triple copy), `cmpi 6`
///   branches to `-3680` (`0x8029F1A0`), and the default arm `b 0x802A181C`
///   returns `0x8029EEC0`. States 0..3 return `0x8029EEC0`, `0x8029EFA0`,
///   `0x8029F060` and `0x8029F080` from the `-4416`/`-4192`/`-4000`/`-3968`
///   pairs.
///
/// # Arguments
/// * `_this` - r3; never read.
/// * `object` - r4; its word at `+0x24` names the node whose byte `+0x14A` is
///   the state.
///
/// # Returns
/// The address of the direction routine for state 0..7; other states return
/// `0x8029EEC0`.
///
/// # Safety
/// `object` must be readable at `+0x24` and the node readable at `+0x14A`.
///
/// # Confidence
/// high - the seven compares and every `lis`/`addi` target are literal; the
/// state name and the routines' roles come from the sibling bodies.
pub unsafe fn select_routine_by_state_802a1790(_this: usize, object: usize) -> usize {
    let object_view = Obj8029f7e0Descriptor::at(object);
    let node = object_view.material() as usize;
    let node_view = Obj8029f7e0Material::at(node);
    match node_view.unk_14a() {
        0 => 0x8029_EEC0,
        1 => 0x8029_EFA0,
        2 => 0x8029_F060,
        3 => 0x8029_F080,
        5 | 7 => 0x802A_1830,
        6 => 0x8029_F1A0,
        _ => 0x8029_EEC0,
    }
}

/// Returns the direction routine selected by the node state byte.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802A5AC0`.
/// - Address: `0x802A5AC0`, extent `204` bytes, ending at the `bclr 20,0` at
///   `0x802A5B88`; one zero word at `0x802A5B8C` precedes the next start
///   `0x802A5B90` (`normalise_list_direction_802a5b90`). `set9.txt` listed the padding word
///   `0x802A5ABC` in front of it.
/// - Table: slot `4` of the five-word method array at `0x8034F770` (header
///   `0x8034F768`, installed by `0x802A2DA0`).
///   `docs/UNTABLED_POINTER_TABLES.md` tier-3 row and inventory row
///   `0x8034f770` give 5 words / 2 entries / 2,272 B; slot 0 `0x802A6430` is
///   the staged deleting destructor.
/// - Observed: `lwz r3,0x24(r4)` + `lbz r0,0x14A(r3)` feeds the same ladder;
///   states 0/1/2 return `0x8029EEC0`/`0x8029EFA0`/`0x8029F060`, state 3
///   branches to `addi 23440` = `0x802A5B90`, states 5 and 7 to `addi 6192` =
///   `0x802A1830`. State 6 enters a second ladder on `lbz r0,0x14E(r3)` with
///   `rlwinm r0,r0,0,29,31` (`& 7`): 1 -> `addi 24368` = `0x802A5F30`,
///   2 -> `addi 25088` = `0x802A6200`, default -> `addi 23728` = `0x802A5CB0`.
///   The outer default `b 0x802A5B80` returns `0x8029EEC0`. All four of the
///   `0x802A` targets are the doc's unreferenced group 14 entries for
///   `gap:0x802a5abc` (`0x802A5B90`, `0x802A5CB0`, `0x802A5F30`, `0x802A6200`).
///
/// # Arguments
/// * `_this` - r3; never read.
/// * `object` - r4; its word at `+0x24` names the node; `+0x14A` is the state
///   and `+0x14E` (masked with `7`) the sub-mode of state 6.
///
/// # Returns
/// The address of the direction routine for state 0..7.
///
/// # Safety
/// `object` must be readable at `+0x24`; the node must be readable at `+0x14A`
/// and, for state 6, at `+0x14E`.
///
/// # Confidence
/// high - every compare, mask and `lis`/`addi` target is literal; the state
/// and sub-mode names are inferred.
pub unsafe fn select_routine_by_state_802a5ac0(_this: usize, object: usize) -> usize {
    let object_view = Obj8029f7e0Descriptor::at(object);
    let node = object_view.material() as usize;
    let node_view = Obj8029f7e0Material::at(node);
    match node_view.unk_14a() {
        0 => 0x8029_EEC0,
        1 => 0x8029_EFA0,
        2 => 0x8029_F060,
        3 => 0x802A_5B90,
        5 | 7 => 0x802A_1830,
        6 => match node_view.draw_mode() & 0x07 {
            1 => 0x802A_5F30,
            2 => 0x802A_6200,
            _ => 0x802A_5CB0,
        },
        _ => 0x8029_EEC0,
    }
}

/// Returns the direction routine selected by the node state byte.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802AAAE0`.
/// - Address: `0x802AAAE0`, extent `204` bytes, ending at the `bclr 20,0` at
///   `0x802AABA8`; one zero word at `0x802AABAC` precedes the next start
///   `0x802AABB0` (`normalise_list_direction_802aabb0`). `set9.txt` listed the padding word
///   `0x802AAADC` in front of it.
/// - Table: slot `4` of the five-word method array at `0x8034F790` (header
///   `0x8034F788`, installed by `0x802A6470`).
///   `docs/UNTABLED_POINTER_TABLES.md` tier-3 row and inventory row
///   `0x8034f790` give 5 words / 2 entries / 2,648 B; slot 0 `0x802AB450` is
///   the staged deleting destructor.
/// - Observed: the same `lwz r3,0x24(r4)` + `lbz r0,0x14A(r3)` ladder; states
///   0/1/2 return `0x8029EEC0`/`0x8029EFA0`/`0x8029F060`, state 3 branches to
///   `lis 0x802B` + `addi -21584` = `0x802AABB0`, states 5 and 7 to `0x802A1830`
///   (`addi 6192`). State 6 re-reads `lbz r0,0x14E(r3)`, masks with
///   `rlwinm 0,29,31` (`& 7`) and returns 1 -> `addi -20656` = `0x802AAF50`,
///   2 -> `addi -19936` = `0x802AB220`, default -> `addi -21296` =
///   `0x802AACD0`. The outer default `b 0x802AABA0` returns `0x8029EEC0`, and
///   the four `0x802A`/`0x802B` targets are the doc's unreferenced group 15
///   entries for `gap:0x802aaadc`.
///
/// # Arguments
/// * `_this` - r3; never read.
/// * `object` - r4; its word at `+0x24` names the node; `+0x14A` is the state
///   and `+0x14E` (masked with `7`) the sub-mode of state 6.
///
/// # Returns
/// The address of the direction routine for state 0..7.
///
/// # Safety
/// `object` must be readable at `+0x24`; the node must be readable at `+0x14A`
/// and, for state 6, at `+0x14E`.
///
/// # Confidence
/// high - every compare, mask and `lis`/`addi` target is literal; the state
/// and sub-mode names are inferred.
pub unsafe fn select_routine_by_state_802aaae0(_this: usize, object: usize) -> usize {
    let object_view = Obj8029f7e0Descriptor::at(object);
    let node = object_view.material() as usize;
    let node_view = Obj8029f7e0Material::at(node);
    match node_view.unk_14a() {
        0 => 0x8029_EEC0,
        1 => 0x8029_EFA0,
        2 => 0x8029_F060,
        3 => 0x802A_ABB0,
        5 | 7 => 0x802A_1830,
        6 => match node_view.draw_mode() & 0x07 {
            1 => 0x802A_AF50,
            2 => 0x802A_B220,
            _ => 0x802A_ACD0,
        },
        _ => 0x8029_EEC0,
    }
}

/// Tests that every bit of `mask` is clear in the word at `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x802BE140`, extent 20 bytes, ending at `blr` at `0x802BE150`.
/// - Observed: `and`; `cntlzw`; `rlwinm r3,r0,27,5,31` (keeps only the `32`
///   result, i.e. the source was zero).
/// # Returns
/// `1` when `(word & mask) == 0`, else `0`.
/// # Confidence
/// high - the ops are a literal `cntlzw`-based zero test; the
///   `rlwinm` narrowing is reproduced instruction-for-instruction.
pub unsafe fn test_word_bits_clear_802be140(this: usize, mask: u32) -> u32 {
    let obj802be140 = Obj802be140::at(this);
    let z = (obj802be140.unk_18() & mask).leading_zeros();
    (z.wrapping_shl(27) | (z >> 5)) & 0x07FF_FFFF
}

/// Tests that the word at `+0x18` covers `mask`.
///
/// # Original (untabled)
/// - Address: `0x802BE160`, extent 24 bytes, ending at `blr` at `0x802BE174`.
/// - Observed: `and`; `subf r0,r4,r0`; `cntlzw`; `rlwinm ...,27,5,31`.
/// # Returns
/// `1` when `(word & mask) == mask`, else `0`.
/// # Confidence
/// high - literal `cntlzw` zero test on the difference.
pub unsafe fn test_word_bits_all_set_802be160(this: usize, mask: u32) -> u32 {
    let obj802be140 = Obj802be140::at(this);
    let z = (obj802be140.unk_18() & mask).wrapping_sub(mask).leading_zeros();
    (z.wrapping_shl(27) | (z >> 5)) & 0x07FF_FFFF
}

/// Tests whether any bit of `mask` is set in the word at `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x802BE180`, extent 24 bytes, ending at `blr` at `0x802BE194`.
/// - Observed: `lwz r0,0x20(r3)`; `and r3,r4,r0`; `neg`/`or`/`rlwinm ...,1,31,31`.
/// # Returns
/// `1` when `(word & mask) != 0`, else `0`.
/// # Confidence
/// high - literal non-zero test.
pub unsafe fn test_any_mask_set_802be180(this: usize, mask: u32) -> u32 {
    let obj802be180 = Obj802be180::at(this);
    let v = obj802be180.unk_20() & mask;
    (v | v.wrapping_neg()) >> 31
}

/// Tests whether the word at `+0x18` differs from `mask`.
///
/// # Original (untabled)
/// - Address: `0x802BE1A0`, extent 28 bytes, ending at `blr` at `0x802BE1B8`.
/// - Observed: `and`; `subf` both ways; `or`; `rlwinm ...,1,31,31`.
/// # Returns
/// `1` when `(word & mask) != mask`, else `0`.
/// # Confidence
/// high - literal inequality test.
pub unsafe fn test_word_mask_differs_802be1a0(this: usize, mask: u32) -> u32 {
    let obj802be140 = Obj802be140::at(this);
    let v = obj802be140.unk_18() & mask;
    let d = v.wrapping_sub(mask) | mask.wrapping_sub(v);
    d >> 31
}

/// Tests whether any bit of `mask` is set in the word at `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x802BE1C0`, extent 24 bytes, ending at `blr` at `0x802BE1D4`.
/// - Observed: `lwz r0,0x18(r3)`; `and r3,r4,r0`; `neg`/`or`/`rlwinm ...,1,31,31`.
/// # Returns
/// `1` when `(word & mask) != 0`, else `0`.
/// # Confidence
/// high - literal non-zero test.
pub unsafe fn test_any_mask_set_802be1c0(this: usize, mask: u32) -> u32 {
    let obj802be140 = Obj802be140::at(this);
    let v = obj802be140.unk_18() & mask;
    (v | v.wrapping_neg()) >> 31
}

/// Tail-calls `0x801EA9A0` with the word at `+0x4` as its argument.
///
/// # Original (untabled)
/// - Address: `0x802BE1E0`, extent 8 bytes, ending at `b 0x801EA9A0` at `0x802BE1E4`.
/// - Observed: `lwz r3,0x4(r3)`; `b 0x801EA9A0`; `f1`/`f2` are passed on untouched, and
///   `0x801EA9A0` stores them at `+0xC8`/`+0xCC` of its record.
/// # Returns
/// the callee's `r3`.
/// # Confidence
/// high - literal tail call.
pub unsafe fn forward_to_801ea9a0_802be1e0(this: usize, x: f32, y: f32) -> u32 {
    let obj802be1e0 = Obj802be1e0::at(this);
    let target = platform::guest_fn!(0x801E_A9A0usize, fn(u32, f32, f32) -> u32);
    target(obj802be1e0.unk_4(), x, y)
}

/// Tail-calls `0x801EA980` with the word at `+0x4` as its argument.
///
/// # Original (untabled)
/// - Address: `0x802BE1F0`, extent 8 bytes, ending at `b 0x801EA980` at `0x802BE1F4`.
/// - Observed: `lwz r3,0x4(r3)`; `b 0x801EA980`; `f1`/`f2` are passed on untouched, and
///   `0x801EA980` stores them at `+0xC0`/`+0xC4` of its record.
/// # Returns
/// the callee's `r3`.
/// # Confidence
/// high - literal tail call.
pub unsafe fn forward_to_801ea980_802be1f0(this: usize, x: f32, y: f32) -> u32 {
    let obj802be1f0 = Obj802be1f0::at(this);
    let target = platform::guest_fn!(0x801E_A980usize, fn(u32, f32, f32) -> u32);
    target(obj802be1f0.unk_4(), x, y)
}

/// Tail-calls `0x801EA960` with the word at `+0x4` as its argument.
///
/// # Original (untabled)
/// - Address: `0x802BE200`, extent 8 bytes, ending at `b 0x801EA960` at `0x802BE204`.
/// - Observed: `lwz r3,0x4(r3)`; `b 0x801EA960`; `f1`/`f2` are passed on untouched, and
///   `0x801EA960` stores them at `+0xB8`/`+0xBC` of its record.
/// # Returns
/// the callee's `r3`.
/// # Confidence
/// high - literal tail call.
pub unsafe fn forward_to_801ea960_802be200(this: usize, x: f32, y: f32) -> u32 {
    let obj802be200 = Obj802be200::at(this);
    let target = platform::guest_fn!(0x801E_A960usize, fn(u32, f32, f32) -> u32);
    target(obj802be200.unk_4(), x, y)
}

/// Returns the address of the SDA word `0x8042AD00` (`r13 - 18816`).
///
/// # Original (untabled)
/// - Address `0x802677E0`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x802677E4`; the preceding word `0x802677DC` is `bclr 20,0`, and the
///   neighbour `0x802677F0` (translated) zeroes this slot.
/// - Observed: `addi r3,r13,-18816`; `bclr 20,0`, with `r13 = 0x8042F680`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The address of the SDA word, not its value.
///
/// # Safety
/// The returned address aliases mutable static storage.
///
/// # Confidence
/// high - the `r13` base is documented for this module.
pub unsafe fn return_data_8042ad00_802677e0() -> usize {
    0x8042_AD00
}

/// Copies the row `0x80309854 + index * 10` selected by `121 * f1 * (2 - f1)`.
///
/// # Original (untabled)
/// - Address `0x80267920`, extent `0x94` bytes, ending at `bclr 20,0` at
///   `0x802679B0`; the preceding word `0x8026791C` is zero.
/// - Observed: the `0x4330`/`xoris`/`fctiwz` conversion of
///   `121.0 * (f1 * (2.0 - f1))` (`2.0` is the word at `r2-0x4820` =
///   `0x8042E860`), a signed `<= 121` test clamping the negative case through
///   `srawi`/`andc`, then five `lhz`/`sth` pairs from `0x80309854 + index*10`
///   to `r5`.
/// - Ghidra: none - no `functions.tsv` row; it is a byte-for-byte twin of the
///   translated `copy_table_80309028_row_80267800`/`copy_scaled_table_row_96_80267890` with a different bound and table.
///
/// # Returns
/// Nothing; `r5` receives five halfwords.
///
/// # Safety
/// `out` must be writable for ten bytes and the table mapped.
///
/// # Confidence
/// high - the constant, the bound, the stride and the base are literal; the
/// row's meaning is not recovered.
pub unsafe fn copy_table_row_80267920(fraction: f32, _r3: u32, _r4: u32, out: usize) {
    let product = 121.0f32 * (fraction * (2.0f32 - fraction));
    let truncated = if product.is_nan()
        || product >= 2_147_483_648.0
        || product < -2_147_483_648.0
    {
        i32::MIN
    } else {
        product as i32
    };
    let index = if truncated <= 121 {
        truncated.max(0)
    } else {
        121
    } as usize;
    let row = 0x802F_9854usize + index * 10;
    for lane in 0..5 {
        Obj80267920Out::at(out).set_unk_0_by_2(lane, Obj80267920Row::at(row).unk_0_by_2(lane));
    }
}

/// Copies the row `0x80309D18 + index * 10` selected by `92 * f1 * (2 - f1)`.
///
/// # Original (untabled)
/// - Address `0x802679C0`, extent `0x94` bytes, ending at `bclr 20,0` at
///   `0x80267A50`; the preceding word `0x802679BC` is zero.
/// - Observed: the same conversion as [`copy_table_row_80267920`] with the bound `92` and
///   the table based at `0x80309D18`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// Nothing; `r5` receives five halfwords.
///
/// # Safety
/// Same as [`copy_table_row_80267920`].
///
/// # Confidence
/// high - the bound, the base and the copy shape are literal.
pub unsafe fn copy_table_row_802679c0(fraction: f32, _r3: u32, _r4: u32, out: usize) {
    let product = 92.0f32 * (fraction * (2.0f32 - fraction));
    let truncated = if product.is_nan()
        || product >= 2_147_483_648.0
        || product < -2_147_483_648.0
    {
        i32::MIN
    } else {
        product as i32
    };
    let index = if truncated <= 92 {
        truncated.max(0)
    } else {
        92
    } as usize;
    let row = 0x802F_9D18usize + index * 10;
    for lane in 0..5 {
        Obj802679c0Out::at(out).set_unk_0_by_2(lane, Obj802679c0Row::at(row).unk_0_by_2(lane));
    }
}

/// Copies the row `0x8030A0BC + index * 10` selected by `92 * f1 * (2 - f1)`.
///
/// # Original (untabled)
/// - Address `0x80267A60`, extent `0x94` bytes, ending at `bclr 20,0` at
///   `0x80267AF0`; the preceding word `0x80267A5C` is zero.
/// - Observed: the same conversion as [`copy_table_row_80267920`] with the bound `92` and
///   the table based at `0x8030A0BC`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// Nothing; `r5` receives five halfwords.
///
/// # Safety
/// Same as [`copy_table_row_80267920`].
///
/// # Confidence
/// high - the bound, the base and the copy shape are literal.
pub unsafe fn copy_table_row_80267a60(fraction: f32, _r3: u32, _r4: u32, out: usize) {
    let product = 92.0f32 * (fraction * (2.0f32 - fraction));
    let truncated = if product.is_nan()
        || product >= 2_147_483_648.0
        || product < -2_147_483_648.0
    {
        i32::MIN
    } else {
        product as i32
    };
    let index = if truncated <= 92 {
        truncated.max(0)
    } else {
        92
    } as usize;
    let row = 0x802F_A0BCusize + index * 10;
    for lane in 0..5 {
        Obj80267a60Out::at(out).set_unk_0_by_2(lane, Obj80267a60Row::at(row).unk_0_by_2(lane));
    }
}

/// Applies `value` to the cursor words `+0x18`/`+0x1C` by `mode`.
///
/// # Original (untabled)
/// - Address `0x8026E100`, extent `0x44` bytes, ending at `bclr 20,0` at
///   `0x8026E140`; the preceding word `0x8026E0FC` is zero.
/// - Observed: mode `0` stores `value` at `+0x1C`; mode `1` adds `value` to
///   `+0x1C`; mode `2` stores `*[this+0x18] - value` at `+0x1C`; any other
///   mode returns untouched.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be writable through `+0x1C`.
///
/// # Confidence
/// high - the three arms and the fall-through `blr` are literal.
pub unsafe fn apply_cursor_mode_8026e100(this: usize, value: u32, mode: u32) {
    let obj8026e0a0 = Obj8026e0a0::at(this);
    match mode {
        0 => {
            obj8026e0a0.set_cursor(value);
        }
        1 => {
            let current = obj8026e0a0.cursor();
            obj8026e0a0.set_cursor(current.wrapping_add(value));
        }
        2 => {
            let base = obj8026e0a0.end();
            obj8026e0a0.set_cursor(base.wrapping_sub(value));
        }
        _ => {}
    }
}

/// Returns the cursor word at `this + 0x1C`.
///
/// # Original (untabled)
/// - Address `0x8026E160`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8026E164`; the preceding word `0x8026E15C` is zero.
/// - Observed: `lwz r3,0x1c(r3)`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The word.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_cursor_8026e160(this: usize) -> u32 {
    let obj8026e0a0 = Obj8026e0a0::at(this);
    obj8026e0a0.cursor()
}

/// Returns `0`.
///
/// # Original (untabled)
/// - Address `0x8026E170`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8026E174`; the preceding word `0x8026E16C` is zero.
/// - Observed: `li r3,0`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_0_8026e170() -> u32 {
    0
}

/// Returns `1`.
///
/// # Original (untabled)
/// - Address `0x8026E180`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8026E184`; the preceding word `0x8026E17C` is zero.
/// - Observed: `li r3,1`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_1_8026e180() -> u32 {
    1
}

/// Returns `0`.
///
/// # Original (untabled)
/// - Address `0x8026E190`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8026E194`; the preceding word `0x8026E18C` is zero.
/// - Observed: `li r3,0`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_0_8026e190() -> u32 {
    0
}

/// Returns `1`.
///
/// # Original (untabled)
/// - Address `0x8026E1A0`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8026E1A4`; the preceding word `0x8026E19C` is zero.
/// - Observed: `li r3,1`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_1_8026e1a0() -> u32 {
    1
}

/// Returns `1`; last of the run before the translated `free_if_flagged_8026e1c0`.
///
/// # Original (untabled)
/// - Address `0x8026E1B0`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8026E1B4`; the preceding word `0x8026E1AC` is zero.
/// - Observed: `li r3,1`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_1_8026e1b0() -> u32 {
    1
}

/// Tail-calls virtual slot `+0x10` of `this`.
///
/// # Original (untabled)
/// - Address `0x8026E210`, extent `16` bytes, ending at `bcctr 20,0` at
///   `0x8026E21C`; the preceding word `0x8026E20C` is zero.
/// - Observed: `lwz r12,0(r3)`; `lwz r12,0x10(r12)`; `mtspr ctr`; `bcctr`,
///   with `r3` still the receiver.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The slot's `r3`; `r4` onward are forwarded untouched by the `bctr`.
///
/// # Safety
/// `this` must carry a valid vtable whose `+0x10` slot accepts `this`.
///
/// # Confidence
/// high - the three loads and the `bctr` are literal; the extra argument
/// registers are not modelled.
pub unsafe fn forward_virtual_slot_8026e210(this: usize) -> u32 {
    let vtable = platform::read_u32(this) as usize;
    let method = platform::read_u32(vtable + 0x10) as usize;
    platform::call1(method, this as u32)
}

/// Empty leaf; returns immediately.
///
/// # Original (untabled)
/// - Address `0x8026E220`, extent `4` bytes, the single word `bclr 20,0` at
///   `0x8026E220`; the preceding word `0x8026E21C` is `bcctr 20,0`.
/// - Observed: the whole body is `blr`; no argument register is read. The
///   thunk [`do_nothing_8026e270`] tail-branches into it.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the body is literally one word.
pub unsafe fn noop_8026e220() {}

/// Returns the byte at `this + 0xCE`.
///
/// # Original (untabled)
/// - Address `0x8026E240`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8026E244`; the preceding word `0x8026E23C` is zero.
/// - Observed: `lbz r3,0xce(r3)`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The zero-extended byte.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_mirror_flag_8026e240(this: usize) -> u32 {
    let obj80284a40 = Obj80284a40::at(this);
    obj80284a40.mirror_flag() as u32
}

/// Returns the byte at `this + 0xCD`.
///
/// # Original (untabled)
/// - Address `0x8026E250`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8026E254`; the preceding word `0x8026E24C` is zero.
/// - Observed: `lbz r3,0xcd(r3)`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The zero-extended byte.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_unk_cd_8026e250(this: usize) -> u32 {
    let obj80284a40 = Obj80284a40::at(this);
    obj80284a40.unk_cd() as u32
}

/// Returns the byte at `this + 0xCC`, the low byte of the bit mask word.
///
/// # Original (untabled)
/// - Address `0x8026E260`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8026E264`; the preceding word `0x8026E25C` is zero.
/// - Observed: `lbz r3,0xcc(r3)`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The zero-extended byte.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_unk_cc_8026e260(this: usize) -> u32 {
    let obj80284a40 = Obj80284a40::at(this);
    obj80284a40.unk_cc() as u32
}

/// Adjustor thunk: discards `this` and branches into the empty leaf.
///
/// # Original (untabled)
/// - Address `0x8026E270`, extent `8` bytes, ending at the tail
///   `b 0x8026E220` at `0x8026E274`; the preceding word `0x8026E26C` is zero.
/// - Observed: `addi r3,r3,-180`; `b 0x8026E220`, which is a bare `blr`, so
///   the effect is a return.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both instructions and the empty target are literal.
pub unsafe fn do_nothing_8026e270(this: usize) {
    let _ = this;
}

/// Adjustor thunk: `this - 180`, then tail-branch to `0x802719D0`.
///
/// # Original (untabled)
/// - Address `0x8026E280`, extent `8` bytes, ending at the tail
///   `b 0x802719D0` at `0x8026E284`; the preceding word `0x8026E27C` is zero.
/// - Observed: `addi r3,r3,-180`; `b 0x802719D0` with `r4` onward forwarded
///   untouched.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// Whatever `0x802719D0` returns.
///
/// # Safety
/// The adjusted receiver must be accepted by `0x802719D0`.
///
/// # Confidence
/// high - the adjustment and the target are literal; the callee's argument
/// list beyond `r3` is not recovered.
pub unsafe fn forward_to_nw4r_snd_detail_seqplayer_invalidatedata_const_vo_8026e280(this: usize) -> u32 {
    platform::call1(0x8027_19D0, this.wrapping_sub(0xB4) as u32)
}

/// Adjustor thunk: `this - 192`, then tail-branch to the `+0x10` trampoline.
///
/// # Original (untabled)
/// - Address `0x8026E290`, extent `8` bytes, ending at the tail
///   `b 0x8026E210` at `0x8026E294`; the preceding word `0x8026E28C` is zero.
/// - Observed: `addi r3,r3,-192`; `b 0x8026E210` (the slot-`+0x10`
///   trampoline), with `r4` onward forwarded untouched.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The inner virtual method's `r3`.
///
/// # Safety
/// The adjusted receiver must carry a valid vtable.
///
/// # Confidence
/// high - the adjustment and the target are literal.
pub unsafe fn adjustor_thunk_8026e290(this: usize) -> u32 {
    forward_virtual_slot_8026e210(this.wrapping_sub(0xC0))
}

/// Adjustor thunk: `this - 192`, then tail-branch to `0x80271D20`.
///
/// # Original (untabled)
/// - Address `0x8026E2A0`, extent `8` bytes, ending at the tail
///   `b 0x8026E200` at `0x8026E2A4`; the preceding word `0x8026E29C` is zero.
/// - Observed: `addi r3,r3,-192`; `b 0x8026E200`, whose single instruction is
///   `b 0x80271D20`, so the effective target is `0x80271D20`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// Whatever `0x80271D20` returns.
///
/// # Safety
/// The adjusted receiver must be accepted by `0x80271D20`.
///
/// # Confidence
/// high - the adjustment and both branch hops are literal.
pub unsafe fn forward_to_step_sequence_tracks_8026e2a0(this: usize) -> u32 {
    platform::call1(0x8027_1D20, this.wrapping_sub(0xC0) as u32)
}

/// Returns the constant `376`.
///
/// # Original (untabled)
/// - Address `0x8026FB80`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8026FB84`; the preceding word `0x8026FB7C` is zero, and the next start
///   `0x8026FB90` is already translated.
/// - Observed: `li r3,376`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `376`, probably a structure size or work-area byte count.
///
/// # Confidence
/// high - constant return; the meaning is not recovered.
pub unsafe fn return_376_8026fb80() -> u32 {
    376
}

/// Clamps a position into `[+0x170, +0x170 + +0x174]` and tail-dispatches.
///
/// # Original (untabled)
/// - Address `0x8026FE40`, extent `0x7C` bytes, ending at the tail
///   `b 0x8022B150` at `0x8026FEB8`; the preceding word `0x8026FE3C` is zero.
/// - Observed: mode `0` adds `*[this+0x170]` to `position`, mode `1` adds
///   `*[this+0x18]`, mode `2` sets `(*[this+0x170] + *[this+0x174]) -
///   position`; other modes return through the `blr` at `0x8026FE88`. The
///   result is clamped to the lower bound first (`bge` skips the store) and
///   then to the upper bound (`ble` skips the store), and the tail branch to
///   `0x8022B150` passes `r5 = 0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// Nothing from the local paths; otherwise the guest result of `0x8022B150`.
///
/// # Safety
/// `this` must be readable through `+0x174` and `0x8022B150` must accept
/// `(this, position, 0)`.
///
/// # Confidence
/// high - the three modes, both clamp tests and the tail branch are literal.
pub unsafe fn clamp_position_to_range_8026fe40(this: usize, position: u32, mode: u32) {
    let obj8026f980_child = Obj8026f980Child::at(this);
    let mut pos = position;
    match mode {
        0 => pos = pos.wrapping_add(obj8026f980_child.range_min()),
        1 => pos = pos.wrapping_add(obj8026f980_child.unk_18()),
        2 => {
            pos = obj8026f980_child
                .range_min()
                .wrapping_add(obj8026f980_child.range_size())
                .wrapping_sub(pos)
        }
        _ => return,
    }
    let lower = obj8026f980_child.range_min();
    if (pos as i32) >= lower as i32 {
        let upper = lower.wrapping_add(obj8026f980_child.range_size());
        if (pos as i32) > upper as i32 {
            pos = upper;
        }
    } else {
        pos = lower;
    }
    platform::call3(0x8022_B150, this as u32, pos, 0);
}

/// Returns `*[this+0x18] - *[this+0x170]`.
///
/// # Original (untabled)
/// - Address `0x8026FED0`, extent `16` bytes, ending at `bclr 20,0` at
///   `0x8026FEDC`; the preceding word `0x8026FECC` is zero.
/// - Observed: `lwz r4,0x170(r3)`; `lwz r0,0x18(r3)`; `subf r3,r4,r0`;
///   `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The word difference.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn compute_range_delta_8026fed0(this: usize) -> u32 {
    let obj8026f980_child = Obj8026f980Child::at(this);
    obj8026f980_child.unk_18().wrapping_sub(obj8026f980_child.range_min())
}

/// Returns `0`.
///
/// # Original (untabled)
/// - Address `0x8026FEE0`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8026FEE4`; the preceding word `0x8026FEDC` is `bclr 20,0`.
/// - Observed: `li r3,0`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_0_8026fee0() -> u32 {
    0
}

/// Returns `0`.
///
/// # Original (untabled)
/// - Address `0x8026FEF0`, extent `8` bytes, ending at `bclr 20,0` at
///   `0x8026FEF4`; the preceding word `0x8026FEEC` is zero.
/// - Observed: `li r3,0`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - constant return.
pub unsafe fn return_0_8026fef0() -> u32 {
    0
}

/// Bump-allocates `size` bytes and returns the old cursor.
///
/// # Original (untabled)
/// - Address `0x80270030`, extent `0x2C` bytes, ending at `bclr 20,0` at
///   `0x8027005C`; the preceding word `0x8027002C` is `bclr 20,0`.
/// - Observed: `end = *(this+0x14) + size`; when `end <= *(this+0x10)`
///   (unsigned `cmpl`, `ble`) the cursor is set to `(end + 31) & ~31` and the
///   old cursor is returned; otherwise the function returns `0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The pre-alignment cursor, or `0` when the request does not fit.
///
/// # Safety
/// `this` must be writable through `+0x14`.
///
/// # Confidence
/// high - the compare, the align-up and the return value are literal; both
/// fields are read as a cursor and a limit by their use.
pub unsafe fn bump_allocate_aligned_80270030(this: usize, size: u32) -> u32 {
    let obj80270030 = Obj80270030::at(this);
    let cursor = obj80270030.unk_14();
    let limit = obj80270030.unk_10();
    let end = size.wrapping_add(cursor);
    if end > limit {
        return 0;
    }
    obj80270030.set_unk_14(end.wrapping_add(0x1F) & !0x1F);
    cursor
}

/// Adjustor thunk: `this - 180`, then tail-branch to `0x80271000`.
///
/// # Original (untabled)
/// - Address `0x80272380`, extent `8` bytes, ending at the tail
///   `b 0x80271000` at `0x80272384`; the preceding word `0x8027237C` is zero.
/// - Observed: `addi r3,r3,-180`; `b 0x80271000` with `r4` onward forwarded
///   untouched.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// Whatever `0x80271000` returns.
///
/// # Safety
/// The adjusted receiver must be accepted by `0x80271000`.
///
/// # Confidence
/// high - the adjustment and the target are literal.
pub unsafe fn forward_to_nw4r_snd_detail_seqplayer_dt_void_80272380(this: usize) -> u32 {
    platform::call1(0x8027_1000, this.wrapping_sub(0xB4) as u32)
}

/// Adjustor thunk: `this - 192`, then tail-branch to `0x80271000`.
///
/// # Original (untabled)
/// - Address `0x80272390`, extent `8` bytes, ending at the tail
///   `b 0x80271000` at `0x80272394`; the preceding word `0x8027238C` is zero,
///   and the next start `0x802723A0` is already translated.
/// - Observed: `addi r3,r3,-192`; `b 0x80271000`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// Whatever `0x80271000` returns.
///
/// # Safety
/// The adjusted receiver must be accepted by `0x80271000`.
///
/// # Confidence
/// high - the adjustment and the target are literal.
pub unsafe fn forward_to_nw4r_snd_detail_seqplayer_dt_void_80272390(this: usize) -> u32 {
    platform::call1(0x8027_1000, this.wrapping_sub(0xC0) as u32)
}

/// Clears the `+0x1C` word and releases the child at `+0x10`.
///
/// # Original (untabled)
/// - Address `0x80272BC0`, extent `0x28` bytes, ending at `bclr 20,0` at
///   `0x80272BE8`; the preceding word `0x80272BBC` is zero.
/// - Observed: `r4 = *(this+0x10)`; `*(this+0x1C) = 0`; `beqlr` when `r4` is
///   null, otherwise `r3 = r4` and `bcctr` through vtable slot `+0x48`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The slot's `r3` when the child exists, else nothing.
///
/// # Safety
/// The child must carry a valid vtable; `this` must be writable at `+0x1C`.
///
/// # Confidence
/// high - the store, the null test and the virtual call are literal.
pub unsafe fn release_child_callback_80272bc0(this: usize) {
    let obj80272a90 = Obj80272a90::at(this);
    let child = obj80272a90.child();
    obj80272a90.set_callback(0);
    if child == 0 {
        return;
    }
    let vtable = platform::read_u32(child as usize) as usize;
    let method = platform::read_u32(vtable + 0x48) as usize;
    platform::call1(method, child);
}

/// Builds a width mask from the config word and tail-calls vtable slot `+0x18`.
///
/// # Original (untabled)
/// - Address `0x80274EA0`, extent `0x64` bytes, ending at `bcctr 20,0` at
///   `0x80274F00`; the preceding word `0x80274E9C` is zero.
/// - Observed: `flags = *(config+0x18)`; the mask starts at `31` (`30` when
///   bit 0 is clear), clears bits `0x02`, `0x04`, `0x08` when the matching
///   `flags` bits are set, clears `0x10` when `*(config+0x1E) == 0`, and sets
///   `0x20` when bit `0x10` of `flags` is set; then `bcctr` through vtable
///   slot `+0x18` with that mask in `r7`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// The slot's `r3`.
///
/// # Safety
/// `config` must be readable through `+0x1E`; `this` must carry a valid
/// vtable whose `+0x18` slot takes five integer arguments.
///
/// # Confidence
/// high - every `rlwinm`/`ori` bit operation and the call shape are literal;
/// what the mask selects is not recovered.
pub unsafe fn dispatch_masked_config_80274ea0(this: usize, a: u32, config: u32, c: u32) {
    let config = config as usize;
    let flags = Obj80274ea0Config::at(config).flags();
    let mut mask: u32 = 31;
    if flags & 0x01 != 0 {
        mask = 30;
    }
    if flags & 0x02 != 0 {
        mask &= !0x02;
    }
    if flags & 0x04 != 0 {
        mask &= !0x04;
    }
    if flags & 0x08 != 0 {
        mask &= !0x08;
    }
    if Obj80274ea0Config::at(config).unk_1e() == 0 {
        mask &= !0x10;
    }
    if flags & 0x10 != 0 {
        mask |= 0x20;
    }
    let vtable = platform::read_u32(this) as usize;
    let method = platform::read_u32(vtable + crate::game::vslot::NW4R_SND_SOUND_3D_ENGINE_UPDATE_AMBIENT_PARAM) as usize;
    platform::call5(method, this as u32, a, config as u32, c, mask);
}

/// Forwards `(this, a, b, c)` to the `+0x0C` slot of the object cached at `+0x18`.
///
/// # Original (untabled)
/// - `0x802751F0..0x80275234` (0x48 bytes); no `functions.tsv` row.
/// - observed: `lwz r0,0x18(r3)`, `bclr 12,2`, then `bcctr` through `+0x0C` with
///   `r3 = cache`, `r4 = this`, `r5..r7 = a..c`; a dead `blr` follows.
///
/// # Returns
/// The untouched `r3` (the self pointer) when the cache word is zero, else the
/// slot's result.
///
/// # Confidence
/// high - the load, the guard, the five register moves and the `bcctr` are literal.
pub unsafe fn forward_cached_slot_0c_802751f0(this: usize, a: u32, b: u32, c: u32, d: u32) -> u32 {
    let obj802751f0 = Obj802751f0::at(this);
    let cache = obj802751f0.cache();
    if cache == 0 {
        return this as u32;
    }
    let slot = platform::read_u32(platform::read_u32(cache as usize) as usize + 0x0C) as usize;
    platform::call6(slot, cache, this as u32, a, b, c, d)
}

/// Forwards to the `+0x10` slot of the object cached at `+0x18`, or returns 0.
///
/// # Original (untabled)
/// - `0x80275240..0x80275278` (0x3C bytes); no `functions.tsv` row.
/// - observed: `lwz r0,0x18(r3)`, `li r3,0`, `bclr 12,2`; taken tail `bcctr`
///   through `+0x10` with `(cache, this, a)` - the `b` argument is dropped.
///
/// # Returns
/// `0` when the cache word is zero, else the slot's result.
///
/// # Confidence
/// high - literal load, constant and dispatch.
pub unsafe fn forward_cached_slot_10_80275240(this: usize, a: u32, _b: u32) -> u32 {
    let obj802751f0 = Obj802751f0::at(this);
    let cache = obj802751f0.cache();
    if cache == 0 {
        return 0;
    }
    let slot = platform::read_u32(platform::read_u32(cache as usize) as usize + 0x10) as usize;
    platform::call3(slot, cache, this as u32, a)
}

/// Forwards to the `+0x14` slot of the object cached at `+0x18`, or returns 1.
///
/// # Original (untabled)
/// - `0x80275280..0x802752B8` (0x3C bytes); no `functions.tsv` row.
/// - observed: `lwz r0,0x18(r3)`, `li r3,1`, `bclr 12,2`; taken tail `bcctr`
///   through `+0x14` with `(cache, this, a)`.
///
/// # Returns
/// `1` when the cache word is zero, else the slot's result.
///
/// # Confidence
/// high - literal load, constant and dispatch.
pub unsafe fn forward_cached_slot_14_80275280(this: usize, a: u32, _b: u32) -> u32 {
    let obj802751f0 = Obj802751f0::at(this);
    let cache = obj802751f0.cache();
    if cache == 0 {
        return 1;
    }
    let slot = platform::read_u32(platform::read_u32(cache as usize) as usize + 0x14) as usize;
    platform::call3(slot, cache, this as u32, a)
}

/// `this`-adjusting thunk: `this - 4` into `0x80275330`.
///
/// # Original (untabled)
/// - `0x802753C0..0x802753C4` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,-4`, `b 0x80275330`.
///
/// # Returns
/// The `0x80275330` result.
///
/// # Confidence
/// high - both instructions are literal; `r4` and up pass through untouched.
pub unsafe fn forward_to_80275330_802753c0(this: usize) -> u32 {
    platform::call1(0x8027_5330, this.wrapping_sub(4) as u32)
}

/// `this`-adjusting thunk: `this - 4` into `0x802752C0`.
///
/// # Original (untabled)
/// - `0x802753D0..0x802753D4` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,-4`, `b 0x802752C0`.
///
/// # Returns
/// The `0x802752C0` result.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn forward_to_init_lookup_record_802753d0(this: usize) -> u32 {
    platform::call1(0x8027_52C0, this.wrapping_sub(4) as u32)
}

/// `this`-adjusting thunk: `this - 4` into `0x80275350`.
///
/// # Original (untabled)
/// - `0x802753E0..0x802753E4` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,-4`, `b 0x80275350`.
///
/// # Returns
/// The `0x80275350` result.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn forward_to_release_member_and_free_802753e0(this: usize) -> u32 {
    platform::call1(0x8027_5350, this.wrapping_sub(4) as u32)
}

/// `this`-adjusting thunk: `this - 12` into `0x802779D0`.
///
/// # Original (untabled)
/// - `0x8027A150..0x8027A154` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,-12`, `b 0x802779D0`.
///
/// # Returns
/// The `0x802779D0` result.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn forward_to_nw4r_snd_soundarchiveplayer_dt_void_8027a150(this: usize) -> u32 {
    platform::call1(0x8027_79D0, this.wrapping_sub(12) as u32)
}

/// Tail-forwards `this` unchanged to `0x8027DEC0`.
///
/// # Original (untabled)
/// - `0x8027F3B0..0x8027F3B0` (4 bytes); no `functions.tsv` row.
/// - observed: `b 0x8027DEC0` and nothing else.
///
/// # Returns
/// The `0x8027DEC0` result.
///
/// # Confidence
/// high - a single tail branch.
pub unsafe fn forward_to_update_entry_states_8027f3b0(this: usize) -> u32 {
    platform::call1(0x8027_DEC0, this as u32)
}

/// Tail-forwards `this` unchanged to `0x8027E3B0`.
///
/// # Original (untabled)
/// - `0x8027F3C0..0x8027F3C0` (4 bytes); no `functions.tsv` row.
/// - observed: `b 0x8027E3B0` and nothing else.
///
/// # Returns
/// The `0x8027E3B0` result.
///
/// # Confidence
/// high - a single tail branch.
pub unsafe fn forward_to_redispatch_until_quotient_8027f3c0(this: usize) -> u32 {
    platform::call1(0x8027_E3B0, this as u32)
}

/// Tail-dispatches through the object's `+0x10` vtable slot.
///
/// # Original (untabled)
/// - `0x8027F3D0..0x8027F3DC` (0x10 bytes); no `functions.tsv` row.
/// - observed: `lwz r12,0x0(r3)`, `lwz r12,0x10(r12)`, `mtspr ctr,r12`,
///   `bcctr 20,0` with `r3` still the receiver.
///
/// # Returns
/// The slot's result.
///
/// # Confidence
/// high - the four instructions are the whole body.
pub unsafe fn dispatch_vtable_slot10_8027f3d0(this: usize) -> u32 {
    let slot = platform::read_u32(platform::read_u32(this) as usize + 0x10) as usize;
    platform::call1(slot, this as u32)
}

/// Returns the byte at `+0x102`.
///
/// # Original (untabled)
/// - `0x8027F3F0..0x8027F3F4` (8 bytes); no `functions.tsv` row.
/// - observed: `lbz r3,0x102(r3)`, `blr`.
///
/// # Returns
/// The zero-extended byte.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_unk_102_8027f3f0(this: usize) -> u32 {
    let obj8027dec0 = Obj8027dec0::at(this);
    obj8027dec0.unk_102() as u32
}

/// Returns the byte at `+0x101`.
///
/// # Original (untabled)
/// - `0x8027F400..0x8027F404` (8 bytes); no `functions.tsv` row.
/// - observed: `lbz r3,0x101(r3)`, `blr`.
///
/// # Returns
/// The zero-extended byte.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_unk_101_8027f400(this: usize) -> u32 {
    let obj8027dec0 = Obj8027dec0::at(this);
    obj8027dec0.unk_101() as u32
}

/// `this`-adjusting thunk: `this - 0xB4` into `0x8027F3D0`.
///
/// # Original (untabled)
/// - `0x8027F410..0x8027F414` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,-180`, `b 0x8027F3D0` (the `+0x10` vtable dispatch).
///
/// # Returns
/// The `0x8027F3D0` result.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn forward_to_dispatch_vtable_slot10_8027f410(this: usize) -> u32 {
    platform::call1(0x8027_F3D0, this.wrapping_sub(0xB4) as u32)
}

/// `this`-adjusting thunk: `this - 0xB4` into `0x8027F3C0`.
///
/// # Original (untabled)
/// - `0x8027F420..0x8027F424` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,-180`, `b 0x8027F3C0`.
///
/// # Returns
/// The `0x8027F3C0` result.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn forward_to_8027f3c0_8027f420(this: usize) -> u32 {
    platform::call1(0x8027_F3C0, this.wrapping_sub(0xB4) as u32)
}

/// `this`-adjusting thunk: `this - 0xB4` into `0x8027F3B0`.
///
/// # Original (untabled)
/// - `0x8027F430..0x8027F434` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,-180`, `b 0x8027F3B0`.
///
/// # Returns
/// The `0x8027F3B0` result.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn forward_to_8027f3b0_8027f430(this: usize) -> u32 {
    platform::call1(0x8027_F3B0, this.wrapping_sub(0xB4) as u32)
}

/// `this`-adjusting thunk: `this - 0xB4` into `0x8027C970`.
///
/// # Original (untabled)
/// - `0x8027F440..0x8027F444` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,-180`, `b 0x8027C970`.
///
/// # Returns
/// The `0x8027C970` result.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn forward_to_nw4r_snd_detail_strmplayer_dt_void_8027f440(this: usize) -> u32 {
    platform::call1(0x8027_C970, this.wrapping_sub(0xB4) as u32)
}

/// Reports whether the pointer word at `+0x228` is non-zero.
///
/// # Original (untabled)
/// - `0x80284150..0x80284160` (0x14 bytes); no `functions.tsv` row.
/// - observed: `lwz r3,0x228(r3)`, `neg`, `or`, `rlwinm r3,r0,1,31,31` - the
///   standard `!= 0` boolean.
///
/// # Returns
/// `1` when `+0x228` is non-zero, else `0`.
///
/// # Confidence
/// high - the four-instruction boolean is literal.
pub unsafe fn is_field_228_set_80284150(this: usize) -> u32 {
    let obj80284150 = Obj80284150::at(this);
    (obj80284150.unk_228() != 0) as u32
}

/// Loads the pointer word at `+0x228` and tail-calls `0x802841D0` with it.
///
/// # Original (untabled)
/// - `0x80284170..0x80284174` (8 bytes); no `functions.tsv` row.
/// - observed: `lwz r3,0x228(r3)`, `b 0x802841D0`.
///
/// # Returns
/// The `0x802841D0` result.
///
/// # Confidence
/// high - one load and one tail branch.
pub unsafe fn forward_to_802841d0_80284170(this: usize) -> u32 {
    let obj80284150 = Obj80284150::at(this);
    platform::call1(0x8028_41D0, obj80284150.unk_228())
}

/// Returns the address of the embedded sub-object at `+0x110`.
///
/// # Original (untabled)
/// - `0x80284180..0x80284184` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,272`, `blr`.
///
/// # Returns
/// `this + 0x110`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_110_80284180(this: usize) -> usize {
    this + 0x110
}

/// Returns the address of the embedded sub-object at `+0x110` (second alias).
///
/// # Original (untabled)
/// - `0x80284190..0x80284194` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,272`, `blr` - byte-identical to `0x80284180`.
///
/// # Returns
/// `this + 0x110`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_110_80284190(this: usize) -> usize {
    this + 0x110
}

/// Returns the flag byte at `+0x230`.
///
/// # Original (untabled)
/// - `0x802841A0..0x802841A4` (8 bytes); no `functions.tsv` row.
/// - observed: `lbz r3,0x230(r3)`, `blr`.
///
/// # Returns
/// The zero-extended byte.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_unk_230_802841a0(this: usize) -> u32 {
    let obj802841a0 = Obj802841a0::at(this);
    obj802841a0.unk_230() as u32
}

/// Returns the address of the `sdata` slot at `r13-0x4910`.
///
/// # Original (untabled)
/// - `0x802841B0..0x802841B4` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r13,-18704`, `blr`; with `r13 = 0x8042F680` that is
///   `0x8042AD70` (bss, filled at run time).
///
/// # Returns
/// `0x8042AD70`.
///
/// # Confidence
/// high - the `r13` displacement is literal.
pub unsafe fn return_data_8042ad70_802841b0() -> usize {
    0x8042_AD70
}

/// Tail-dispatches through the object's `+0x10` vtable slot.
///
/// # Original (untabled)
/// - `0x80285580..0x8028558C` (0x10 bytes); no `functions.tsv` row.
/// - observed: `lwz r12,0x0(r3)`, `lwz r12,0x10(r12)`, `mtspr ctr,r12`,
///   `bcctr 20,0`.
///
/// # Returns
/// The slot's result.
///
/// # Confidence
/// high - the four instructions are the whole body.
pub unsafe fn dispatch_vtable_slot10_80285580(this: usize) -> u32 {
    let slot = platform::read_u32(platform::read_u32(this) as usize + 0x10) as usize;
    platform::call1(slot, this as u32)
}

/// Empty body: a bare `blr` that returns nothing and leaves `r3` alone.
///
/// # Original (untabled)
/// - `0x80285590..0x80285590` (4 bytes); no `functions.tsv` row.
/// - observed: `bclr 20,0`.
///
/// # Returns
/// Nothing - `r3` is whatever the caller left there.
///
/// # Confidence
/// high - the single word is `blr`.
pub unsafe fn noop_80285590() {}

/// Reports whether the byte at `+0xCE` is non-zero.
///
/// # Original (untabled)
/// - `0x802855A0..0x802855B0` (0x14 bytes); no `functions.tsv` row.
/// - observed: `lbz r3,0xce(r3)`, `neg`, `or`, `rlwinm r3,r0,1,31,31`.
///
/// # Returns
/// `1` when the byte is non-zero, else `0`.
///
/// # Confidence
/// high - the boolean sequence is literal.
pub unsafe fn is_field_ce_set_802855a0(this: usize) -> u32 {
    let obj80284a40 = Obj80284a40::at(this);
    (obj80284a40.mirror_flag() != 0) as u32
}

/// Reports whether the byte at `+0xCD` is non-zero.
///
/// # Original (untabled)
/// - `0x802855C0..0x802855D0` (0x14 bytes); no `functions.tsv` row.
/// - observed: `lbz r3,0xcd(r3)`, `neg`, `or`, `rlwinm r3,r0,1,31,31`.
///
/// # Returns
/// `1` when the byte is non-zero, else `0`.
///
/// # Confidence
/// high - the boolean sequence is literal.
pub unsafe fn is_field_cd_set_802855c0(this: usize) -> u32 {
    let obj80284a40 = Obj80284a40::at(this);
    (obj80284a40.unk_cd() != 0) as u32
}

/// Reports whether the byte at `+0xCC` is non-zero.
///
/// # Original (untabled)
/// - `0x802855E0..0x802855F0` (0x14 bytes); no `functions.tsv` row.
/// - observed: `lbz r3,0xcc(r3)`, `neg`, `or`, `rlwinm r3,r0,1,31,31`.
///
/// # Returns
/// `1` when the byte is non-zero, else `0`.
///
/// # Confidence
/// high - the boolean sequence is literal.
pub unsafe fn is_field_cc_set_802855e0(this: usize) -> u32 {
    let obj80284a40 = Obj80284a40::at(this);
    (obj80284a40.unk_cc() != 0) as u32
}

/// `this`-adjusting thunk: `this - 0xB4` into the empty body `0x80285590`.
///
/// # Original (untabled)
/// - `0x80285600..0x80285604` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,-180`, `b 0x80285590` (a bare `blr`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn forward_to_noop_80285600(this: usize) {
    platform::call1(0x8028_5590, this.wrapping_sub(0xB4) as u32);
}

/// `this`-adjusting thunk: `this - 0xB4` into `0x80284B20`.
///
/// # Original (untabled)
/// - `0x80285610..0x80285614` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,-180`, `b 0x80284B20`.
///
/// # Returns
/// The `0x80284B20` result.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn forward_to_unlink_and_release_children_80285610(this: usize) -> u32 {
    platform::call1(0x8028_4B20, this.wrapping_sub(0xB4) as u32)
}

/// `this`-adjusting thunk: `this - 0xB4` into `0x80283E80`.
///
/// # Original (untabled)
/// - `0x80285620..0x80285624` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,-180`, `b 0x80283E80`.
///
/// # Returns
/// The `0x80283E80` result.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn forward_to_free_if_flagged_80285620(this: usize) -> u32 {
    platform::call1(0x8028_3E80, this.wrapping_sub(0xB4) as u32)
}

/// `this`-adjusting thunk: `this - 0xC0` into the `+0x10` vtable dispatch.
///
/// # Original (untabled)
/// - `0x80285630..0x80285634` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,-192`, `b 0x80285580`.
///
/// # Returns
/// The `0x80285580` result.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn forward_to_dispatch_vtable_slot10_80285630(this: usize) -> u32 {
    platform::call1(0x8028_5580, this.wrapping_sub(0xC0) as u32)
}

/// `this`-adjusting thunk: `this - 0xC0` into `0x80285570`.
///
/// # Original (untabled)
/// - `0x80285640..0x80285644` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,-192`, `b 0x80285570`.
///
/// # Returns
/// The `0x80285570` result.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn forward_to_80285570_80285640(this: usize) -> u32 {
    platform::call1(0x8028_5570, this.wrapping_sub(0xC0) as u32)
}

/// `this`-adjusting thunk: `this - 0xC0` into `0x80283E80`.
///
/// # Original (untabled)
/// - `0x80285650..0x80285654` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,-192`, `b 0x80283E80`.
///
/// # Returns
/// The `0x80283E80` result.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn forward_to_free_if_flagged_80285650(this: usize) -> u32 {
    platform::call1(0x8028_3E80, this.wrapping_sub(0xC0) as u32)
}

/// Tail-forwards `(object + 0x90, value)` to `0x80228F80`; `r3` is discarded.
///
/// # Original (untabled)
/// - `0x80285800..0x8028580C` (0x10 bytes); no `functions.tsv` row.
/// - observed: `mr r3,r4`, `mr r4,r5`, `addi r3,r3,144`, `b 0x80228F80`.
///
/// # Returns
/// The `0x80228F80` result.
///
/// # Confidence
/// high - three moves and one tail branch; `r3` is never read.
pub unsafe fn forward_to_nw4r_ut_list_remove_nw4r_ut_list_void_80285800(_ignored: u32, object: usize, value: u32) -> u32 {
    platform::call2(0x8022_8F80, (object + 0x90) as u32, value)
}

/// Maps a mode word to one of seven `r13`-relative descriptor slots.
///
/// # Original (untabled)
/// - `0x80297210..0x80297288` (0x7C bytes); no `functions.tsv` row.
/// - observed: seven `cmpi`/`beq` pairs against 0, 1, 7, 8, 10, 5, 9, each arm
///   an `addi r3,r13,disp`, then `b 0x80297284` (`li r3,0`) as the default.
///
/// # Arguments
/// - `mode`: the selector (`r4`); `r3` is never read.
///
/// # Returns
/// `0x8042AD90 + 4*k` for the k-th known mode, else `0`.
///
/// # Confidence
/// high - the seven arms and the default are literal; the slots are bss.
pub unsafe fn map_mode_to_slot_80297210(_this: u32, mode: u32) -> usize {
    match mode {
        0 => 0x8042_AD90,
        1 => 0x8042_AD94,
        7 => 0x8042_AD98,
        8 => 0x8042_AD9C,
        10 => 0x8042_ADA0,
        5 => 0x8042_ADA4,
        9 => 0x8042_ADA8,
        _ => 0,
    }
}

/// Copies one of the owner's `+0xD8` dwords into `*out`.
///
/// # Original (untabled)
/// - `0x802ADD10..0x802ADD20` (0x14 bytes); no `functions.tsv` row.
/// - observed: `rlwinm r0,r5,2,0,29`, `add r4,r4,r0`, `lwz r0,0xd8(r4)`,
///   `stw r0,0x0(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the scale-4 index and the load/store are literal.
pub unsafe fn store_value_802add10(out: usize, owner: usize, index: u32) {
    platform::write_u32(out, Obj802add10Owner::at(owner).unk_d8_by_4(index as usize));
}

/// Writes four bytes into the owner's `+0xD8 + index*4` slot.
///
/// # Original (untabled)
/// - `0x802ADD30..0x802ADD58` (0x2C bytes); no `functions.tsv` row.
/// - observed: `rlwinm r4,r4,2,0,29`, `add r3,r3,r4`, then four `lbz`/`stb`
///   pairs from `0x0(r5)..0x3(r5)` to `0xD8(r3)..0xDB(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the four byte copies are literal.
pub unsafe fn store_four_bytes_802add30(owner: usize, index: u32, bytes: usize) {
    let base = owner + index as usize * 4;
    for i in 0..4 {
        Obj802add30Base::at(base).set_unk_d8_by_1(i, Obj802add30Bytes::at(bytes).unk_0_by_1(i));
    }
}

/// Reads one byte of the owner's `+0xD8` byte array.
///
/// # Original (untabled)
/// - `0x802ADD60..0x802ADD74` (0x18 bytes); no `functions.tsv` row.
/// - observed: `rlwinm r5,r4,0,0,29` + `rlwinm r0,r4,0,30,31` + two `add`s,
///   which is just `this + index`; then `lbz r3,0xd8(r3)`.
///
/// # Returns
/// The zero-extended byte at `owner + index + 0xD8`.
///
/// # Confidence
/// high - the split add is the compiler's 16-bit offset handling; net is `+index`.
pub unsafe fn get_field_d8_802add60(owner: usize, index: u32) -> u32 {
    Obj802add60Owner::at(owner).unk_d8_by_1(index as usize) as u32
}

/// Writes one byte into the owner's `+0xD8` byte array.
///
/// # Original (untabled)
/// - `0x802ADD80..0x802ADD94` (0x18 bytes); no `functions.tsv` row.
/// - observed: the same split `add` pair, then `stb r5,0xd8(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the store and the address split are literal.
pub unsafe fn set_field_d8_802add80(owner: usize, index: u32, value: u32) {
    Obj802add80Owner::at(owner).set_unk_d8_by_1(index as usize, value as u8);
}

/// Returns the address of the `sdata` slot at `r13-0x48B0`.
///
/// # Original (untabled)
/// - `0x802ADE80..0x802ADE84` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r13,-18608`, `blr`; with `r13 = 0x8042F680` that is
///   `0x8042ADD0` (bss).
///
/// # Returns
/// `0x8042ADD0`.
///
/// # Confidence
/// high - the `r13` displacement is literal.
pub unsafe fn return_data_8042add0_802ade80() -> usize {
    0x8042_ADD0
}

/// Returns the address of the `sdata` slot at `r13-0x4898`.
///
/// # Original (untabled)
/// - `0x802B1D40..0x802B1D44` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r13,-18584`, `blr`; with `r13 = 0x8042F680` that is
///   `0x8042ADE8` (bss).
///
/// # Returns
/// `0x8042ADE8`.
///
/// # Confidence
/// high - the `r13` displacement is literal.
pub unsafe fn return_data_8042ade8_802b1d40() -> usize {
    0x8042_ADE8
}

/// Constant `0` result.
///
/// # Original (untabled)
/// - `0x802B6400..0x802B6404` (8 bytes); no `functions.tsv` row.
/// - observed: `li r3,0`, `blr`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_0_802b6400() -> u32 {
    0
}

/// Relays `(this+4, this+0x30, a, b, c)` to `0x802B64E0`.
///
/// # Original (untabled)
/// - `0x802B6720..0x802B673C` (0x20 bytes); no `functions.tsv` row.
/// - observed: `mr` shuffles that put `this+0x30` in `r4` and move `r4..r6` up to
///   `r5..r7`, `addi r3,r3,4`, `b 0x802B64E0`.
///
/// # Returns
/// The `0x802B64E0` result.
///
/// # Confidence
/// high - every move and the tail branch are literal.
pub unsafe fn forward_to_lookup_member_data_802b6720(this: usize, a: u32, b: u32, c: u32) -> u32 {
    platform::call5(0x802B_64E0, (this + 4) as u32, (this + 0x30) as u32, a, b, c)
}

/// Tail-dispatches through the object's `+0x0C` vtable slot.
///
/// # Original (untabled)
/// - `0x802B7D00..0x802B7D0C` (0x10 bytes); no `functions.tsv` row.
/// - observed: `lwz r12,0x0(r3)`, `lwz r12,0xc(r12)`, `mtspr ctr,r12`,
///   `bcctr 20,0`.
///
/// # Returns
/// The slot's result.
///
/// # Confidence
/// high - the four instructions are the whole body.
pub unsafe fn dispatch_vtable_slot0c_802b7d00(this: usize) -> u32 {
    let slot = platform::read_u32(platform::read_u32(this) as usize + 0x0C) as usize;
    platform::call1(slot, this as u32)
}

/// Constant `-1` result.
///
/// # Original (untabled)
/// - `0x802B7E40..0x802B7E44` (8 bytes); no `functions.tsv` row.
/// - observed: `li r3,-1`, `blr`.
///
/// # Returns
/// `0xFFFFFFFF`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_neg1_802b7e40() -> u32 {
    0xFFFF_FFFF
}

/// Tail-forwards the second argument to `0x802B85A0`; `r3` is discarded.
///
/// # Original (untabled)
/// - `0x802B89D0..0x802B89D4` (8 bytes); no `functions.tsv` row.
/// - observed: `mr r3,r4`, `b 0x802B85A0`.
///
/// # Returns
/// The `0x802B85A0` result.
///
/// # Confidence
/// high - one move and one tail branch.
pub unsafe fn forward_to_802b85a0_802b89d0(_ignored: u32, value: usize) -> u32 {
    platform::call1(0x802B_85A0, value as u32)
}

/// Constant `32` result.
///
/// # Original (untabled)
/// - `0x802B89E0..0x802B89E4` (8 bytes); no `functions.tsv` row.
/// - observed: `li r3,32`, `blr`.
///
/// # Returns
/// `32` (a record size).
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_32_802b89e0() -> u32 {
    32
}

/// Tail-forwards the second argument to `0x801D8150`; `r3` is discarded.
///
/// # Original (untabled)
/// - `0x802B89F0..0x802B89F4` (8 bytes); no `functions.tsv` row.
/// - observed: `mr r3,r4`, `b 0x801D8150`.
///
/// # Returns
/// The `0x801D8150` result.
///
/// # Confidence
/// high - one move and one tail branch.
pub unsafe fn forward_to_cx_get_uncompressed_size_802b89f0(_ignored: u32, value: usize) -> u32 {
    platform::call1(0x801D_8150, value as u32)
}

/// Constant `32` result.
///
/// # Original (untabled)
/// - `0x802B8A00..0x802B8A04` (8 bytes); no `functions.tsv` row.
/// - observed: `li r3,32`, `blr`.
///
/// # Returns
/// `32`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_32_802b8a00() -> u32 {
    32
}

/// Tail-forwards the second argument to `0x801D8150`.
///
/// # Original (untabled)
/// - `0x802B8A10..0x802B8A14` (8 bytes); no `functions.tsv` row.
/// - observed: `mr r3,r4`, `b 0x801D8150`.
///
/// # Returns
/// The `0x801D8150` result.
///
/// # Confidence
/// high - one move and one tail branch.
pub unsafe fn forward_to_cx_get_uncompressed_size_802b8a10(_ignored: u32, value: usize) -> u32 {
    platform::call1(0x801D_8150, value as u32)
}

/// Constant `32` result.
///
/// # Original (untabled)
/// - `0x802B8A20..0x802B8A24` (8 bytes); no `functions.tsv` row.
/// - observed: `li r3,32`, `blr`.
///
/// # Returns
/// `32`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_32_802b8a20() -> u32 {
    32
}

/// Tail-forwards the second argument to `0x801D8150`.
///
/// # Original (untabled)
/// - `0x802B8A30..0x802B8A34` (8 bytes); no `functions.tsv` row.
/// - observed: `mr r3,r4`, `b 0x801D8150`.
///
/// # Returns
/// The `0x801D8150` result.
///
/// # Confidence
/// high - one move and one tail branch.
pub unsafe fn forward_to_cx_get_uncompressed_size_802b8a30(_ignored: u32, value: usize) -> u32 {
    platform::call1(0x801D_8150, value as u32)
}

/// Constant `32` result.
///
/// # Original (untabled)
/// - `0x802B8A40..0x802B8A44` (8 bytes); no `functions.tsv` row.
/// - observed: `li r3,32`, `blr`.
///
/// # Returns
/// `32`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_32_802b8a40() -> u32 {
    32
}

/// Tail-forwards the second argument to `0x801D8150`.
///
/// # Original (untabled)
/// - `0x802B8A50..0x802B8A54` (8 bytes); no `functions.tsv` row.
/// - observed: `mr r3,r4`, `b 0x801D8150`.
///
/// # Returns
/// The `0x801D8150` result.
///
/// # Confidence
/// high - one move and one tail branch.
pub unsafe fn forward_to_cx_get_uncompressed_size_802b8a50(_ignored: u32, value: usize) -> u32 {
    platform::call1(0x801D_8150, value as u32)
}

/// Constant `32` result.
///
/// # Original (untabled)
/// - `0x802B8A60..0x802B8A64` (8 bytes); no `functions.tsv` row.
/// - observed: `li r3,32`, `blr`.
///
/// # Returns
/// `32`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_32_802b8a60() -> u32 {
    32
}

/// Relays `(a, *(this+0x18), *(this+0x14))` to `0x802B8CC0`.
///
/// # Original (untabled)
/// - `0x802B8B10..0x802B8B20` (0x14 bytes); no `functions.tsv` row.
/// - observed: `mr r5,r3`, `mr r3,r4`, two `lwz` from `+0x18`/`+0x14`,
///   `b 0x802B8CC0`.
///
/// # Returns
/// The `0x802B8CC0` result.
///
/// # Confidence
/// high - the register shuffle and the tail branch are literal.
pub unsafe fn relay_fields_802b8b10(this: usize, value: u32) -> u32 {
    let obj802b8b10 = Obj802b8b10::at(this);
    platform::call3(
        0x802B_8CC0,
        value,
        obj802b8b10.unk_18(),
        obj802b8b10.unk_14(),
    )
}

/// Relays `(a, *(this+0x14))` to `0x802B8F70`.
///
/// # Original (untabled)
/// - `0x802B8B30..0x802B8B3C` (0x10 bytes); no `functions.tsv` row.
/// - observed: `mr r5,r3`, `mr r3,r4`, `lwz r4,0x14(r5)`, `b 0x802B8F70`.
///
/// # Returns
/// The `0x802B8F70` result.
///
/// # Confidence
/// high - one load, two moves and the tail branch are literal.
pub unsafe fn relay_field_802b8b30(this: usize, value: u32) -> u32 {
    let obj802b8b30 = Obj802b8b30::at(this);
    platform::call2(0x802B_8F70, value, obj802b8b30.unk_14())
}

/// Tail-forwards the owner word at `+0x10` to `0x801D4C40`.
///
/// # Original (untabled)
/// - `0x802B99A0..0x802B99A4` (8 bytes); no `functions.tsv` row.
/// - observed: `lwz r3,0x10(r3)`, `b 0x801D4C40`.
///
/// # Returns
/// The `0x801D4C40` result.
///
/// # Confidence
/// high - one load and one tail branch.
pub unsafe fn forward_to_memallocfromfrmheapex_802b99a0(this: usize) -> u32 {
    let obj802b99a0 = Obj802b99a0::at(this);
    platform::call1(0x801D_4C40, obj802b99a0.unk_10())
}

/// Tail-forwards the owner word at `+0x10` to `0x801D50B0`.
///
/// # Original (untabled)
/// - `0x802B99D0..0x802B99D4` (8 bytes); no `functions.tsv` row.
/// - observed: `lwz r3,0x10(r3)`, `b 0x801D50B0`.
///
/// # Returns
/// The `0x801D50B0` result.
///
/// # Confidence
/// high - one load and one tail branch.
pub unsafe fn forward_to_reserve_buffer_range_802b99d0(this: usize) -> u32 {
    let obj802b99a0 = Obj802b99a0::at(this);
    platform::call1(0x801D_50B0, obj802b99a0.unk_10())
}

/// Tail-dispatches `(this, 4)` through the object's `+0x28` vtable slot.
///
/// # Original (untabled)
/// - `0x802B99E0..0x802B99F0` (0x14 bytes); no `functions.tsv` row.
/// - observed: `lwz r12,0x0(r3)`, `li r4,4`, `lwz r12,0x28(r12)`, `bcctr 20,0`.
///
/// # Returns
/// The slot's result.
///
/// # Confidence
/// high - the four instructions are the whole body.
pub unsafe fn dispatch_slot28_802b99e0(this: usize) -> u32 {
    let slot = platform::read_u32(platform::read_u32(this) as usize + 0x28) as usize;
    platform::call2(slot, this as u32, 4)
}

/// Tail-forwards the owner word at `+0x10` to `0x801D4E00`.
///
/// # Original (untabled)
/// - `0x802B9A00..0x802B9A04` (8 bytes); no `functions.tsv` row.
/// - observed: `lwz r3,0x10(r3)`, `b 0x801D4E00`.
///
/// # Returns
/// The `0x801D4E00` result.
///
/// # Confidence
/// high - one load and one tail branch.
pub unsafe fn forward_to_memgetallocatablesizeforfrmheapex_802b9a00(this: usize) -> u32 {
    let obj802b99a0 = Obj802b99a0::at(this);
    platform::call1(0x801D_4E00, obj802b99a0.unk_10())
}

/// Relays `(a, *(this+0x10))` to `0x801D5580`.
///
/// # Original (untabled)
/// - `0x802B9A90..0x802B9A9C` (0x10 bytes); no `functions.tsv` row.
/// - observed: `mr r6,r3`, `mr r3,r4`, `lwz r4,0x10(r6)`, `b 0x801D5580`.
///
/// # Returns
/// The `0x801D5580` result.
///
/// # Confidence
/// high - one load, two moves and the tail branch are literal.
pub unsafe fn forward_to_801d5580_802b9a90(this: usize, value: u32) -> u32 {
    let obj802b99a0 = Obj802b99a0::at(this);
    platform::call2(0x801D_5580, value, obj802b99a0.unk_10())
}

/// Constant `0` result.
///
/// # Original (untabled)
/// - `0x802BA180..0x802BA184` (8 bytes); no `functions.tsv` row.
/// - observed: `li r3,0`, `blr`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_0_802ba180() -> u32 {
    0
}

/// Constant `0` result.
///
/// # Original (untabled)
/// - `0x802BA1A0..0x802BA1A4` (8 bytes); no `functions.tsv` row.
/// - observed: `li r3,0`, `blr`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_0_802ba1a0() -> u32 {
    0
}

/// Constant `0` result.
///
/// # Original (untabled)
/// - `0x802BA1B0..0x802BA1B4` (8 bytes); no `functions.tsv` row.
/// - observed: `li r3,0`, `blr`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_0_802ba1b0() -> u32 {
    0
}

/// Constant `0` result.
///
/// # Original (untabled)
/// - `0x802BA1C0..0x802BA1C4` (8 bytes); no `functions.tsv` row.
/// - observed: `li r3,0`, `blr`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_0_802ba1c0() -> u32 {
    0
}

/// Tail-dispatches `(inner, a, *(this+0x08))` through the inner object's `+0x14`.
///
/// # Original (untabled)
/// - `0x802BA250..0x802BA268` (0x1C bytes); no `functions.tsv` row.
/// - observed: `lwz r3,0x4(r3)`, `lwz r5,0x8(r5)`, then `bcctr` through
///   `+0x14` with `r4` still the caller's `a`.
///
/// # Returns
/// The slot's result.
///
/// # Confidence
/// high - both loads, the slot index and the dispatch are literal.
pub unsafe fn dispatch_inner_slot14_802ba250(this: usize, a: u32) -> u32 {
    let obj802ba250 = Obj802ba250::at(this);
    let inner = obj802ba250.unk_4() as usize;
    let extra = obj802ba250.unk_8();
    let slot = platform::read_u32(platform::read_u32(inner) as usize + 0x14) as usize;
    platform::call3(slot, inner as u32, a, extra)
}

/// Tail-dispatches `(inner, a)` through the inner object's `+0x18`.
///
/// # Original (untabled)
/// - `0x802BA270..0x802BA280` (0x14 bytes); no `functions.tsv` row.
/// - observed: `lwz r3,0x4(r3)`, `lwz r12,0x18(r12)`, `bcctr 20,0` with `r4`
///   unchanged.
///
/// # Returns
/// The slot's result.
///
/// # Confidence
/// high - one load, the slot index and the dispatch are literal.
pub unsafe fn dispatch_inner_slot18_802ba270(this: usize, a: u32) -> u32 {
    let obj802ba250 = Obj802ba250::at(this);
    let inner = obj802ba250.unk_4() as usize;
    let slot = platform::read_u32(platform::read_u32(inner) as usize + 0x18) as usize;
    platform::call2(slot, inner as u32, a)
}

/// Builds a four-word record `{leader, this, value, 0}` in `*out`.
///
/// # Original (untabled)
/// - `0x802BA290..0x802BA2A8` (0x1C bytes); no `functions.tsv` row.
/// - observed: the leader word is loaded from `0x8042F118` (it holds
///   `0x802BA250`), then `stw r3,0x4(r4)`, `stw r5,0x8(r4)`, `stw 0,0xC(r4)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all four stores and the loaded leader word are literal.
pub unsafe fn build_four_word_record_802ba290(this: usize, out: usize, value: u32) {
    let out_view = Obj802ba290Out::at(out);
    out_view.set_unk_0(0x8042_F118);
    out_view.set_unk_4(this as u32);
    out_view.set_unk_8(value);
    out_view.set_unk_c(0);
}

/// Constant `4` result.
///
/// # Original (untabled)
/// - `0x802BA2C0..0x802BA2C4` (8 bytes); no `functions.tsv` row.
/// - observed: `li r3,4`, `blr`.
///
/// # Returns
/// `4`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_4_802ba2c0() -> u32 {
    4
}

/// Tail-forwards `this` unchanged to `0x802BBFA0`.
///
/// # Original (untabled)
/// - `0x802BACF0..0x802BACF0` (4 bytes); no `functions.tsv` row.
/// - observed: `b 0x802BBFA0` and nothing else.
///
/// # Returns
/// The `0x802BBFA0` result.
///
/// # Confidence
/// high - a single tail branch.
pub unsafe fn forward_to_egg_video_get_tick_per_v_retrace_802bacf0(this: usize) -> u32 {
    platform::call1(0x802B_BFA0, this as u32)
}

/// Starts a fade from state 0 and resets the counter.
///
/// # Original (untabled)
/// - `0x802BB150..0x802BB174` (0x28 bytes); no `functions.tsv` row.
/// - observed: `lwz r0,0x4(r3)`, `cntlzw`, `rlwinm. r5,r0,27,5,31` (a
///   `cntlzw == 32` test), on true `stw 2,+0x4` / `sth 0,+0xC`, then
///   `mr r3,r5` - the caller's `r5` is the result.
///
/// # Returns
/// One if the fade started, zero otherwise.
///
/// # Confidence
/// high - the `cntlzw`/`rlwinm` pair and both stores are literal.
pub unsafe fn start_fade_in_802bb150(this: usize) -> u32 {
    let obj802bb150 = Obj802bb150::at(this);
    let start = obj802bb150.state() == 0;
    if start {
        obj802bb150.set_state(2);
        obj802bb150.set_counter(0);
    }
    start as u32
}

/// Starts a fade from state 1 and resets the counter.
///
/// # Original (untabled)
/// - `0x802BB180..0x802BB1A8` (0x2C bytes); no `functions.tsv` row.
/// - observed: as `0x802BB150` but the tested word is `+0x04 - 1` and the state
///   written on the true arm is `3`.
///
/// # Returns
/// One if the fade started, zero otherwise.
///
/// # Confidence
/// high - the `addi -1`, the `cntlzw`/`rlwinm` pair and both stores are literal.
pub unsafe fn start_fade_out_802bb180(this: usize) -> u32 {
    let obj802bb150 = Obj802bb150::at(this);
    let start = obj802bb150.state() == 1;
    if start {
        obj802bb150.set_state(3);
        obj802bb150.set_counter(0);
    }
    start as u32
}

/// Steps the four-state fade machine on `+0x04` and updates `+0x0C` / `+0x13`.
///
/// # Original (untabled)
/// - `0x802BB1B0..0x802BB290` (0xE4 bytes); no `functions.tsv` row.
/// - observed: a `state = *(u32*)(this+4)` switch - state 1 stores `0` and state
///   0 stores `0xFF` into `+0x13`; states 2 and 3 bump the `u16` counter at
///   `+0x0C`, wrap it against the `u16` span at `+0x0A`, reset the state
///   (`2 -> 1`, `3 -> 0`), copy bit0 (state 2) or bit1 (state 3) of `+0x08` into
///   the result, and write `255 - q` (state 2) or `q` (state 3) where
///   `q = (((v << 8) & 0xFFFF00) - (v & 0xFFFF)) / span`; every arm joins the
///   `mr r3,r6` / `blr` exit.
///
/// # Returns
/// `0` except on the wrap of state 2 (`+0x08` bit0) or state 3 (`+0x08` bit1).
///
/// # Confidence
/// high - the state compares, both interpolations and the stores are literal;
/// the meaning of the returned bit is inferred from its callers only.
pub unsafe fn step_fade_state_802bb1b0(this: usize) -> u32 {
    let obj802bb150 = Obj802bb150::at(this);
    let mut flag = 0u32;
    match obj802bb150.state() {
        1 => obj802bb150.set_unk_13(0x00),
        0 => obj802bb150.set_unk_13(0xFF),
        2 => {
            let count = obj802bb150.counter() as u32;
            let span = obj802bb150.unk_a() as u32;
            obj802bb150.set_counter((count + 1) as u16);
            let mut value = count;
            if count > span {
                flag = (obj802bb150.unk_8() & 1) as u32;
                obj802bb150.set_state(1);
                value = span;
            }
            let q = (value * 255).checked_div(span).unwrap_or(0);
            obj802bb150.set_unk_13((255 - q) as u8);
        }
        3 => {
            let count = obj802bb150.counter() as u32;
            let span = obj802bb150.unk_a() as u32;
            obj802bb150.set_counter((count + 1) as u16);
            let value = if count <= span {
                count
            } else {
                if count > span + 1 {
                    flag = ((obj802bb150.unk_8() >> 1) & 1) as u32;
                    obj802bb150.set_state(0);
                }
                span
            };
            let q = (value * 255).checked_div(span).unwrap_or(0);
            obj802bb150.set_unk_13(q as u8);
        }
        _ => {}
    }
    flag
}

/// Sets bit `0x20` of the flag byte at `+0x09` when it is clear.
///
/// # Original (untabled)
/// - `0x802BB800..0x802BB818` (0x1C bytes); no `functions.tsv` row.
/// - observed: `lbz r0,0x9(r3)`, `rlwinm. r0,r0,0,27,27`, `beqlr`, then
///   `ori r0,r0,0x20` and `stb r0,0x9(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the tested bit, the OR and the store are literal.
pub unsafe fn set_flag_bit20_802bb800(this: usize) {
    let obj802bb660 = Obj802bb660::at(this);
    let flags = obj802bb660.unk_9();
    if flags & 0x10 == 0 {
        return;
    }
    obj802bb660.set_unk_9(flags | 0x20);
}

/// Sets bit `0x40` and clears bit `0x20` of the flag byte at `+0x09`.
///
/// # Original (untabled)
/// - `0x802BB820..0x802BB83C` (0x20 bytes); no `functions.tsv` row.
/// - observed: `lbz r0,0x9(r3)`, `rlwinm. r0,r0,0,26,26`, `beqlr`, then
///   `ori 0x40`, `andi. 0xDF` and `stb r0,0x9(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both masks and the store are literal.
pub unsafe fn update_flag_bits_802bb820(this: usize) {
    let obj802bb660 = Obj802bb660::at(this);
    let flags = obj802bb660.unk_9();
    if flags & 0x20 == 0 {
        return;
    }
    obj802bb660.set_unk_9((flags | 0x40) & 0xDF);
}

/// Dispatches on `+0x98`: `1` goes to `0x802BBF40(0)`, anything else to
/// `0x802BBFA0(this)`.
///
/// # Original (untabled)
/// - `0x802BBA10..0x802BBA24` (0x18 bytes); no `functions.tsv` row.
/// - observed: `lwz r0,0x98(r3)`, `cmpi 1`, `bne`; the equal arm is
///   `li r3,0` + `b 0x802BBF40`, the other is `b 0x802BBFA0`.
///
/// # Returns
/// The selected callee's result.
///
/// # Confidence
/// high - the compare and both tail branches are literal.
pub unsafe fn dispatch_by_mode_802bba10(this: usize) -> u32 {
    let obj802bb660 = Obj802bb660::at(this);
    if obj802bb660.unk_98() == 1 {
        platform::call1(0x802B_BF40, 0)
    } else {
        platform::call1(0x802B_BFA0, this as u32)
    }
}

/// Tail-dispatches through the object's `+0x14` vtable slot.
///
/// # Original (untabled)
/// - `0x802BE820..0x802BE82C` (0x10 bytes); no `functions.tsv` row.
/// - observed: `lwz r12,0x0(r3)`, `lwz r12,0x14(r12)`, `mtspr ctr,r12`,
///   `bcctr 20,0`.
///
/// # Returns
/// The slot's result.
///
/// # Confidence
/// high - the four instructions are the whole body.
pub unsafe fn dispatch_slot14_802be820(this: usize) -> u32 {
    let slot = platform::read_u32(platform::read_u32(this) as usize + 0x14) as usize;
    platform::call1(slot, this as u32)
}

/// Returns the address of the record at `this + 0x34`.
///
/// # Original (untabled)
/// - `0x802BE9F0..0x802BE9F4` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,52`, `blr`.
///
/// # Returns
/// `this + 0x34`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_34_802be9f0(this: usize) -> usize {
    this + 0x34
}

/// Copies the owner's `+0x64..0x6C` triple into a three-word vector.
///
/// # Original (untabled)
/// - `0x802BECD0..0x802BECE8` (0x1C bytes); no `functions.tsv` row.
/// - observed: `lwz r5,0x64(r4)`, `lwz r0,0x68(r4)`, `stw r0,0x4(r3)`,
///   `stw r5,0x0(r3)`, `lwz r0,0x6C(r4)`, `stw r0,0x8(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all three word pairs are literal.
pub unsafe fn copy_owner_triple_802becd0(out: usize, owner: usize) {
    let out_view = Obj802becd0Out::at(out);
    let owner_view = Obj802becd0::at(owner);
    out_view.set_unk_0(owner_view.unk_64());
    out_view.set_unk_4(owner_view.unk_68());
    out_view.set_unk_8(owner_view.unk_6c());
}

/// Returns the address of the sub-object at `this + 4`.
///
/// # Original (untabled)
/// - `0x802BECF0..0x802BECF4` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,4`, `blr`.
///
/// # Returns
/// `this + 4`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_4_802becf0(this: usize) -> usize {
    this + 4
}

/// Returns the address of the sub-object at `this + 4` (second alias).
///
/// # Original (untabled)
/// - `0x802BED00..0x802BED04` (8 bytes); no `functions.tsv` row.
/// - observed: `addi r3,r3,4`, `blr` - byte-identical to `0x802BECF0`.
///
/// # Returns
/// `this + 4`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn get_addr_4_802bed00(this: usize) -> usize {
    this + 4
}

/// Offset-scales a point by half the `+0x44` basis and negates the `+0x48` term.
///
/// # Original (untabled)
/// - `0x802BF720..0x802BF75C` (0x40 bytes); no `functions.tsv` row.
/// - observed: `r6 = *(src+0x44)`, `f0 = *(src+0x48)`, `f1 = *(r6+0x10)`,
///   `f2 = 0.5f` (from `0x8042F1D0`), `fneg f4,f0`, `f0 = *(r6+0x14)`,
///   `f3 = 0.5f*f1`, `f1 = *(point+0)`, `f2 = 0.5f*f0`, `f0 = *(point+4)`,
///   `stfs f4,8(out)`, `f1 -= f3`, `f0 = f2 - f0`, `stfs f1,0(out)`,
///   `stfs f0,4(out)`.
///
/// # Returns
/// Nothing; `out = { p.x - 0.5*bx, 0.5*by - p.y, -s }`.
///
/// # Confidence
/// high - every operand and constant is literal; the `0x44` object's role as a
/// basis pair is inferred from the two loads.
pub unsafe fn offset_point_by_basis_802bf720(out: usize, src: usize, point: usize) {
    let out_view = Vec3 { addr: out as u32 };
    let point_view = Obj802bf720Point::at(point);
    let src_view = Obj802bf720::at(src);
    let basis = src_view.unk_44() as usize;
    let basis_view = Obj802bf720Basis::at(basis);
    let scale = src_view.unk_48();
    let half = platform::read_f32(0x8042_F1D0); // 0.5f
    let bx = half * basis_view.unk_10();
    let by = half * basis_view.unk_14();
    out_view.set_z(-scale);
    out_view.set_x(point_view.unk_0() - bx);
    out_view.set_y(by - point_view.unk_4());
}

/// Normalises a point against the `+0x5C`/`+0x50` half-extents and scales it.
///
/// # Original (untabled)
/// - `0x802BF760..0x802BF7D0` (0x74 bytes); no `functions.tsv` row.
/// - observed: `f2 = *(src+0x5C)` and `f3 = *(src+0x50)` are each made positive
///   by `fcmpo` against `0.0f` (from `0x8042F1B4`) plus `fneg` when not `> 0`;
///   `f5 = p.x/f2`, `f6 = 0.5f*bx`, `f2 = p.y/f3`, `f0 = 0.5f*by`,
///   `f5 *= f6`, `f2 *= f0`, `f1 = f6 + f5`, `f0 = f0 - f2`, then
///   `stfs f1,0(out)` / `stfs f0,4(out)`.
///
/// # Returns
/// Nothing; `out = { 0.5*bx*(1 + p.x/|sx|), 0.5*by*(1 - p.y/|sy|) }`.
///
/// # Confidence
/// high - the two `fcmpo`/`fneg` pairs, every product and both stores are literal.
pub unsafe fn normalise_point_to_extents_802bf760(out: usize, src: usize, point: usize) {
    let out_view = Vec3 { addr: out as u32 };
    let point_view = Obj802bf760::at(point);
    let src_view = Obj802bf720::at(src);
    let zero = platform::read_f32(0x8042_F1B4); // 0.0f
    let roll = src_view.unk_5c();
    let pitch = src_view.unk_50();
    let roll = if roll > zero { roll } else { -roll };
    let pitch = if pitch > zero { pitch } else { -pitch };
    let basis = src_view.unk_44() as usize;
    let basis_view = Obj802bf720Basis::at(basis);
    let half = platform::read_f32(0x8042_F1D0); // 0.5f
    let bx = half * basis_view.unk_10();
    let by = half * basis_view.unk_14();
    let u = point_view.unk_0() / roll;
    let v = point_view.unk_4() / pitch;
    out_view.set_x(bx + u * bx);
    out_view.set_y(by - v * by);
}

/// Normalises a point to unit space and folds in the `+0x5C..0x60` extents.
///
/// # Original (untabled)
/// - `0x802BFD40..0x802BFD9C` (0x60 bytes); no `functions.tsv` row.
/// - observed: `s = *(src+0x48)`, `f8 = -s`, `f4 = 0.5f*bx` and `f5 = 0.5f*by`
///   (basis at `*(src+0x44)`, constant `0x8042F1D0`), `f6 = (p.x - f4)/f4`,
///   `f7 = (f5 - p.y)/f5`, `f1 = s*(*(src+0x5C))`, `f0 = *(src+0x60)*f1`,
///   `f1 = f7*f1`, `f0 = f6*f0`, `stfs f8,8(out)`, `stfs f1,4(out)`,
///   `stfs f0,0(out)`.
///
/// # Returns
/// Nothing; `out = { u*e*f, v*f, -s }` with `f = s*extent`.
///
/// # Confidence
/// high - every operand, divisor and constant is literal.
pub unsafe fn scale_point_by_extents_802bfd40(out: usize, src: usize, point: usize) {
    let out_view = Vec3 { addr: out as u32 };
    let point_view = Obj802bfd40::at(point);
    let src_view = Obj802bf720::at(src);
    let basis = src_view.unk_44() as usize;
    let basis_view = Obj802bf720Basis::at(basis);
    let scale = src_view.unk_48();
    let half = platform::read_f32(0x8042_F1D0); // 0.5f
    let bx = half * basis_view.unk_10();
    let by = half * basis_view.unk_14();
    let u = (point_view.unk_0() - bx) / bx;
    let v = (by - point_view.unk_4()) / by;
    let factor = scale * src_view.unk_5c();
    let horizontal = src_view.unk_60() * factor;
    // The DOL scales the extents first, then multiplies by the normalized point.
    out_view.set_z(-scale);
    out_view.set_y(if v.is_nan() { v } else { v * factor });
    out_view.set_x(if u.is_nan() { u } else { u * horizontal });
}

/// Constant `0` result.
///
/// # Original (untabled)
/// - `0x802BFF00..0x802BFF04` (8 bytes); no `functions.tsv` row.
/// - observed: `li r3,0`, `blr`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_0_802bff00() -> u32 {
    0
}

/// Constant `1` result.
///
/// # Original (untabled)
/// - `0x802BFF20..0x802BFF24` (8 bytes); no `functions.tsv` row.
/// - observed: `li r3,1`, `blr`.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_1_802bff20() -> u32 {
    1
}

use crate::audio::seq::{ nw4r_snd_sound_archive_is_available, nw4r_snd_sound_handle_detach_sound, nw4r_snd_sound_archive_read_sound_info, nw4r_snd_sound_player_detail_can_play_sound, nw4r_snd_sound_archive_get_sound_type, nw4r_snd_seq_sound_ctor, nw4r_snd_strm_sound_ctor, nw4r_snd_sound_player_detail_append_sound, nw4r_snd_sound_player_detail_alloc_player_heap, nw4r_snd_sound_archive_read_seq_sound_info, nw4r_snd_sound_archive_player_prepare_seq_impl, nw4r_snd_sound_archive_detail_read_strm_sound_info, nw4r_snd_sound_archive_player_prepare_strm_impl, nw4r_snd_sound_archive_detail_read_wave_sound_info, nw4r_snd_sound_archive_player_prepare_wave_sound_impl, nw4r_snd_sound_handle_detail_attach_sound };

/// Reads the live sequence manager (`0x8027B5F0`) - local stand-in for the
/// private `audio::seq` helper so this untabled dispatcher can live in the
/// address-range module.
#[cfg(feature = "guest-memory")]
unsafe fn p13_seq_manager() -> u32 {
    crate::platform::call_registers(0x8027_B5F0, &[], &[]).expect("seq manager").r3
}

/// Returns the sequence manager from the guest getter at `0x8027B5F0`.
#[cfg(not(feature = "guest-memory"))]
unsafe fn p13_seq_manager() -> u32 {
    let function: extern "C" fn() -> u32 = core::mem::transmute(0x8027_B5F0usize);
    function()
}

/// Locks the sequence manager mutex at `+0x354`.
#[inline]
unsafe fn p13_seq_lock() {
    let manager = p13_seq_manager();
    platform::call1(0x801B_2E60, manager.wrapping_add(0x354));
}

/// Unlocks the sequence manager mutex at `+0x354`.
#[inline]
unsafe fn p13_seq_unlock() {
    let manager = p13_seq_manager();
    platform::call1(0x801B_2F40, manager.wrapping_add(0x354));
}

/// Adds two priority values and clamps the sum to the priority range.
#[inline]
fn p13_clamp_priority(a: u32, b: u32) -> u32 {
    let value = a.wrapping_add(b) as i32;
    if value < 0x80 {
        (value & !(value >> 31)) as u32
    } else {
        0x7f
    }
}

/// Claims a sequence player for one cue id, admits it against the bank-slot and
/// queue priorities, links it into the cost-ordered live list, then starts the
/// sequence of the entry's type.
///
/// # Original (untabled)
/// - Ghidra: none - `functions.tsv` has no row for `0x80278AD0`; the only sites
///   that reach it are the two cue-object vtable leaves below.
/// - Address: `0x80278AD0`, extent `0xA34` bytes (653 instructions), ending at
///   the `bclr 20,0` at `0x80279504`. The next start is `0x80279510`; the two
///   `OP_0` words at `0x80279508`/`0x8027950C` pad the extent.
/// - Callers: the shared dispatcher of the cue-object vtable `0x8032E040` in
///   `src/audio/seq.rs`. `forward_to_80278ad0_80275590` (slot 3, word `0x8032E04C`) and
///   `forward_to_80278ad0_802755b0` (slot 4, word `0x8032E050`) *branch* here, so each keeps its
///   own frame and passes `(archive, holder, id, record, queues, byte, cfg)`;
///   slot 3 zeroes the `record` word, slot 4 forwards its own fourth word.
/// - Frame: `stwu r1,-0xB0`; `addi r11,r1,0xB0` plus `0x802DCD40`
///   (`_savegpr_14`) saves `r14`..`r31`, `0x802DCD8C` (`_restgpr_14`) restores
///   them at `0x802794F0`; the LR sits at `r1+0xB4`.
/// - Stack slots: the `r8` spill byte at `r1+0x08`; the three link cells at
///   `r1+0x0C`, `+0x10` and `+0x14`; the three resolver records at `r1+0x18`
///   (2 words), `+0x20` (3 words) and `+0x2C` (5 words), which are mutually
///   exclusive and tile `0x18..0x40`; the eight-word entry block at `r1+0x40`
///   (`0x40..0x60`); and the two start words at `r1+0x60`/`r1+0x64`.
/// - Evidence: `work/p13b-d.txt` (the `LEN=680 STOP=0` dump of the extent).
///
/// # Observed
/// - `0x80278AE4`: `r0 = *(this + 0x10)`; `0x80278B14` calls `0x802756B0(r0)`
///   when it is non-zero, else the result is `0`. A zero result returns `7`.
/// - `0x80278B38`: when `*(holder) != 0` the holder is detached first with
///   `0x8027A200(holder)`.
/// - `0x80278B4C`: `0x80275780(*(this + 0x10), id, r1 + 0x40)` fills the
///   eight-word entry block; `0` returns `3`.
/// - `0x80278B70..0x80278B84`: the defaults are `r29 = info[3]`
///   (`*(entry + 0x15)`), `r14 = info[1]` (`*(entry + 8)`), `r17 = info[2]`
///   (`*(entry + 0x2A)`), `r31 = r30 = 0` and `r1+0x64 = r1+0x60 = 0`.
/// - `0x80278B8C..0x80278BD8`: when `cfg != 0`, bit `0x01` of `*cfg` loads
///   `r31`/`r30` from `+0x04`/`+0x08`, bit `0x04` loads `r29` from `+0x10`, bit
///   `0x02` loads `r14` from `+0x0C`, bit `0x08` loads `r17` from `+0x14` and
///   bit `0x10` loads `r1+0x64`/`r1+0x60` from `+0x18`/`+0x1C` - tested in that
///   order, which is not bit order.
/// - `0x80278BDC`: the caller byte selects `r28 = r29` or `r28 = r29 - 1`.
/// - `0x80278BFC`: `r27 = 0`, or `0x802676C0(record, id)` when the record is
///   non-zero. The request priority is `r16 = r28 + r27`, clamped once into
///   `r15` with the compiler's `srawi`/`andc`/`0x7F` idiom.
/// - `0x80278C28..0x80278C64`: when `r7 != 0`, the queue index `r17` selects
///   `r7 + r17 * 0x10 + 8`; an index outside `0..4` (leaving the word at
///   zero) returns `10`. When `r7 == 0` no queue is used and no error is
///   raised.
/// - `0x80278C70`: the sequence-manager mutex (`0x8027B5F0() + 0x354`, taken by
///   `0x801B2E60`) is held for the rest of the body, so every exit from here on
///   runs `0x801B2F40` first. `0x8027AEC0`, `0x80269E10`, `0x8027ABB0` and
///   `0x80269B50` take the same mutex again inside that window, so the shipped
///   code relies on a recursive lock; the nesting is reproduced as-is.
/// - `0x80278C80`: the bank slot is `*(this + 0x40) + r14 * 0x64`;
///   `0x8027AEC0(slot, r15)` must admit it. `0x80278CB8`: when the queue is
///   non-zero, `0x80269E10(queue, r15)` must admit it as well. Either refusal
///   unlocks and returns `1`.
/// - `0x80278CEC`: `0x80275770(*(this + 0x10), id)` yields the entry kind; `1`,
///   `2` and `3` run one of three near-identical claim blocks, anything else
///   unlocks and returns `3`.
/// - Each claim block locks its own list mutex (`+0x54`, `+0x7C`, `+0xA4`),
///   pops a pooled node with `0x8026DAA0` from `+0x44`, `+0x6C` or `+0x94`, and
///   when the pool is empty inspects `this + 0x48`/`+0x4C`
///   (`+0x70`/`+0x74`, `+0x98`/`+0x9C`): the head node is `*head - 0xF0` and is
///   released through `0x80266250(node, 0)` only while the request priority is
///   *not below* that node's `clamp(*(node + 0x98) + *(node + 0x50))` cost. Any
///   other outcome gives up with a zero node. A popped node is constructed in
///   place by `0x802723A0`, `0x8027F450` or `0x80283E10`, each called as
///   `(node, this + pool, r28, r27)`.
/// - `0x80278DFC`: the live list is walked from `*head` to the sentinel
///   `this + 0x4C` (`+0x74`, `+0x9C`) while each link's
///   `clamp(*(link - 0x58) + *(link - 0xA0))` stays at or below the request;
///   the walk stops at the first dearer node and `0x80229160(list, &link,
///   node + 0xF0)` inserts the new node before it. Every claim block
///   compares the priority clamped into `r16`/`r15` at its entry
///   (`0x80278D0C`, `0x80278EB0`, `0x80279058`); the first block's evict
///   path overwrites `r15` with the evicted head, but its compares use
///   the re-clamped `r16`.
/// - `0x80278E5C`/`0x80279004`/`0x802791AC`: a non-zero node is told the cue id
///   with `0x80267760(node, id)` and, when the record is non-zero, bound with
///   `0x802675F0(node, record)`; a zero node unlocks the manager and returns
///   `9`.
/// - `0x80279214`: `0x8027ABB0(bank_slot, node)` must accept the node, else the
///   node is released through its vtable `+0x10` slot (called with `node` only)
///   and `0xFF` is returned. `0x80279258` then asks `0x80275770` again and the
///   start route repeats the `1`/`2`/`3` split: `0x8027B010(bank_slot, node)`
///   plus `0x80275790`/`0x80279510`, `0x802757A0`/`0x80279880`, or
///   `0x802757B0`/`0x80279A30`, each start receiving
///   `(this, node, &info, &start_record, mode, delta, sequence, name)`. A
///   resolver miss releases the node and returns `3`; a non-zero start status
///   releases the node and is returned unchanged.
/// - `0x80279464`: on success the queue is drained once with
///   `0x80269B50(queue, node)`; a refusal releases the node and returns `0xFF`.
///   Then `0x80267340(node, queues)` when `r7 != 0`, `0x80267390(node, r29)`
///   when the caller byte is set (the `+0x98` cost byte is pinned to the
///   entry's base cost) and `0x8027A1B0(holder, node)` re-attaches the holder.
///   The manager is unlocked and `0` is returned.
///
/// # Arguments
/// * `this` - sound-system object (incoming `r3`): the archive wrapper at
///   `+0x10`, the bank-slot array pointer at `+0x40`, the three player pools at
///   `+0x44`, `+0x6C` and `+0x94` with their live lists at `+0x48`/`+0x4C`,
///   `+0x70`/`+0x74`, `+0x98`/`+0x9C` and their mutexes at `+0x54`, `+0x7C`
///   and `+0xA4`.
/// * `holder` - `r4`: holder object whose `+0x00` word names the node it is
///   attached to; detached up front and re-attached at `node + 0x08`.
/// * `id` - `r5`: cue/entry id resolved through the archive wrapper.
/// * `record` - `r6`: optional source record; contributes a cost through
///   `0x802676C0(record, id)` and is bound to the node with `0x802675F0`.
/// * `queues` - `r7`: optional base of four `0x10`-byte queue headers (the
///   header proper starts 8 bytes in). The same word is stored on the player at
///   `+0x14`. `// inferred:` the lane/owner record the player belongs to.
/// * `pinned` - `r8` byte, spilled to `r1+0x08`: non-zero drops the admission
///   cost by one and, after a successful start, forces the node's `+0x98` byte
///   to the entry's base cost. `// inferred:` "the caller pins the cost".
/// * `cfg` - `r9`: optional override block. `*cfg` is the presence mask and
///   `+0x04` mode, `+0x08` delta, `+0x0C` bank index, `+0x10` base cost,
///   `+0x14` queue index, `+0x18` sequence and `+0x1C` name.
///
/// # Returns
/// `0` success; `1` the bank slot or the queue refused the priority; `3` the
/// entry block or the per-type record could not be resolved, or the entry kind
/// is 0 on the second query; `7` the archive wrapper reports no loaded file;
/// `9` no player could be claimed for the kind; `10` the per-type queue header
/// was missing; `0xFF` the player could not be inserted or the queue drain was
/// refused. A non-zero status of the chosen start route is returned unchanged.
///
/// # Side effects
/// * takes and releases the sequence-manager mutex (`0x8027B5F0() + 0x354`),
/// * takes and releases one of the three pool mutexes, unlinks the evicted head
///   or inserts the new node into the pool's live list,
/// * releases the evicted head and, on failure, the claimed node through
///   `0x80266250` or the node's vtable `+0x10` slot,
/// * constructs a player into pooled storage (`0x802723A0`, `0x8027F450`,
///   `0x80283E10`), then writes the node's `+0x14`, `+0x98`, the holder link at
///   `+0x08` and the source-record binding,
/// * starts a sequence, which opens a stream and writes its tempo, volume and
///   callback fields.
///
/// # Safety
/// `this` must be the live sound-system object with the archive wrapper at
/// `+0x10`; `holder` must be writable for four bytes and its `+0x00` word
/// either zero or a live node; `id` must name an id of the loaded archive;
/// `record`, `queues` and `cfg` are optional but, when non-zero, must be live
/// blocks of the shapes above; the sequence manager must be initialised and
/// every pooled node must still carry the class vtable its pool expects. The
/// manager mutex is taken through the module's `lock_seq_manager` /
/// `unlock_seq_manager` pair, and every exit after the lock - including the
/// three pool-mutex give-ups that unlock the pool first - must release it exactly
/// once.
///
/// # Confidence
/// high for the control flow, the guards, both clamps, the field offsets and the
/// call order - each is a literal instruction in the extent. medium for the
/// roles of `holder`, `record`, `queues`, `pinned` and the `cfg` fields, which
/// are read off their destinations rather than from a symbol.
pub unsafe fn claim_pool_and_start_sound_80278ad0(
    this: usize,
    holder: usize,
    id: u32,
    record: usize,
    queues: usize,
    pinned: u8,
    cfg: usize,
) -> u32 {
    let cfg_view = Obj80278ad0Cfg::at(cfg);
    let obj80278ad0 = Obj80278ad0::at(this);
    let archive = obj80278ad0.archive();

    // 0x80278AE4..0x80278B28: the wrapper's loaded flag decides 7.
    let loaded = if archive != 0 {
        nw4r_snd_sound_archive_is_available(archive as usize)
    } else {
        0
    };
    if loaded == 0 {
        return 7;
    }

    // 0x80278B2C: drop the holder from whatever node still names it.
    if platform::read_u32(holder) != 0 {
        nw4r_snd_sound_handle_detach_sound(holder);
    }

    // 0x80278B40..0x80278B5C: the eight-word entry block at r1+0x40; it is
    // also the request block the start routes receive.
    let info = crate::platform::GuestLocal::at_frame_unwritten(0x40, [0u32; 8]);
    let info_base = info.as_ptr() as usize;
    let info_base_view = Obj80278ad0InfoBase::at(info_base);
    if nw4r_snd_sound_archive_read_sound_info(archive as usize, id, info_base) == 0 {
        return 3;
    }

    // 0x80278B70..0x80278B84: defaults taken straight out of the entry, with
    // the two start words zeroed.
    let mut bank_index = info_base_view.unk_4();
    let mut queue_index = info_base_view.unk_8();
    let mut base_cost = info_base_view.unk_c();
    let mut mode = 0u32;
    let mut delta = 0u32;
    let mut sequence = 0u32;
    let mut name = 0u32;

    // 0x80278B8C..0x80278BD8: the override mask, tested in this order.
    if cfg != 0 {
        let flags = cfg_view.unk_0();
        if flags & 0x01 != 0 {
            mode = cfg_view.unk_4();
            delta = cfg_view.unk_8();
        }
        if flags & 0x04 != 0 {
            base_cost = cfg_view.unk_10();
        }
        if flags & 0x02 != 0 {
            bank_index = cfg_view.unk_c();
        }
        if flags & 0x08 != 0 {
            queue_index = cfg_view.unk_14();
        }
        if flags & 0x10 != 0 {
            sequence = cfg_view.unk_18();
            name = cfg_view.unk_1c();
        }
    }

    // 0x80278BDC: `r28`, the cost the player is constructed with.
    let step = if pinned != 0 {
        base_cost.wrapping_sub(1)
    } else {
        base_cost
    };

    // 0x80278BF0: the source record's own cost (`r27`) and the request `r16`.
    let mut source_cost = 0u32;
    if record != 0 {
        source_cost = platform::call2(0x8026_76C0, record as u32, id);
    }
    let limit = p13_clamp_priority(step, source_cost);

    // 0x80278C28..0x80278C64: one of four 0x10-byte queue headers, whose own
    // header starts 8 bytes in. Only a supplied table can fail here.
    let mut queue = 0usize;
    if queues != 0 {
        let index = queue_index as i32;
        if index >= 0 && index < 4 {
            queue = queues + queue_index as usize * 0x10 + 8;
        }
        if queue == 0 {
            return 10;
        }
    }

    // 0x80278C68: everything below runs under the sequence-manager mutex.
    p13_seq_lock();

    // 0x80278C80: admission against the bank slot the entry names. The slot
    // array base is the pointer at `+0x40`, and the slots are 0x64 bytes each.
    let bank_slot =
        obj80278ad0.bank_table() as usize + bank_index as usize * 0x64;
    if nw4r_snd_sound_player_detail_can_play_sound(bank_slot, limit as i32) == 0 {
        p13_seq_unlock();
        return 1;
    }

    // 0x80278CA8: and against the per-type queue, when there is one.
    if queue != 0 && platform::call2(0x8026_9E10, queue as u32, limit) == 0 {
        p13_seq_unlock();
        return 1;
    }

    // 0x80278CD8: `r25`, `r24` and `r23` are all zeroed here; the claim blocks
    // below alias that single slot.
    let mut node: usize = 0;

    match nw4r_snd_sound_archive_get_sound_type(archive as usize, id) {
        // ------------------------------------------------------------------
        // 0x80278D0C - kind 1: pool +0x44, live list +0x48/+0x4C, mutex +0x54,
        // constructor 0x802723A0, link cell r1+0x14.
        // ------------------------------------------------------------------
        1 => {
            // 0x80278D24..0x80278D2C: the live-list mutex, then an empty slot.
            let list_mutex = this + 0x54;
            platform::call1(0x801B_2E60, list_mutex as u32);

            let claimed: usize = 'claim: {
                let mut candidate: usize = 0;
                loop {
                    if candidate == 0 {
                        candidate =
                            platform::call1(0x8026_DAA0, (this + 0x44) as u32) as usize;
                        if candidate == 0 {
                            // 0x80278D68: nothing pooled - evict the head of the
                            // live list when the request outranks it.
                            let head = if obj80278ad0.unk_48() != 0 {
                                obj80278ad0.unk_4c().wrapping_sub(0xf0) as usize
                            } else {
                                0
                            };
                            if head == 0 {
                                platform::call1(0x801B_2F40, list_mutex as u32);
                                break 'claim 0;
                            }
                            let head_cost = p13_clamp_priority(
                                Obj80278ad0Node::at(head).cost() as u32,
                                Obj80278ad0Node::at(head).unk_50(),
                            ) as i32;
                            if (limit as i32) < head_cost {
                                platform::call1(0x801B_2F40, list_mutex as u32);
                                break 'claim 0;
                            }
                            platform::call1(0x801B_2F40, list_mutex as u32);
                            platform::call2(0x8026_6250, head as u32, 0);
                            platform::call1(0x801B_2E60, list_mutex as u32);
                            continue;
                        }
                        // 0x80278D50: construct the outer sequence player.
                        candidate = nw4r_snd_seq_sound_ctor(
                            candidate,
                            (this + 0x44) as u32,
                            step,
                            source_cost,
                        );
                    }
                    if candidate != 0 {
                        break;
                    }
                }

                // 0x80278DFC: walk the live list by descending cost and insert
                // before the first dearer node.
                let sentinel = this + 0x4c;
                let mut link = obj80278ad0.unk_4c() as usize;
                while link != sentinel {
                    let node_cost = p13_clamp_priority(
                        platform::read_u8(link.wrapping_sub(0x58)) as u32,
                        platform::read_u32(link.wrapping_sub(0xa0)),
                    ) as i32;
                    if (limit as i32) < node_cost {
                        break;
                    }
                    link = platform::read_u32(link) as usize;
                }

                // 0x80278E40: the walk's landing link is spilled to r1+0x14 and
                // its address is what the insert receives.
                let link_cell = crate::platform::GuestLocal::at_frame(0x14, 0u32);
                platform::write_u32(link_cell.as_ptr() as usize, link as u32);
                platform::call3(
                    0x8022_9160,
                    (this + 0x48) as u32,
                    link_cell.as_ptr() as u32,
                    (candidate + 0xf0) as u32,
                );
                platform::call1(0x801B_2F40, list_mutex as u32);
                candidate
            };

            if claimed == 0 {
                p13_seq_unlock();
                return 9;
            }
            // 0x80278E6C: tell the player the id, then bind the caller's source
            // record. `// unknown:` which player fields `0x80267760` rewrites and
            // what each of the five record words means to `0x802675F0`.
            platform::call2(0x8026_7760, claimed as u32, id);
            if record != 0 {
                platform::call2(0x8026_75F0, claimed as u32, record as u32);
            }
            node = claimed;
        }

        // ------------------------------------------------------------------
        // 0x80278EB0 - kind 2: pool +0x6C, live list +0x70/+0x74, mutex +0x7C,
        // constructor 0x8027F450, link cell r1+0x10.
        // ------------------------------------------------------------------
        2 => {
            // 0x80278EC8..0x80278ED4: the live-list mutex, then an empty slot.
            let list_mutex = this + 0x7c;
            platform::call1(0x801B_2E60, list_mutex as u32);

            let claimed: usize = 'claim: {
                let mut candidate: usize = 0;
                loop {
                    if candidate == 0 {
                        candidate =
                            platform::call1(0x8026_DAA0, (this + 0x6c) as u32) as usize;
                        if candidate == 0 {
                            let head = if obj80278ad0.unk_70() != 0 {
                                obj80278ad0.unk_74().wrapping_sub(0xf0) as usize
                            } else {
                                0
                            };
                            if head == 0 {
                                platform::call1(0x801B_2F40, list_mutex as u32);
                                break 'claim 0;
                            }
                            let head_cost = p13_clamp_priority(
                                Obj80278ad0Node::at(head).cost() as u32,
                                Obj80278ad0Node::at(head).unk_50(),
                            ) as i32;
                            if (limit as i32) < head_cost {
                                platform::call1(0x801B_2F40, list_mutex as u32);
                                break 'claim 0;
                            }
                            platform::call1(0x801B_2F40, list_mutex as u32);
                            platform::call2(0x8026_6250, head as u32, 0);
                            platform::call1(0x801B_2E60, list_mutex as u32);
                            continue;
                        }
                        // 0x80278EF4: construct the large element player.
                        candidate = nw4r_snd_strm_sound_ctor(
                            candidate,
                            (this + 0x6c) as u32,
                            step,
                            source_cost,
                        ) as usize;
                    }
                    if candidate != 0 {
                        break;
                    }
                }

                let sentinel = this + 0x74;
                let mut link = obj80278ad0.unk_74() as usize;
                while link != sentinel {
                    let node_cost = p13_clamp_priority(
                        platform::read_u8(link.wrapping_sub(0x58)) as u32,
                        platform::read_u32(link.wrapping_sub(0xa0)),
                    ) as i32;
                    if (limit as i32) < node_cost {
                        break;
                    }
                    link = platform::read_u32(link) as usize;
                }

                let link_cell = crate::platform::GuestLocal::at_frame(0x10, 0u32);
                platform::write_u32(link_cell.as_ptr() as usize, link as u32);
                platform::call3(
                    0x8022_9160,
                    (this + 0x70) as u32,
                    link_cell.as_ptr() as u32,
                    (candidate + 0xf0) as u32,
                );
                platform::call1(0x801B_2F40, list_mutex as u32);
                candidate
            };

            if claimed == 0 {
                p13_seq_unlock();
                return 9;
            }
            platform::call2(0x8026_7760, claimed as u32, id);
            if record != 0 {
                platform::call2(0x8026_75F0, claimed as u32, record as u32);
            }
            node = claimed;
        }

        // ------------------------------------------------------------------
        // 0x80279058 - kind 3: pool +0x94, live list +0x98/+0x9C, mutex +0xA4,
        // constructor 0x80283E10, link cell r1+0x0C.
        // ------------------------------------------------------------------
        3 => {
            // 0x80279070..0x8027907C: the live-list mutex, then an empty slot.
            let list_mutex = this + 0xa4;
            platform::call1(0x801B_2E60, list_mutex as u32);

            let claimed: usize = 'claim: {
                let mut candidate: usize = 0;
                loop {
                    if candidate == 0 {
                        candidate =
                            platform::call1(0x8026_DAA0, (this + 0x94) as u32) as usize;
                        if candidate == 0 {
                            let head = if obj80278ad0.unk_98() != 0 {
                                obj80278ad0.unk_9c().wrapping_sub(0xf0) as usize
                            } else {
                                0
                            };
                            if head == 0 {
                                platform::call1(0x801B_2F40, list_mutex as u32);
                                break 'claim 0;
                            }
                            let head_cost = p13_clamp_priority(
                                Obj80278ad0Node::at(head).cost() as u32,
                                Obj80278ad0Node::at(head).unk_50(),
                            ) as i32;
                            if (limit as i32) < head_cost {
                                platform::call1(0x801B_2F40, list_mutex as u32);
                                break 'claim 0;
                            }
                            platform::call1(0x801B_2F40, list_mutex as u32);
                            platform::call2(0x8026_6250, head as u32, 0);
                            platform::call1(0x801B_2E60, list_mutex as u32);
                            continue;
                        }
                        // 0x802790A8: `unknown:` the third player class - same
                        // `(object, param_2, param_3, param_4)` constructor shape
                        // as the other two, vtable `0x8034F298`.
                        candidate = platform::call4(
                            0x8028_3E10,
                            candidate as u32,
                            (this + 0x94) as u32,
                            step,
                            source_cost,
                        ) as usize;
                    }
                    if candidate != 0 {
                        break;
                    }
                }

                let sentinel = this + 0x9c;
                let mut link = obj80278ad0.unk_9c() as usize;
                while link != sentinel {
                    let node_cost = p13_clamp_priority(
                        platform::read_u8(link.wrapping_sub(0x58)) as u32,
                        platform::read_u32(link.wrapping_sub(0xa0)),
                    ) as i32;
                    if (limit as i32) < node_cost {
                        break;
                    }
                    link = platform::read_u32(link) as usize;
                }

                let link_cell = crate::platform::GuestLocal::at_frame(0x0c, 0u32);
                platform::write_u32(link_cell.as_ptr() as usize, link as u32);
                platform::call3(
                    0x8022_9160,
                    (this + 0x98) as u32,
                    link_cell.as_ptr() as u32,
                    (candidate + 0xf0) as u32,
                );
                platform::call1(0x801B_2F40, list_mutex as u32);
                candidate
            };

            if claimed == 0 {
                p13_seq_unlock();
                return 9;
            }
            platform::call2(0x8026_7760, claimed as u32, id);
            if record != 0 {
                platform::call2(0x8026_75F0, claimed as u32, record as u32);
            }
            node = claimed;
        }

        // 0x80279200: an entry kind outside 1..3.
        _ => {
            p13_seq_unlock();
            return 3;
        }
    }

    // 0x80279214: insert the node into the bank slot's ordering. Every rejected
    // node is released through its `+0x10` slot before the unlock.
    if nw4r_snd_sound_player_detail_append_sound(bank_slot, node) == 0 {
        let vtable = platform::read_u32(node) as usize;
        platform::call1(platform::read_u32(vtable + 0x10) as usize, node as u32);
        p13_seq_unlock();
        return 0xff;
    }

    // 0x80279250: the second kind query picks the start route.
    match nw4r_snd_sound_archive_get_sound_type(archive as usize, id) {
        // 0x80279278: type 1 - drop the stale JAS sequence of the slot, resolve
        // the four-word record at r1+0x2C and start by file/name or bank id.
        1 => {
            nw4r_snd_sound_player_detail_alloc_player_heap(bank_slot, node as u32);

            let start_record = crate::platform::GuestLocal::at_frame_unwritten(0x2c, [0u32; 5]);
            let record_base = start_record.as_ptr() as usize;
            if nw4r_snd_sound_archive_read_seq_sound_info(archive as usize, id, record_base) == 0 {
                let vtable = platform::read_u32(node) as usize;
                platform::call1(platform::read_u32(vtable + 0x10) as usize, node as u32);
                p13_seq_unlock();
                return 3;
            }

            let status = nw4r_snd_sound_archive_player_prepare_seq_impl(
                this,
                node,
                info_base,
                record_base,
                mode as i32,
                delta,
                sequence,
                name,
            );
            if status != 0 {
                let vtable = platform::read_u32(node) as usize;
                platform::call1(platform::read_u32(vtable + 0x10) as usize, node as u32);
                p13_seq_unlock();
                return status;
            }
        }

        // 0x8027931C: type 2 - the two-word record at r1+0x18, small element.
        2 => {
            let start_record = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0u32; 2]);
            let record_base = start_record.as_ptr() as usize;
            if nw4r_snd_sound_archive_detail_read_strm_sound_info(archive as usize, id, record_base) == 0 {
                let vtable = platform::read_u32(node) as usize;
                platform::call1(platform::read_u32(vtable + 0x10) as usize, node as u32);
                p13_seq_unlock();
                return 3;
            }

            let status = nw4r_snd_sound_archive_player_prepare_strm_impl(this, node, info_base, record_base, mode as i32, delta);
            if status != 0 {
                let vtable = platform::read_u32(node) as usize;
                platform::call1(platform::read_u32(vtable + 0x10) as usize, node as u32);
                p13_seq_unlock();
                return status;
            }
        }

        // 0x802793AC: type 3 - the three-word record at r1+0x20, bank-group id.
        3 => {
            let start_record = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0u32; 3]);
            let record_base = start_record.as_ptr() as usize;
            if nw4r_snd_sound_archive_detail_read_wave_sound_info(archive as usize, id, record_base) == 0 {
                let vtable = platform::read_u32(node) as usize;
                platform::call1(platform::read_u32(vtable + 0x10) as usize, node as u32);
                p13_seq_unlock();
                return 3;
            }

            let status = nw4r_snd_sound_archive_player_prepare_wave_sound_impl(this, node, info_base, record_base, mode as i32, delta);
            if status != 0 {
                let vtable = platform::read_u32(node) as usize;
                platform::call1(platform::read_u32(vtable + 0x10) as usize, node as u32);
                p13_seq_unlock();
                return status;
            }
        }

        // 0x8027943C: the kind fell back to 0 between the two queries.
        _ => {
            let vtable = platform::read_u32(node) as usize;
            platform::call1(platform::read_u32(vtable + 0x10) as usize, node as u32);
            p13_seq_unlock();
            return 3;
        }
    }

    // 0x80279464: drain the queue once. A refusal is reported as 0xFF.
    if queue != 0 && platform::call2(0x8026_9B50, queue as u32, node as u32) == 0 {
        let vtable = platform::read_u32(node) as usize;
        platform::call1(platform::read_u32(vtable + 0x10) as usize, node as u32);
        p13_seq_unlock();
        return 0xff;
    }

    // 0x802794A8: hand the caller's two words to the player, then attach the
    // holder. `0x80267340` stores a word at the player's `+0x14`.
    if queues != 0 {
        platform::call2(0x8026_7340, node as u32, queues as u32);
    }
    if pinned != 0 {
        // `0x80267390(node, value)` stores the low byte at `node + 0x98`; the
        // shipped body passes the whole `r29` word, so it is passed here too.
        platform::call2(0x8026_7390, node as u32, base_cost);
    }
    nw4r_snd_sound_handle_detail_attach_sound(holder, node as u32);

    p13_seq_unlock();
    0
}


/// Returns the constant `2`.
///
/// # Original (untabled)
/// - Address: `0x802B9AA0`, extent `8` bytes, ending at the `bclr 20,0` at `0x802B9AA4`;
///   the following two words are zero padding and the data word at `0x8034FD9C` points here.
/// - Observed: `li r3,2`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `2`.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn return_2_802b9aa0() -> u32 {
    2
}


/// Returns zero: last slot of the six-word reader method array.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026E060`.
/// - Address: `0x8026E060`, extent `8` bytes, ending at the `bclr 20,0` at
///   `0x8026E064`; the preceding body ends at the `bclr 20,0` at
///   `0x8026E05C`, two zero words follow, and the next body starts at
///   `0x8026E070`.
/// - Data word: `0x8034ECAC`, slot 5 of the six-word method array at
///   `0x8034EC98` (the reader vtable whose slot 4 is `0x8026E000`).
/// - Observed: `li r3,0`; `bclr 20,0`; no argument register is read.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - two literal instructions; the sibling slot 3 (`0x8026E070`) is the
/// `0x20` the reader bounds-checks.
pub unsafe fn return_0_8026e060() -> u32 {
    0
}

/// Returns `0x20`: the reader's maximum slice length.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026E070`.
/// - Address: `0x8026E070`, extent `8` bytes, ending at the `bclr 20,0` at
///   `0x8026E074`; two zero words precede and two follow, and the next body
///   starts at `0x8026E080`.
/// - Data word: `0x8034ECA4`, slot 3 of the six-word method array at
///   `0x8034EC98`.
/// - Observed: `li r3,0x20`; `bclr 20,0`; no argument register is read.
///
/// # Returns
/// `32`.
///
/// # Confidence
/// high - two literal instructions; `0x8026E000` compares its `r5` against
/// this same `0x20` bound.
pub unsafe fn return_32_8026e070() -> u32 {
    0x20
}

/// Clears the reader's base, end and position words.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026E080`.
/// - Address: `0x8026E080`, extent `20` bytes, ending at the `bclr 20,0` at
///   `0x8026E090`; two zero words precede, three follow, and the next body
///   starts at `0x8026E0A0` (`stwu r1,-0x10(r1)`).
/// - Data word: `0x8034EC40`, slot 2 of the twenty-one-word method array
///   `0x8034EC38..0x8034EC88`.
/// - Observed: `li r0,0`; `stw r0,0x14(r3)`; `stw r0,0x18(r3)`;
///   `stw r0,0x1C(r3)`; `bclr 20,0`.
///
/// # Arguments
/// - `this`: the reader whose `+0x14`, `+0x18` and `+0x1C` words are cleared.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three word stores; `0x8026E0A0` uses `+0x14` as the base, `+0x18` as the
/// end and `+0x1C` as the read position.
///
/// # Safety
/// `this + 0x14 .. this + 0x20` must be writable.
///
/// # Confidence
/// high - three stores and `blr`, all literal.
pub unsafe fn clear_reader_cursor_8026e080(this: usize) {
    let obj8026e0a0 = Obj8026e0a0::at(this);
    obj8026e0a0.set_start(0);
    obj8026e0a0.set_end(0);
    obj8026e0a0.set_cursor(0);
}

/// Returns the reader's `+0x18` word (its end pointer/size).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026E150`.
/// - Address: `0x8026E150`, extent `8` bytes, ending at the `bclr 20,0` at
///   `0x8026E154`; the preceding body ends at the `bclr 20,0` at
///   `0x8026E144`, two zero words separate them, and the next body starts at
///   `0x8026E160` (`lwz r3,0x1C(r3)`).
/// - Data word: `0x8034EC70`, slot 14 of the twenty-one-word method array
///   `0x8034EC38..0x8034EC88`.
/// - Observed: `lwz r3,0x18(r3)`; `bclr 20,0`.
///
/// # Arguments
/// - `this`: the reader object.
///
/// # Returns
/// The word at `this + 0x18`.
///
/// # Safety
/// `this + 0x18` must be readable.
///
/// # Confidence
/// high - one load and `blr`.
pub unsafe fn get_end_8026e150(this: usize) -> u32 {
    let obj8026e0a0 = Obj8026e0a0::at(this);
    obj8026e0a0.end()
}

/// Returns the word at `+0x174`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8026FEC0`.
/// - Address: `0x8026FEC0`, extent `8` bytes, ending at the `bclr 20,0` at
///   `0x8026FEC4`; the preceding body ends at the `bclr 20,0` at
///   `0x8026FEBC`, two zero words follow, and the next body starts at
///   `0x8026FED0` (`lwz r4,0x170(r3)` / `lwz r0,0x18(r3)` / `subf r3,r4,r0`).
/// - Data word: `0x8034EF48`, single site inside the code-pointer run
///   `0x8034EF28..0x8034EF5C`.
/// - Observed: `lwz r3,0x174(r3)`; `bclr 20,0`.
///
/// # Arguments
/// - `this`: the owning object.
///
/// # Returns
/// The word at `this + 0x174`.
///
/// # Safety
/// `this + 0x174` must be readable.
///
/// # Confidence
/// high - one load and `blr`; the neighbouring getter `0x8026FED0` reads
/// `+0x170` and `+0x18`, so `+0x174` is the next field.
pub unsafe fn get_range_size_8026fec0(this: usize) -> u32 {
    let obj8026f980_child = Obj8026f980Child::at(this);
    obj8026f980_child.range_size()
}

/// Returns one: a frameless two-word stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80274FF0`.
/// - Address: `0x80274FF0`, extent `8` bytes, ending at the `bclr 20,0` at
///   `0x80274FF4`; the preceding body ends at the `bclr 20,0` at
///   `0x80274FEC`, two zero words follow, and the next body starts at
///   `0x80275000` (`stwu r1,-0x10(r1)`).
/// - Data word: `0x8034F074`, slot 3 of the five-pointer run
///   `0x8034F068..0x8034F078`.
/// - Observed: `li r3,1`; `bclr 20,0`; no argument register is read.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_1_80274ff0() -> u32 {
    1
}

/// Returns the byte at `+0x107`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8027F3E0`.
/// - Address: `0x8027F3E0`, extent `8` bytes, ending at the `bclr 20,0` at
///   `0x8027F3E4`; the preceding word is the `bcctr 20,0` at `0x8027F3DC`,
///   two zero words follow, and the next body starts at `0x8027F3F0`
///   (`lbz r3,0x102(r3)`).
/// - Data word: `0x8034F1C0`, last slot of the five-word method array
///   `0x8034F1B0..0x8034F1C0` whose base vtable is `0x8034F1A0`.
/// - Observed: `lbz r3,0x107(r3)`; `bclr 20,0`.
///
/// # Arguments
/// - `this`: the block object.
///
/// # Returns
/// The byte at `this + 0x107`.
///
/// # Safety
/// `this + 0x107` must be readable.
///
/// # Confidence
/// high - one byte load and `blr`; the siblings at `0x8027F3F0`/`0x8027F400`
/// read `+0x102`/`+0x101` the same way.
pub unsafe fn get_index_8027f3e0(this: usize) -> u8 {
    let obj8027d330 = Obj8027d330::at(this);
    obj8027d330.index()
}

/// Selects one of two child-list walkers.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8029CE80`.
/// - Address: `0x8029CE80`, extent `28` bytes, ending at the `bclr 20,0` at
///   `0x8029CE98`; the `bclr 4,2` at `0x8029CE8C` is the early return. The
///   preceding body ends at the `bclr 20,0` at `0x8029CE74`, two zero words
///   separate them, one zero word follows and the sibling selector starts at
///   `0x8029CEA0`.
/// - Data word: `0x8034F6D8` (slot 0) plus the same slot of the seven
///   following vtables at `0x8034F6F0`, `0x8034F710`, `0x8034F730`,
///   `0x8034F748`, `0x8034F760`, `0x8034F778`, `0x8034F798` - eight sites.
/// - Observed: `cmpi cr0,0,r4,0`; `lis r3,0x802A`; `addi r3,r3,-0x3140`;
///   `bclr 4,2` (`beqlr`); `lis r3,0x802A`; `addi r3,r3,-0x3110`;
///   `bclr 20,0`. The two results are `0x8029CEC0` (walks the list at
///   `+0x38`, link offset from the halfword at `+0x42`, stops at
///   `[node+0x0C] == 1`) and `0x8029CEF0` (walks the array at `+0x3C`,
///   indexed by `r5`).
///
/// # Arguments
/// - `flag`: `r4`; non-zero selects the `+0x3C` walker, zero the `+0x38`
///   walker.
///
/// # Returns
/// `0x8029CEC0` when `flag != 0`, else `0x8029CEF0`.
///
/// # Confidence
/// high - both address materialisations and the `bnelr` are literal; the
/// "two walkers" wording follows the disassembly of the two returned bodies.
pub unsafe fn select_routine_8029ce80(_this: u32, flag: u32) -> usize {
    if flag != 0 {
        0x8029_CEC0
    } else {
        0x8029_CEF0
    }
}

/// Selects one of two walker variants that start from a given node.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8029CEA0`.
/// - Address: `0x8029CEA0`, extent `28` bytes, ending at the `bclr 20,0` at
///   `0x8029CEB8`; the `bclr 4,2` at `0x8029CEAC` is the early return; the
///   selector `0x8029CE80` precedes and the body `0x8029CEC0` follows after
///   one zero word.
/// - Data word: `0x8034F6DC` (slot 1) plus the same slot of the seven
///   following vtables at `0x8034F6F4`, `0x8034F714`, `0x8034F734`,
///   `0x8034F74C`, `0x8034F764`, `0x8034F77C`, `0x8034F79C` - eight sites.
/// - Observed: `cmpi cr0,0,r4,0`; `lis r3,0x802A`; `addi r3,r3,-0x30C0`;
///   `bclr 4,2` (`beqlr`); `lis r3,0x802A`; `addi r3,r3,-0x3080`;
///   `bclr 20,0`. The two results are `0x8029CF40` (advance by the halfword
///   at `+0x42`, then walk to `[node+0x0C] == 1`) and `0x8029CF80` (advance
///   with `lwzx` on the same halfword, then walk the same way).
///
/// # Arguments
/// - `flag`: `r4`; non-zero selects `0x8029CF40`, zero `0x8029CF80`.
///
/// # Returns
/// `0x8029CF40` when `flag != 0`, else `0x8029CF80`.
///
/// # Confidence
/// high - both address materialisations and the `bnelr` are literal; the
/// "advance from a given node" wording follows the disassembly of both
/// returned bodies, which consume `r4` as the starting node.
pub unsafe fn select_routine_8029cea0(_this: u32, flag: u32) -> usize {
    if flag != 0 {
        0x8029_CF40
    } else {
        0x8029_CF80
    }
}
