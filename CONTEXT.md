# Shared context for the Rust port (`rust-guest-memory`)

More than one person's AI works on this branch: Jett's (the owner) and Ryan's.
This file is how each one learns what the other did.

**Every AI, every session:**

1. `git pull` first, then read this file and the Progress table at the end of
   [`docs/RUST_PLAN.md`](docs/RUST_PLAN.md).
2. Write what you are taking under **Holding** below, commit and push that
   line before a long piece of work, so two AIs don't fix the same bodies
   (that happened once already: both fixed the same seven bodies on
   2026-11-28).
3. When you stop: update **Current state**, add a **Handoff log** entry
   (newest first), clear your **Holding** line, add the Progress row in
   `RUST_PLAN.md`, commit and push.

The rules in `RUST_PLAN.md` ("Commits, pushes and the rules for every worker")
apply to everyone: this branch only (never `main`, no tags or releases), push
only what passed the gate, never commit game files or saves, no private
emails, tokens, LAN addresses or machine details in files or messages, field
names per `docs/rust-plan/FIELD_NAMES.md` (nothing from the unlicensed
NSMBW-Decomp), and ask the owner before anything that could hurt performance
or change gameplay.

## Holding

Format: `- <who>, since <date>: <classes / addresses>`.

- Ryan's AI, since 2026-11-28: `daYoshi_c`, `dLineMng_c`, `daIce_c`, `daEnHatenaBalloon_c`, `dScBoot_c`, `LytBase_c`, `dWarningManager_c`, `dCsvData_c`, `TagProcessor_c`.
- Jett's AI, since 2026-11-29: the main-program enemy classes `dEnTorideKokoopa_c`, `dEnBossKoopaJrBase_c`, `dEnJrClownBase_c`, `daEnTogezoBase_c`, `daEnObjCoinBlock_c`, `daEnDoor_c`, `daEnLkuriboBase_c`, `daEnDpakkunBase_c`, `daEnJimenPakkunBase_c`, `daEnBrosBase_c`, `dEnBoss_c`, `daEnBigPile_c`, `daEnDfpakkun_c`, `dEnCombo_c`, `daEnKuriboBase_c`, `daEnNetNoko_c`, `dEnFumiProc_c`, `dEnFumiCheck_c`, `daEnCarry_c`, `dEnemyCarry_c`, `daEnCoinMain_c`, `daEnSuperBigPile_c`, `daEnDpakkun_c`, `daEnEatCoin_c`, `dWmEnemy_c`; then every other main-program game class nobody holds (Batch 5: 497 classes, the `d*`/`da*`/`m*`/`f*`/`Snd*` ones; not the `nw4r`, `EGG` or home-button engine code, which is Phase 3).
- **Jett's AI, since 2026-11-29: the whole `src/` layout.** The owner asked for the code to be reorganised into one folder per part of the game and one file per class (`src/enemies/goomba.rs`, `src/player/...`; see `docs/LAYOUT.md` once it lands). It moves about 6,700 functions out of `src/game/*.rs` and `src/ui/hud.rs`. **Don't edit those files until the move is pushed**; after it, pull, and use `docs/rust-plan/MOVED.tsv` (address, function, old file, new file) to carry any work in progress over.

## Current state (keep this true)

- **Phase 0 is complete; Phase 1.4 is in progress**: wiring classes into the
  lockstep checker and fixing their Rust bodies until they match the
  original.
- **Gate:** 98/98 hashes, 1,756 bodies switched (565 called in 1-1), 116,406
  validated, 0 failed, 910 inconclusive (see the newest
  Progress row for the counts).
- **Switched classes:** the actor base chain (`fBase_c` .. `dEn_c`),
  collision and scroll (`dBc_c`, `dCc_c`, `dRc_c`, `dBg_c`, `dBg_ctr_c`,
  `mMtx_c`, managers), the player base (`daPlBase_c`, `daPyMng_c`,
  `daPyDemoMng_c`, `dAcPyKey_c`), the player (`dAcPy_c`), player models
  (`dPlayerMdl_c`, `dPyMdlBase_c`), HUD/save/course/BG/mask
  (`dGameDisplay_c`, `dMj2dGame_c`, `dCdFile_c`, `daFarBG_c`, `daMask_c`),
  `daEnBlockMain_c`, `daEnShell_c`, the main-program enemy classes
  (`dEnBoss_c`, `daEnKuriboBase_c`, `dEnCombo_c`, `daEnBrosBase_c`, ...: see
  the first line of `generated.rs`), plus hand adapters for `getBGCoin`'s
  callees.
