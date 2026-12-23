# Readable Rust: UI, menus, HUD, scenes and save data (`ui`)

State after the twelfth batch. Layouts are in `layouts/ui/`, suggested names in
`docs/rust-plan/renames/ui.tsv`. Everything here is type-checked only; the gate
and the game have not been run.

**Not done.** `src/ui/` is partly typed, and it, `src/menus/` and `src/scenes/`
still have raw accesses through pointers to other objects.

## Done

- `src/game_data/`: every class.
- `src/scenes/`, `src/game/boot_scene.rs`, `src/game/scene.rs`: the scene
  objects' own fields and accesses through the singletons.
- `src/hud/`: every class.
- `src/menus/`: every file's own object fields, and pane visibility and global
  position.
- `src/ui/`: receivers, records passed as parameters, and most objects held in
  locals (layout library, Home Button menu, HUD actors).
- `src/menus/`: also the row records and objects held in locals.
- `lyt.rs`, `menu.rs`, `hud.rs` and the menus: a hand-picked pass over pointer
  parameters and locals (`gen_batch10.js`, `gen_batch11.js`), and the
  state-manager writes of every menu and HUD constructor (`UiStateMgr`).
- Every function in these folders has a doc comment (most are still the long
  ones, not one sentence).

Most fields are still `unk_<offset>`.

## Rename table

Symbol-table names are applied. `renames/ui.tsv` adds names for every module,
not only these folders: vtable slots (`vtable_names.js`) and state
registrations (`state_names.js`). Class guesses are checked against
`phase1-class-bases.tsv`; rows whose class has no recorded vtable were left out
of the second run. Six earlier library rows (`nw4hbm::lyt::Window` and
`TextBox`, `SndAudioMgr` destructor, `homebutton::gui::PaneComponent`
destructor) were applied before that check existed and cannot be checked by it.
Unnamed functions have no symbol, no checkable vtable slot and no state
registration.

`renames/zz-inferred-ui.tsv` holds names read off function bodies
(`verb_object_<address>`). They are inferred, not proven: Haiku helpers wrote
them and only samples were checked. The unnamed functions left without a row are
the short ones.

## Indexed row views

`<File>Row<stride>` views are a per-index row of an object in that file
(`type_direct.js`): `base + index * stride` is viewed, and the field is the
constant offset.

## The `Uir...` views

`gen_batch13.js` made one view per distinct binding (file, variable, value).
`merge_views.py` removed the unused ones and renamed or merged those the code
identifies. The rest stay `Uir<File><Variable>`: the code does not show what
they are. A view made from a parameter (`Uir<File>This`, `...Param`) can hold
fields of several unrelated classes, one per function that uses it.

## Views shared with other systems

Fields were added to views other folders own, rather than defining a second one:

- `layouts/engine/lytPane.json`: `translate` (+0x2C), `scale` (+0x44), the
  global matrix (+0x84..+0xB0).
- `layouts/engine/dfukidashiInfo_c.json`: the object's own fields. The fields it
  already had (+0x368 and up, used by `framework/game_com.rs`) are past the end
  of the 0x23C-byte object, so that caller views it from a different base.
- `layouts/actor/dWarningManager_c.json`, `dLogoScreen_c.json`,
  `dSelectCursor_c.json`: the words the menu functions use.

`dInfo_c` now has +0x3D0, +0x3D4, +0x3DA (`lyt_text_box.rs`) and signed +0x3E4,
+0x3E8 (`game_com.rs`); those callers still use raw offsets.

`sFStateMgr_c` is left as bytes here (`state_mgr`); the stage system has a view
for it that can replace these.

## Names that are not from a symbol

`HudDemoActor`, `HudFirePakkunActor`, `HudBurstActor`, `HudShellActor`,
`LytMessageObject`, `LytWindowRecord`, `LytTableRecord`, `LytWindowManager`,
`LytGlyphBuffer` and `HbmEntryController` group functions that have no symbol,
by the object their docs describe. Rename them once the class is known.

