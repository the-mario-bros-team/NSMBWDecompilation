# Readable Rust: engine, framework, resources, boot

State of this system's readability pass (rules: `../readable-guide.md`).

## Done

- **Heaps** (`src/resource/registry.rs`, "Heaps" section, and
  `src/framework/heap_allocator.rs`): the `mHeap` creators, `mAllocator_c`,
  `mAllocatorDummyHeap_c`, `mHeapAllocator_c`, `dHeapAllocator_c`.
  Layouts `EGGHeap`, `mAllocator_c`.
- **Process system** (`registry.rs`, "The process system" section): `fBase_c`,
  `fManager_c`, `cLineMg_c`, `cTreeNd_c`/`cTreeMg_c`, `cUnaryTreeMg_c`,
  `fLiMgBa_c` and the list and tree walkers. Layouts `fManager_c`,
  `fLiNdBa_c`, `fLiNdBaPr_c`, `cLineNd_c`, `cLineMg_c`, `cTreeNd_c`,
  `cUnaryTreeNd_c`, `fProfile`.
- **Framework** (`src/framework/`, not `nw4r.rs` or `homebutton.rs`): the DVD
  error screen and language tables, the textured-quad classes, GX state save,
  draw game, the capture manager, the HOME menu manager, text writer, DVD and
  module loaders, font manager, the layout base and text box, the `dGameCom`
  helpers and the small class files.
- `src/game/actor.rs`, `path.rs`, `task.rs`.
- **`m3d` wrappers** (`registry.rs`): the model, scene leaf, animation,
  `calcRatio_c`, `proc_c` and `capture_c` functions. Raw accesses left there are
  argument pointers, resource words, stack blocks and vtable loads.
- Rename proposals: `../renames/engine.tsv`, one row for every function in this
  system's folders that the symbol map names.

## Raw accesses left in framework and game files

- Not objects: stack records and camera buffers (`dvd_err.rs`, `hbm.rs`,
  `effect_manager.rs`, `game_com.rs`), FIFO writes and palette tables
  (`nitro.rs`), static tables (`stage.rs` resources, colour tables), globals
  (`dynamic_module_callback.rs`), pointer arguments (`s_lib.rs`, the step
  functions in `task.rs`), and vtable pointer loads and stores.
- `dInfo_c` fields its layout (`layouts/ui`) does not have yet: `+0x3D0`,
  `+0x3D4`, `+0x3DA` (`lyt_text_box.rs`) and `+0x3E4`, `+0x3E8` (`game_com.rs`).
- Objects with no identified class: `*(r13-0x5490)` `+0xB8` (`game_com.rs`);
  `*(r13-0x5340)` `+0xFC` and that child's `+0x209`, `*(r13-0x56C8)` `+0x74` and
  `+0x78` (`hbm.rs`).
- `actor.rs`: `dActor_c`'s collision check `+0x90`/`+0x94`, reached through
  `cc()`.

## Next

- `src/resource/registry.rs`, the rest of it (280 functions still have raw
  accesses, about 1300 accesses): `mDvd`, `dRes_c`, `mPad`, `mEf`, `m2d`, `mFrustum_c`,
  `mPrint`, the free `m3d` functions' globals.
- `src/engine/dsys.rs` (370 functions with raw accesses, about 1900): the world map,
  water, `dCsvData_c`, `TagProcessor_c` and switch flag classes. Then
  `globals.rs`, `display.rs`, `frame.rs`.
- `src/resource/course.rs` (`dCdFile_c`), `src/boot/`.
- `main_loop.rs` and most of `archive.rs` are SDK and NW4R code (Phase 3).

## Open questions and notes for others

- `fn_80162b00` (`fBase_c::createChild`) takes only `(profile_name, parent)`;
  the params and group type pass through in `r5`/`r6`. Giving it all four
  arguments needs its adapter in `crates/native-hooks` regenerated.
- `mHeap::GetOptFlag`, `expHeapCost`, `frmHeapCost`, `adjustFrmHeap` and
  `createHeap` (`0x8016E4B0`, `E610`, `E7D0`, `E760`, `E8F0`) live in
  `src/ui/lyt.rs` (the UI system's folder).
- `layouts/actor/fBase_c.json` calls `+0x10..+0x5B` the manager (76 bytes);
  `fManager_c` itself is `0x40`. `+0x50` is the arc load queue and `+0x54` a
  `cLineMg_c` of link nodes, which that layout could type.
- Reported by a read-through of `text_writer.rs`, not yet checked against the
  listing: `Print`/`CalcRect` pass a zero `overflow_arg_area` where the game
  passes a frame pointer, and the float argument registers are saved
  unconditionally where the game branches on CR bit 6.
- Behaviour gaps in the `m3d` wrappers, from a read-through against the listing
  and not fixed (each needs a signature change and new native-hooks adapters):
  `banm_c` `getFrame`/`getRate`/`setRate`/`setFrameOnly` (`0x80168080`..
  `0x801680E0`), `fanm_c::setFrame` (`0x80168FE0`) and the `anmMatClr_c`,
  `anmTexPat_c` and `anmTexSrt_c` forwarders drop a float argument or a return
  value; `calcRatio_c::isEnd` (`0x80168CB0`) compares bits where the game uses
  `fcmpu` (differs for -0 and NaN). Smaller ones: `play`/`remove`/`setAnm` of
  the animation classes keep a pointer the game re-reads, and
  `bmdl_c::__dt` (`0x80168100`) calls its vtable slot without `this`.