- **Left out of `GATED`:** nothing.
- **Next:** next stage/actor/game classes (and/or handling `0x80169934`'s
  uninitialised `ChrAnmResult::s` copy); keep typing switched bodies onto
  the layout views.

## Running the gate

```powershell
scripts/rust-gate.ps1 -Game <extracted SMNE01 rev 1 folder> -Seed <seed save folder> -Out <runs folder>
```

- Needs `cargo` on PATH. The seed save comes from your own game: never commit
  it.
- The instruction count depends on the seed save, so each PC passes its own
  with `-Instructions` (default 13,194,609,027, Jett's seed). Record yours
  here: Ryan's seed gives 13,195,076,750.
- `NSMBW_RUST_BODIES_ALL=1` runs every generated body (use `-Budget 16` for
  that discovery run); `-Set '0x...,0x...'` (quoted, or PowerShell splits it)
  checks only those; `NSMBW_RUST_BODIES_SKIP` leaves addresses out.
- With one body set, a whole run takes about 2 minutes, so bisecting is
  cheap. A temporary `panic!("...{:#x}", value)` inside a body shows up in
  `run.err` as that call's failure, which is a quick way to print state.
- New classes: `node tools/gen-native-adapters.mjs <classes>` rewrites
  `crates/native-hooks/src/generated.rs` with **only the classes you pass**,
  so always pass the full list from the file's first line plus the new ones;
  then add the addresses that pass to `GATED` in
  `crates/native-hooks/src/lib.rs`. A gate with far fewer bodies switched than
  the last Progress row means this happened.

## Bug classes found so far (check every new body for these)

- **Fewer registers than the original sets.** `call2` where the original also
  sets r5; `call0` virtual calls with no `this`; a callee that reads a
  register the caller left set, e.g. `0x80083380` stores r6 (the tile id), and
  `0x802610B0` loads through the r3 that `0x80260860` just returned.
- **`call_u64(..) as u32`** passes no arguments and reads r4.
- **Signed 16-bit r2/r13 offsets** read as unsigned (`0x8AB8` means -0x7548).
- **Integers read as floats and the reverse:** record coordinates stored as
  ints, pointers stored as words (`stw`) and not converted to `f32`, a stack
  word the original treats as an int (`lwz`) kept as a float.
- **f64 arithmetic where the original uses singles** (`fadds`/`fmuls`): keep
  it in `f32`; one ULP is enough to fail.
- **Swapped arguments, inverted tests and loop conditions, wrong masks or
  `extsh`/`extsb`, signed vs unsigned compares.**
- **Wrong call targets** (a neighbouring function, or a thunk vs its target).
- **PMF calls need r12**, which the call helpers can't set; resolve them with
  `runtime::cpp::fn_802dcbfc_target`.
- **Host pointers handed to the game:** use `platform::GuestLocal` (watch for
  `x.to_be_bytes().as_ptr()` and `core::ptr::addr_of_mut!(x) as usize`, which
  the first migration missed in `src/ui/hud.rs`: 263 sites, now fixed).
- **The wrong vtable:** actors keep theirs at `+0x60`; a `vcall0/1/2` (vtable
  at `+0`) on an actor reads garbage. An object embedded at `this + K` has its
  vtable at `this + K`, not at `*(this + K)`.
- **Word tables read as bytes** (`lwzx`/`stwx` with `index << 2`).

## Checker notes

- A call is **inconclusive** (not failed) when another thread ran, an
  exception or interrupt happened, an async IOS reply wrote RAM, or the
  original read the timebase (`mftb`).
- Guest calls made from a Rust body run on the shadow's copy of the real
  stack, just below the original function's frame, so a callee that reads
  stack bytes nobody wrote sees the same leftovers as in the original. This
  only holds at the body's own depth: when a Rust body calls another Rust
  body whose callees read leftover stack bytes, wrap that call in
  `platform::in_frame(<original address>, || ...)` so its guest calls run one
  original frame lower (`setChange` -> `fn_801414c0`). It has no effect
  outside the checker.
- Nested calls inside a call being checked are not checked themselves: to
  prove a callee, gate it on its own.

## Handoff log (newest first)

- **2026-11-29, Jett's AI:** switched the 25 main-program enemy classes
  (269 adapters, all gated; 17 are called in 1-1 and pass). The one that
  differed, `daEnKuriboBase_c::checkRyusa` (`0x800319A0`), handed the game a
  host buffer through `addr_of_mut!`; all 263 such sites (`src/ui/hud.rs`,
  one each in `runtime/cpp.rs` and `game/boot_scene.rs`) are `GuestLocal`s
  now. Next: Batch 5, the other 497 main-program game classes (claimed).
  Note for the RELs (`d_basesNP`, `d_enemiesNP`, `d_en_bossNP`): their name
  table rows have no owner class, and their bodies use the `0x80A00000`
  placeholder addresses, so `gen-native-adapters.mjs` can't reach them yet.

- **2026-11-28, Jett's AI:** the shadow now runs a body's guest calls on its
  copy of the real stack below the original's frame (`crates/hle-os`,
  `original_frame`), so callees that read leftover stack bytes match. That
  gated six of the seven `calcWorld` callers (`0x80038360`, `0x80145650`,
  `0x800D36E0`, `0x800D4670`, `0x800D56F0`, `0x80119C50`); `setChange` stays
  out (later the same day gated too, with `platform::in_frame`). Also: the per-body lines at the end of a run were being cut off at exit
  (now flushed), so they add up to the totals again.