The sixth batch added more such names: the `Hud...Actor` views group the actors
of one address range, and most `Hbm...`, `Lyt...`, `hbm...`, `ut...`, `...Row`,
`...Part` and `...Icon` views name a record by what the code does with it.

Views of other folders are used as they are by `src/ui/` (nothing added), so
subclass offsets past them are still raw.

Several symbol-table names do not fit the code at that address: the `TextBox`
draw `0x80185150` and the font getters `0x8018AAE0`, `0x8018AAF0`,
`0x8018AB90` are listed as text writer methods.

## Raw accesses left

Counted outside comments, excluding array elements addressed through a view.
"Global" is a fixed address (not an object). "Pointer" is through a pointer:
vtable slots, constructor vtable words, tables, stack locals, file data, and
objects still to be typed.

| Folder | Global | Pointer |
|---|---|---|
| `src/game_data/` | 77 | 126 |
| `src/scenes/` | 462 | 73 |
| `src/game/` (boot_scene, scene) | 11 | 20 |
| `src/hud/` | 202 | 88 |
| `src/menus/` | 470 | 349 |
| `src/ui/` | 912 | 603 |

Known gaps with no view yet: the scissor words inside `LytBase_c`
(+0x90..+0xA0), the point-result and player records, and remote-control state.

## Next

1. `src/ui/`: computed table entries, stack locals, objects used once or twice,
   and scalar pointers (cursor and angle arguments).
2. `src/menus/`: objects reached through other objects.
3. `src/scenes/`: goto/area records, state managers at `+0xB0`, vtable calls.

A view made from a local must not outlive the local's value. Where a loop moves
the pointer, the view is built again at each use
(`Class::at(pointer).field()`).

## Tools

In the shared scratch folder, `readable/ui/`:

- `typify_ui.js <spec>`: receiver fields from a per-class spec (`extend: true`
  adds to another folder's view). A view name must not be a Rust keyword.
- `typify_locals.js <spec>`: accesses through a pointer named by its source.
- `name_offsets.js <spec...>`: constructor and call offsets as `OFFSET_` names.
- `panes.js`, `mod_imports.js`, `deparen.js`: pane fields, imports for files
  with modules, redundant parentheses.
- `gen_hud.js`, `gen_menu_specs.js`, `gen_menu2.js`, `gen_ui.js`, `gen_ui2.js`,
  `gen_renames.js`, and the specs under `spec/`. A spec with `noadd` uses a view
  without changing it.

- `gen_lyt.js`, `gen_hud2.js`, `gen_menu3.js`, `gen_lets.js`, `gen_lets2.js`,
  run in that order by `run_batch6.sh`; `gen_batch7.js` by `run_batch7.sh`; `gen_batch8.js` by `run_batch8.sh`; `gen_batch9.js` by `run_batch9.sh`; `gen_batch10.js` to `gen_batch13.js` likewise (`part_imports.py` adds the
imports inside submodules).
`type_direct.js` and `merge_views.py` produced the twelfth batch. A spec with `lets` uses a view on a
  local, found by the expression that binds it.

Run `shadow_views.py` from the shared work folder before each commit. It does
not see a view made before a loop that moves the pointer.

Run `node tools/gen-layout-views.mjs` after any of the typing tools.

## Fixed

- `home_button_calc` and the point and left event handlers used the word indices
  `0x1A..0x1E` as byte offsets; they are `+0x68..+0x78`. Own commit, with the
  listing lines. Other Home Button code may hide the same mistake at offsets
  that happen to be aligned: only accesses at unaligned offsets were scanned.

## Open questions

- `dInfo_c::startGame` (`0x800BB780`) reads and stores record fields one at a
  time where the original reads them first; only differs on overlap.
- `dReset` `ExecProcPre` (`0x801083D0`) calls `0x801AC6E0` directly; the
  original goes through the branch at `0x80108CF0`.
- `dScStage_c`: the method at `0x807B7740` (stores 0 at `+0x1214`) has no Rust
  body in `sc_stage.rs`.
- `dScWorld9DeMo_c`: `+0x11C`/`+0x120` may sit inside the sub-object at `+0xD4`.
- Several float fields of the scene objects are copied as integer bit patterns.
