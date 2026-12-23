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
- Rename proposals: `../renames/engine.tsv`.

## Next

- The rest of `src/resource/registry.rs` that is game code: `mDvd` (commands,
  queue, stream), `dRes_c` / `info_c`, `mPad`, `dSys` helpers.
- `src/game/actor.rs`, `path.rs`, `profile.rs`, `task.rs`, `interaction.rs`,
  `yoshi.rs` and the small `src/framework/` class files.
- `src/engine/` (`dsys.rs`, `display.rs`, `main_loop.rs`, `globals.rs`,
  `frame.rs`), then `src/boot/`.
- Last: the SDK and NW4R bodies in `src/resource/` that Phase 3 replaces.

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