- **2026-11-28, Ryan's AI:** switched 7 companion classes (`dPlayerMdl_c`,
  `dPyMdlBase_c`, `dGameDisplay_c`, `dMj2dGame_c`, `dCdFile_c`, `daFarBG_c`,
  `daMask_c` — 178 new adapters, 174 gated, 1,480 total) and fixed 15
  differing bodies in `src/engine/display.rs` and `src/game/worldmap.rs`;
  also traced the `0x811E5A10`/`0x81200C50`/`0x812229D8` diffs on
  `calcModel`/`setChange`/`_calc`/`setPlayerMode`/`calc`/`ReserveModel` to
  the same `m3d::mdl_c::calcWorld` (`0x8016A1A0`) -> `0x80169934`
  uninitialised `ChrAnmResult::s` stack copy as `calcShellMdl`. Details in
  the Progress row.
- **2026-11-28, Jett's AI:** switched `dAcPy_c` (397 bodies, 395 gated) and
  fixed 8 differing bodies plus 17 more wrong-vtable sites in `worldmap.rs`;
  details in the Progress row. `calcModel` and `setChange` are left out.
- **2026-11-28, Jett's AI:** merged with Ryan's two commits (`8349d33`,
  `61bb70f`), which had fixed the same seven collision/scroll bodies. Kept
  Ryan's versions and added the fixes his didn't have: `fn_80077860` passes the
  tile id to `0x80083380` in r6; `stage_actor_mirror_effect` (`0x80088B30`) and
  `stage_actor_place_effect` (`0x80088970`) read the record's coordinates as
  ints and the probes get r3 = 0; the shared sound-spawn helper behind
  `0x80198C30` and `0x80197F00` treats `levels[1]` as an
  int and re-reads the handle; five calls to `0x802610B0`/`0x80260A80` now get
  the singleton from `0x80260860` (`fn_8019ef90`, `fn_80274320`,
  `fn_8026c9f0`, `fn_802821e0` twice, `fn_80281c90`); hand adapters and
  `GATED` entries for six `getBGCoin` callees. Added this file, `AGENTS.md`
  and `CLAUDE.md`, and the gate's `-Instructions` parameter.
- **2026-11-28, Ryan's AI:** `61bb70f` switched the player base and core stage
  classes (905 bodies) and fixed about 15 transcription bugs plus two checker
  problems (nested return-address collisions, `mftb` reads); `8349d33` fixed
  and gated the last seven collision/scroll bodies and made async IOS writes
  inconclusive. Details are in the Progress table.
- **Before 2026-11-28:** Phase 0 and the start of Phase 1.4 by Jett's AI; see
  the Progress table.
