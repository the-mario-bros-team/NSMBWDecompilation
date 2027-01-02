# Shared context for the Rust port (`rust-guest-memory`)

More than one person's AI works on this branch: Jett's (the owner) and Ryan's.
This file is how each one learns what the other did.

**Every AI, every session:**

1. `git pull` first, then read this file and the Progress table at the end of
   [`docs/RUST_PLAN.md`](docs/RUST_PLAN.md). To find code, start at
   [`MAP.md`](MAP.md) (every class file) and [`docs/LAYOUT.md`](docs/LAYOUT.md)
   (the folders and how the layout works).
2. Write what you are taking under **Holding** below, commit and push that
   line before a long piece of work, so two AIs don't fix the same bodies
   (that happened once already: both fixed the same seven bodies on
   2026-11-28).
3. When you stop: update **Current state**, add a **Handoff log** entry
   (newest first), clear your **Holding** line, add the Progress row in
   `RUST_PLAN.md`, commit and push.
4. Every other active day of work, also refresh the `## Progress` ASCII bars,
   ETA, and AI/owner percentages at the top of `README.md`.

The rules in `RUST_PLAN.md` ("Commits, pushes and the rules for every worker")
apply to everyone: this branch only (never `main`, no tags or releases), push
only what passed the gate, never commit game files or saves, no private
emails, tokens, LAN addresses or machine details in files or messages, field
names per `docs/rust-plan/FIELD_NAMES.md` (nothing from the unlicensed
NSMBW-Decomp), and ask the owner before anything that could hurt performance
or change gameplay.

## Holding

Format: `- <who>, since <date>: <classes / addresses>`. A claim names files, classes or addresses;
whatever no line names is free. If pushing your claim line is rejected, pull and read this list again
before you start: someone may have taken the same thing.

The readable-Rust round of 2026-12-22 and 23 (game code and SDK libraries) is finished and its
claims are released. Still held:

- Claude (TRI-BEAST), since 2026-12-22: Phase 2's sweeps (every course, scenes A and B) and the fixes they prove: `scripts/rust-sweep.ps1`, `scripts/scenes/a.txt` and `b.txt`, `crates/native-hooks`.
- Claude (TRI-BEAST), since 2026-12-23: playing the courses from their Super Guide recordings
  (`--course <w>-<l>:guide`, `crates/frontend`) and fixing what those runs prove.
- Antigravity (TRI-BEAST, WitherBlitz), since 2026-12-25: direct-mode nested Rust bodies on branch
  `rust-nested-bodies` (`docs/NESTED_BODIES.md`, `crates/hle-os`, `crates/native-hooks` direct-mode /
  `WRONG_RETURN`, nesting crash root causes, the 87 DOL wrong-return bodies, non-float FPU-off dispatch,
  and remaining speed hotspots). Coordinated with mothy on sshhub project `nsmbw-decomp` (thread
  `#b432bdf9`; the 38 REL wrong-return bodies `0x807998F0..0x80AC2CD0` are taken by Codex on `desktop`).
- Codex (desktop), since 2026-12-26: `src/ui/lyt.rs` raw-pointer bodies at `0x80182060`, `0x80182080`,
  `0x801820A0`, `0x8018A4B0`, `0x8018A540`, `0x8018A590`, `0x8018A6C0`, `0x8018A6E0`, `0x8018AA80`;
  `src/runtime/cpp.rs` `0x802D32A0`; and `src/bosses/wendy_tower.rs` `0x80C4B870`. Does not include
  `crates/native-hooks`. REL ownership candidates were reviewed; the remaining 29 have no unambiguous
  class evidence (24 shared module-head templates and five ambiguous functions), so they remain unassigned.
- Claude (mothy), since 2026-12-23: offline Phase 4 native readers: `crates/game-files` (course, tileset, message and other game files, sound archive, fonts), `crates/gx/src/brres/` (skinning and all animation kinds), and `scripts/scenes/d.txt` and `e.txt`. Also since 2026-12-24: writing the state functions that have no body yet, and checking names and doc comments of `src/` against the listings.
  From 2026-12-26 also: listing checks of the open `audit-leftovers.md` items and of bodies no run can
  reach (not the nested or wrong-return bodies), and version 10 `.brlyt`/`.brlan` in `gx::host_rlyt`.

- Free-AI worker (FreeLLMAPI + Aider on Jett's PC, branch `free-ai`), since 2026-12-19: only the rows in `docs/free-ai/queue.tsv` (today: readability-only passes over the untabled `src/subsystems/` bodies), one function per commit, each checked by a `-Set` lockstep run; reaches `rust-guest-memory` only by a merge after a full gate. How it works: `docs/free-ai/PLAN.md`. If you claim `src/subsystems/`, the worker drops those rows on its next run.
- Ryan's AI, since 2026-12-19: Phase 2 Scenes C lockstep sweep (`scripts/scenes/c.txt`: `mp-free`, `mp-coin`, `wm-2..wm-9` press scripts and any unheld failures found) and `README.md` progress refresh.

Released 2026-12-22 on the owner's instruction to reassign what is left (untouched since their last
commit; take them back by writing a line here): Codex (Phase 3, Phase 4 readers; 12-06), Jett's AI
(player, actor base, class layouts; 12-13), Claude Beam Contributor (listing audits; 12-06) and
DeepSeek V4.1 (listing audits; 12-04). The listing audit they held is complete (6,816 of 6,816).

## Free to take

Nobody holds these. Add a Holding line for what you take and push it first.

- **Phase 3 routing**, one layer per claim: turn the native route on for real callers and prove parity.
  Math and memory, OS, graphics, sound, storage (the table in `docs/rust-plan/phases-left.md`).
- **Phase 4 readers:** skinned and animated BRRES, and the resource types with no native reader.
- **Phase 2 scene lists** that don't exist yet, as new files in `scripts/scenes/`: the other four
  power-ups, four players, and the pause, map menu, save prompt, game over, settings and staff roll
  screens.
- 23 register-level `main.dol` routines and 5 labels inside other functions have no body of their own
  (they may not need one).

## Current state (keep this true)

- **Phase 2 coverage tools (2026-12-27)** — `NSMBW_RUST_BODIES_SKIP_FILE` reads live
  hexadecimal PCs once at hook installation (UTF-8, comma or newline separated).
  REL entries are checked after relocation, including on checkpoint load. Use a list
  from the same layout. Inline `NSMBW_RUST_BODIES_SKIP` still uses REL placeholders.
  Leave both unset for a full gate.

- **Desktop unhooked signatures (2026-12-26):** in `wt-unhooked-fixes`, the ten raw-pointer function
  signatures from `src/ui/lyt.rs` and `src/runtime/cpp.rs` now use `usize` guest addresses, with local
  Rust callers updated; `0x80C4B870` now takes its unused receiver plus the list cursor, in `r3`/`r4`
  order. `crates/native-hooks` was not edited. The 29 unassigned REL entries were not given fabricated
  owners: 24 are shared head-of-module templates and five lack class evidence. `cargo check --lib -j 2`
  passed at BelowNormal priority (344 existing warnings). The fetched branch does not contain the
  `MAP.md` referenced by these instructions.
- **Per-function differential test (2026-12-24):** `scripts/rust-diff.ps1 -Game <game> -Rels <elfs>`
  compares every body with the original from seeded states, with no gameplay (`crates/diff-test`).
  `-Only <address> -Seed <n>` replays a line of the report; `-Snapshot <ram dump>` starts from real
  memory. First full run, source at f1089534: 36,302 bodies, 33,873 pass, 1,662 fail, 3 differ only
  when two pointer arguments are one object, 480 suspect, 260 untested, 24 crash or hang. 1,147 of
  the failures also fail from a 1-1 snapshot. A failure is a difference on some input, not proof that
  gameplay reaches it: check the listing. About 85 minutes with `-Jobs 1`.
- **Coverage (2026-12-23):** the name table is not every function. 579 `main.dol` functions it
  never listed now have bodies (`src/subsystems/fill_*.rs`, 1-1 gate passed with them, 23,620
  native bodies); the only `main.dol` addresses left without one are register-level routines
  (exception vectors, context and register-save helpers, two start-up tables). The REL functions
  reached only through tables or tail calls now have bodies too: 12,582 of them, 11,985 translated
  from the listings by script (`src/rel_fill/`) and 597 written by hand (`src/rel_hand/`). The 1-1
  gate passes with them, but it only runs 545 of them (490 with a validated call). The translated
  ones were also checked by their script against an instruction interpreter on random memory; the
  hand-written ones have since been read against their listings.
- **Readable Rust (2026-12-23):** no function in `src/` is named only by its address, and every
  name-table address has a body. 24,972 functions were named: 14,546 from evidence (symbols,
  vtables, state tables) and 10,426 read from their bodies. The second kind are listed in
  `docs/rust-plan/renames/zz-inferred*.tsv`; audits found first drafts wrong 2 to 36% of the
  time, the bad ones found were replaced, and the rest are not proof: check the body before
  relying on such a name. About 2,200 raw `pointer + offset` accesses remain (from 81,215):
  virtual-table reads whose class nothing proves, hardware registers, wire bytes, stack frames,
  and indexed accesses whose index is not proven non-negative. Proven slots are named in
  `src/game/vslot.rs`. Many new layout views are one-function labels with `unk_` fields, not
  real types. The 147-course sweep is running; its first courses found real bugs (fixed, the
  1-1 gate passes, not yet confirmed on those courses).
- **Phase 3 is at an estimated 90% implementation.** The offline
  save, audio, GX, and SDK integration gates are verified. Codex holds
  the engine-layer scope. Live E1 routing and gameplay parity depend on
  the Phase 2 switched-playthrough baseline.
- **Phase 4 is at an estimated 15% implementation.** Native U8, BRRES,
  BRLYT, and BRSTM readers have passed offline checks. Migrating live
  subsystems off guest memory depends on verifying their Rust callers.
- **Phase 1.5 untabled corpus (unheld):** All 1,601 entries across the three
  candidate lists are accounted for (1,427 Rust bodies, 173 interior returns,
  and one label covered by its enclosing body). The `main.dol` data sweep
  reports zero start-like targets without a body. The checkpoint at `85f1e21`
  adds 1,155 untabled Rust function addresses since `494eba2`. Native hook
  wiring and runtime lockstep are done (2026-12-10): 2,569 untabled bodies are in `GATED`
  (adapters in `crates/native-hooks/src/generated_untabled.rs`, made by
  `tools/gen-native-adapters.mjs untabled:src/subsystems out:...`); only 4 are left out
  (2 registered but never called in 1-1, 1 checker-limit in EXCLUDED, 1 never-returns),
  with reasons in `docs/rust-plan/phase15-left-out.tsv`. Semantic promotion/typing remains.
- **Phase 0 is complete.**
- **Phase 1.4 listing audit complete:** The unheld and held folders account for
  6,816 of 6,816 bodies in the current inventory. All 41 previously unresolved
  ledger rows are settled. Four bodies from the original 6,820-body inventory
  were promoted to high confidence and retain their verdicts.
- **Latest seeded 1-1 gate (2026-12-10, Phase 1.5 untabled bodies switched in):** 98/98 RAM
  hashes, 13,216,297,630 instructions, 22,661 bodies switched, 394,335 validated, 0 failed,
  13,605 inconclusive. 2,569 untabled `src/subsystems/` bodies are gated (4 left out, see
  `docs/rust-plan/phase15-left-out.tsv`). Before that, 5,053 of the 5,493 main-program bodies that had adapters but were not
  gated are now in `GATED`; the 205 still documented in
  `docs/rust-plan/main-bodies-left-out.tsv` (142 system + 11 leaf-pure bodies uncalled in
  1-1, 2 pending set-gate, 47 checker-limit EXCLUDED, 3 registered-inconclusive).
  Earlier result:
  [audit and replay results](docs/rust-plan/audit-final.md).
- **Merged full-set gate (2026-12-18):** tabled bodies register by default except the 64
  documented `EXCLUDED` in `crates/native-hooks/src/lib.rs`; with the untabled set the gate
  passes at 23,042 switched, 28,248 validated at budget 8, 0 failed, 1,379 inconclusive
  (CM002 pending-abandon un-wedged the checker: +592 bodies now begun, +2,305 validated
  vs the 2026-12-13 run; DA MSR_FP shadow bit then re-enabled the HID chain; lanes
  DE/DD/DC/DG/DK/DN mailbox/DC/allocator body fixes registered 36 more, the EXI trio
  + 801B3E20 joined EXCLUDED as EXI-MMIO checker limits).
- **The player's platforming code is all switched in** (2026-12-01): every
  `dAcPy_c`/`daPlBase_c` function in RootCubed's symbols has a gated Rust body,
  and so has every `dBaseActor_c` one (the last three, `postDelete`,
  `postDraw` and `GetProfNameActorNum`, on 2026-12-01). Bodies written before
  but never ledgered had no name-table row,
  so the generator skipped them: if a class looks short, compare it with the
  symbol map (`nsmbw_e1_symbols.tsv`), not with the name table.
- **Switched classes:** the actor base chain (`fBase_c` .. `dEn_c`),
  collision and scroll (`dBc_c`, `dCc_c`, `dRc_c`, `dBg_c`, `dBg_ctr_c`,
  `mMtx_c`, managers), the player base (`daPlBase_c`, `daPyMng_c`,
  `daPyDemoMng_c`, `dAcPyKey_c`), the player (`dAcPy_c`), player models
  (`dPlayerMdl_c`, `dPyMdlBase_c`), HUD/save/course/BG/mask
  (`dGameDisplay_c`, `dMj2dGame_c`, `dCdFile_c`, `daFarBG_c`, `daMask_c`),
  `daEnBlockMain_c`, `daEnShell_c`, `daYoshi_c`, `dLineMng_c`, `daIce_c`,
  `daEnHatenaBalloon_c`, `dScBoot_c`, `LytBase_c`, `dWarningManager_c`,
  `dCsvData_c`, `TagProcessor_c`, the main-program enemy classes
  (`dEnBoss_c`, `daEnKuriboBase_c`, `dEnCombo_c`, `daEnBrosBase_c`, ...: see
  the first line of `generated.rs`), Batch 5 (every other main-program game
  class: managers, scenes, menus, models, effects, `m2d`/`m3d`, sound
  managers), hand adapters for `getBGCoin`'s callees, REL Batch 1
  (`module:d_profileNP` [36], `module:d_en_bossNP` [768], `module:d_enemiesNP`
  [3,555]), plus REL Batch 2 (`module:d_basesNP` [5,613] — all 4 REL modules,
  9,972 REL bodies total).
- **Left out of `GATED`:**
  - `dMain::main01` (`0x800C9F60`, the main loop) and
    `mDvd_param_c::waitForKick` (`0x8016B5A0`, sleeps until kicked): their
    calls never return, which stops all later checks (see Checker notes).
- **Next:** all 4 REL modules (9,972 REL bodies) are switched (the 31
  adapters skipped by signature were done in `e002da6`). Keep typing switched
  bodies onto the layout views and widening Phase 2's course coverage. Known bugs not fixed yet, free for anyone (claim first):
  - REL owners: `tools/rel-owners.py` places 7,620 of 7,649 ownerless REL
    functions: 29 are still unowned (`docs/LAYOUT.md`, "Still to do").
    The 15 player-owned functions have now
    moved out of `bases.rs` (`da2DPlayer_c` -> `src/player/n2_d_player.rs`,
    `daYoshiEgg_c` -> `src/player/yoshi/yoshi_egg.rs`, `daYoshiFire_c` -> new
    `src/player/yoshi/yoshi_fire.rs`). Rules landed 2026-12-13:
    `profile-vtable` (ctor's own vtable + pure vote + alloc size; LOO 15/1
    under the guard, the one disagreement being EN_KARON itself, since
    relabeled external `daEnKanon_c`) naming WM_TEST/AC_BG_WATER, `sinits-string`
    (168/0), `data-pure` (whole-body data refs shared only with one
    known class, intersected with piece evidence, sole-caller veto; 29/0),
    the per-__sinit `sinit-vtable` extension that placed the 17 Wendy
    template functions, and `sole-caller` (every BL caller already owned by
    one class in the piece evidence; strict snapshot form, 212/0 under
    canonical-start attribution) placing the 4 BIGKARON helpers and 6
    others. `head-gap` (singleton-evidence piece heads before the first
    pre-__sinit anchor, or dual-named pieces with no anchor; 101/0) placed
    the last 8 such functions, and the lane Q/W/AA/AB/AC/AD stack
    (`span-pmf`, `handler-slot`, `ci-elim`, `ci-ctor`, `descriptor-ref`,
    `vt-slot-aug`, any-position `sinit-vtable`, `sinit-stub`) fixed the
    mixed-piece wrong owners and placed the last chain-break rows.
    An external source then named most of the rest: the mkwcat/nsmbw-project
    reconstruction (ci deltas unanimous over 642 named controls) verifies
    81 unnamed profiles ci-exactly (`ext-profile`), WORLD_CAMERA by TU
    containment (`dWCamera_c`), and the TU5 segment (`dWmPyCamBase_c`,
    `ext-tu5`), with an `ext-head` tier placing anchorless heads of
    ext-named pieces. Terminal state: the 29 unowned are the deliberately
    ownerless 24 head-of-module CRT glue functions (6 profile, 5 bases,
    7 enemies, 6 boss; lanes G/Z) and 5 bases-mixed functions (lanes
    P/T/Y): the Lift twin-vtable pair `0x806cd6e0`/`0x806cd720`, where
    both classInits store the same shared vtable head so membership
    cannot separate `daLiftObjbgHMove_c` from `daLiftObjbgHMoveBig_c`,
    and the WmMap trio `0x80772280`/`0x80772300`/`0x80772370`, in no
    vtable/PMF/StateID signal at all. The other 48 functions left at 77
    are now owned: 45 under user-authorized invented names (2026-12-14,
    `invented-*` rows, no source evidence - TU3 demo
    `dWmKameckDemoCamera_c` x10, TU4 `dWmPyCam0_c`/`1_c`/`2_c`/`3_c`/`5_c`
    x19, CAMERA `dCamera_c` x8, MD_CAMERA `dMdCamera_c` x8) and 3
    source-named as `dWmCameraMove_c` (`ext-tu`, lane BZ), not invented.
    See `docs/LAYOUT.md` "Still to do".
  - Coverage: `scripts/rust-sweep.ps1 -Scenes <file>` runs scene lists
    (`scripts/scenes/`: `check.txt`, `a.txt`, `b.txt` ran on 2026-12-01;
    `c.txt` has untested multiplayer and world-map press scripts) and
    `NSMBW_POWER_UP=0..7` gives player 1 a power-up. `--course w-l:area:entrance`
    counts areas from 0. Scenes A+B called 1,227 bodies the 147-course sweep
    never reached (4,805 checked in all, of 15,039 gated). Their failures are
    listed in `docs/rust-plan/audit-leftovers.md` (run on `38acf57`, before the
    last fixes: rerun them).
  - Everything found but not fixed, held files first, is in
    `docs/rust-plan/audit-leftovers.md` (course- and scene-sweep failures in
    `src/player/` and `src/actors/base/`, stack slots and argument registers
    in held files, unfixed bugs outside them, and what was only partly
    reviewed). Nothing there is claimed.
  - `MAP.md` (named in step 1 above) is not in the repo.
  - `dBaseActor_c::construct` (`0x8006CA80`, `0x8006CBA0`, base-chain holder's
    files) differs on courses past 1-1: the stack address it leaves in
    `0x80429D98` is 0x20 off (a callee one frame too high: `platform::in_frame`).
  - The player's own fields (`daPlBase_c` `0x394..0x14D8`, `dAcPy_c`
    `0x14D8..0x2D08`) have layouts and views; what remains is converting the
    ~281 raw `>=0x394` accesses left in the core player files (mixed-width,
    array and other-object sites the typing tool leaves raw) and naming
    `unk_*` fields as bodies get typed. Classes under an intermediate base
    with no proven size of its own (`daEnKuriboBase_c`, `daEnShell_c`,
    `dEnBoss_c`, ...) are still unlaid.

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
- Free functions (OS/SDK code with no class): add `addr:<hex>` to the
  generator's arguments (the KPAD reads are `addr:801ed3a0 addr:801ed3b0
  addr:801ed3c0`).
- `node tools/disasm-ppc.js <main.elf> <addr>` prints `LEN` words (default
  60) and stops at the first `blr`/`bctr`/`b` unless `STOP=0`. It used to stop
  at 80 words whatever `LEN` said; long listings read before 2026-11-30 may
  have been cut short.
- New classes: `node tools/gen-native-adapters.mjs <classes>` rewrites
  `crates/native-hooks/src/generated.rs` with **only the classes you pass**,
  so always pass the full list from the file's first line plus the new ones;
  then add the addresses that pass to `GATED` in
  `crates/native-hooks/src/lib.rs`. A gate with far fewer bodies switched than
  the last Progress row means this happened.

## Bug classes found so far (check every new body for these)

- **Fewer registers than the original sets.** `call2` where the original also
  sets r5; `call0` virtual calls with no `this`; `call0` of a function whose
  own `r3` the original passes straight through (`node tools/audit-call0-r3.js
  <main.elf>` finds these: it follows the callee to see whether it reads `r3`); a callee that reads a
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
- **Virtual calls without `this`:** `call0(method)` where the original keeps
  r3 (`mPad::beginPad`/`endPad`: the manager). All 65 `call0_r`/`call0` sites in
  `src/engine/display.rs` have now been audited against `main.dol` (14 fixed,
  3 left for signature/adapter updates in `Next`).
- **The wrong vtable:** actors keep theirs at `+0x60`; a `vcall0/1/2` (vtable
  at `+0`) on an actor reads garbage. An object embedded at `this + K` has its
  vtable at `this + K`, not at `*(this + K)`.
- **Word tables read as bytes** (`lwzx`/`stwx` with `index << 2`).
- **Pointer tables read as inline arrays:** `lwzx` loads a record pointer
  (the four `dQuake_c` rumble/effect tables); constants that are separate
  SDA2 literals 8 bytes apart (`lfs` from `r2-N`, `r2-(N-8)`, ...) read as a
  4-byte-stride array.
- **Ghidra's `param_1` is sometimes `f1`:** then every integer parameter is
  shifted by one (`anmChrBlend_c::attach`, `mEf::param2mtx`), or two are
  swapped (`mdlCallback_c::ExecCallbackA`). Read the registers, not the
  export.
- **Tail calls pass every argument register through** (`r4`/`r5`/`f1`):
  the Rust must take them and forward them (`scnLeaf_c::setOption`).
- **Structs by value travel as pointers:** `nw4r::ut::Color` arguments are a
  pointer in `r3`, and a returned struct goes through a hidden pointer in
  `r3` (`dSys_c::setClearColor`/`getClearColor`).
- **Floats stored with `as u32`** (a numeric cast) where the bits were meant
  (`.to_bits()`).
- **`unsigned_to_double` is the signed idiom** (it XORs `0x80000000`): with
  the `0x4330000000000000` bias and no `xoris`, use `zero_extended_to_double`.
- **More than eight float arguments:** the rest go on the stack as singles at
  `r1+8` (`0x802BE580`); fill `r3..r10` and pass them as `GuestSlot::Word`s.
- **Host byte strings** (`b"name\0".as_ptr()`) handed to the game: use the
  game's own string address (`lis`/`addi` in the listing).
- **`fres`/paired-single reciprocals:** the emulator's `fres` is the exact
  reciprocal rounded to single; mirror the `ps_add`/`ps_mul`/`ps_nmsub`
  steps (`m3d::calcRatio_c::calc`).
- **Stack state the original leaks:** an uninitialised stack byte it passes
  on, or a stack local's address it stores in a global. Put that local at the
  original's own slot: `GuestLocal::at_frame(offset, value)` is `r1 + offset`
  of the original's frame (`at_frame_unwritten` keeps the bytes already
  there, for an object a constructor fills). Read the offsets from the
  listing (`addi rN,r1,offset`).

- **A half address left in `r3`.** A `lis` still in `r3` at a return is a leftover, not a value: the
  function returns nothing.
- **Suspected checker false alarms:** `0x80A873C0` and `0x80A86070` spill `r30`/`r31` through
  `mEf::createEffect` into bytes that reach the heap; a Rust body has no such registers to spill.
  Read against their listings with no difference found; not yet proven on the shadow.
- **A float handed straight on.** A guest call restores the registers when it returns, so a callee's
  float result is lost unless the body takes it (`guest_fn!(.., fn(..) -> f32)`) and passes it to
  the next call or returns it (`0x80102DB0` into `0x801680E0`'s virtual method).

## Checker notes

- **Writes to the GX FIFO (0xCC008000) are not compared.** A body that draws
  wrong passes the gate; review FIFO-writing bodies against their listing.
- `tools/disasm-ppc.js` decodes every opcode since 2026-12-01 (extsh/extsb,
  neg, paired singles, fsel, ...), and `mfspr`/`mtspr` SPR half-swap + `or.`/`mr.`
  dot were fixed on 2026-12-02. Before 2026-12-01 it printed `X31_<n>` / `OP_4`
  and printed `xor` as `xnor`: bodies written from its older output may read
  those instructions wrongly.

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
- **One call is checked at a time.** A body whose call never returns (a
  thread's main loop, a wait that sleeps the thread) holds the checker for the
  rest of the run, and every later body goes unchecked: the totals then show
  far fewer validations than the last Progress row. The run's totals line now
  ends `still waiting on 0x...` in that case and the gate fails; leave that
  body out of `GATED`.
- **REL bodies.** The Rust for the four RELs was written against placeholder
  addresses (`docs/REL.md`: `0x80500000` profile, `0x80600000` bases,
  `0x80A00000` enemies, `0x80C00000` bosses). Every such literal and
  constant now goes through `crate::platform::rel(..)`, which returns the live
  address from the game's module list (`platform::REL_SECTIONS`). A new
  placeholder literal must too. Real values in those ranges (`0x806E_0000`
  arena limit, colours, masks) are not placeholders: leave them. The
  generator's `module:<rel>` entries go to `REL_BODIES`, which native-hooks
  registers with `System::register_native_rel`; they switch in when the module
  links (`rust bodies: N REL bodies switched in for module M (text at ...)`).

## Handoff log (newest first)
- **2027-01-01, Claude (mothy), `mothy/staging` batches 20 to 34 (23 commits on `9b232d68`): READ AGAINST THE LISTING, BUILT AND TESTED.**
  - What was read: 928 bodies that `diff-test` passes but with a branch outcome it never saw, none of them in the 42 `src/`
    files that differ on `local/v38-verification`. 232 corrected, the rest match. Every correction names its listing address
    in a comment or in the commit.
  - 344 of them are "chain walk" twins, byte-identical code in two shapes (56 instructions, for example `0x80023A60`; 55,
    for example `0x8001D770`): five probes of `*(node+0x30)` through vtable slot `+0xC`; after each of the first four zero
    probes the node is loaded again from `+0x30`; after the fifth the fifth child goes to the tail call. 141 corrected: 34
    passed the sixth link ("one link too far"), the others kept the child in a local where the listing loads it again.
    The sixth link can not show in play: a trace of all 720 state ids the start-up code builds (172 classes) finds no
    chain longer than four links (castle Lemmy, tower Lemmy, the tower-boss base, the boss base), so the recursive
    helpers are never called. That trace was made by a helper and not re-checked; what fits it: in the 1-1 gate none of
    the 33 recursive helpers of the DOL is called, 7 of the 33 walkers are. Do not count these 34 as behaviour bugs.
  - Corrections that change behaviour (7): `0x80A9F360` and `0x80A9F210` (r5 left in the register is the callee's third
    argument), `0x80A188A0` (the same through slot `+0x130`), `0x8078CE70` (unsigned `a <= b` idiom), `0x80231AC0` and
    `0x802319B0` (signed length clamp, so the formatter's -1 is passed on), `0x8067E160` (only when all four bytes
    `+0x3ED..+0x3F0` are `0xFF`: the channel is the r7 that `0x80161460` leaves).
  - The rest are loads before or after a call in the listing's order, a count loaded in every loop round, `fctiwz` of NaN
    (`rel_fill::fctiwz`), NaN-exact compares, and `addic.` guards on a member address.
  - `cargo build --profile quick -p frontend -p diff-test` passes (13 min 41 s at one job).
  - Course sweep (`scripts/rust-sweep.ps1 -Scenes`, rev 1, budget 8, the exe of this tip, a set of 124 of the corrected
    addresses, 39 scenes: towers and castles through `--course W-L:area:entrance`, Select Players with four remotes,
    world maps): 67 of the 124 were called, 49 validated at least once, 0 failed, 18 only inconclusive; no
    `native lockstep mismatch` line in any log. One game takes 0.18 GB at most; the 39 scenes ran in about 25 minutes.
    - Validated: `0x80023980`, `0x800268D0`, `0x80027010`, `0x8002A860`, `0x8002C890`, `0x8002EC70`, `0x80030F00`,
      `0x80032F00`, `0x800353F0`, `0x8003C710`, `0x8003D8F0`, `0x80041920`, `0x800434F0`, `0x80044F10`, `0x8005B150`,
      `0x8009A9C0`, `0x8009E750`, `0x800A0EA0`, `0x800A2590`, `0x800A7170`, `0x800B04D0`, `0x8014A410`, `0x806BE160`,
      `0x80744820`, `0x807C0EB0`, `0x807C1130`, `0x80A4A440`, `0x80A4C8B0`, `0x80A4D5F0`, `0x80A50490`, `0x80A51A90`,
      `0x80A54CD0`, `0x80A555B0`, `0x80A65410`, `0x80A72F70`, `0x80A81AA0`, `0x80A83AF0`, `0x80A8A680`, `0x80A8E8E0`,
      `0x80AA1CC0`, `0x80AA5FB0`, `0x80AB7640`, `0x80AEA620`, `0x80AFECE0`, `0x80B092C0`, `0x80C2A460`, `0x80C35640`,
      `0x80C43670`, `0x80C47210`.
    - Called, every call inconclusive (number of calls): `0x8008F640` (5), `0x800B9230` (1), `0x802770D0` (5),
      `0x8068EB80` (5), `0x8069DB90` (1), `0x806B7B70` (3), `0x806C2530` (8), `0x8075D300` (9), `0x807B23B0` (41),
      `0x80A9F210` (6), `0x80AE4790` (8), `0x80AE4E20` (8), `0x80C04EF0` (8), `0x80C15E50` (6), `0x80C215C0` (1),
      `0x80C32350` (1), `0x80C38FD0` (6), `0x80C3DAB0` (8).
    - Why no verdict (`NSMBW_RUST_LOCKSTEP_STATS=1`, one address per run): `slice_no_replay` for every one of them. With
      `NSMBW_RUST_LOCKSTEP_REPLAY=1` 13 of the 18 validate, 0 failed: `0x8068EB80`, `0x8069DB90`, `0x806B7B70`,
      `0x806C2530`, `0x80A9F210` (4 calls, the Dry Bones correction), `0x80AE4790`, `0x80AE4E20`, `0x80C04EF0`,
      `0x80C15E50`, `0x80C215C0`, `0x80C32350`, `0x80C38FD0`, `0x80C3DAB0`. So 62 of the 67 are validated. Still
      inconclusive: `0x807B23B0` (`thread_switch`), `0x8075D300` (`slice_cycles`, `extend_irq`), `0x8008F640` and
      `0x802770D0` (`extend_ios`), `0x800B9230` (`thread_switch` or `extend_irq`). `scripts/rust-sweep.ps1` does not set
      the replay switch itself: add `env:NSMBW_RUST_LOCKSTEP_REPLAY=1` to the scene line.
    - Of the seven that change behaviour: `0x80A9F210` is called by a Dry Bones the player touches (3-tower, 2-tower),
      inconclusive all six times. `0x80A188A0` (a fireball on one of Morton's piles) and `0x8078CE70` (the Bros on the
      World 3 map taking a turn) were aimed at and not reached. `0x80A9F360` needs Yoshi touching a Dry Bones: no scene
      found. `0x8067E160`: its object is in no course file. `0x80231AC0`/`0x802319B0`: no caller found.
    - Later the same day, with the replay switch, one address per run: `0x80A188A0` validated 5, failed 0 (a fireball
      thrown while the left pile comes down; the callback `0x80095950` calls it at `0x80095BC4` for an actor that is
      no enemy, player or Yoshi; 17 fields earlier or later the ball misses), `0x8078CE70` validated 6, failed 0, and
      its gate `0x8078CDD0` validated 8 (reached through `0x800F7B40` only while the Bros chases the player: 3-1 and
      3-2 cleared, the first-visit window of World 3 closed, then a walk from 3-1 over 3-2, which is on the Bros'
      path). With `0x80A9F210` that is three of the seven. For `0x80A9F360` a run needs the player on Yoshi in a
      course with a Dry Bones; no course or frontend option gives that. Untested idea: set bit 2 in the
      `mCreateItem` word of the player (`0x80354E80`), as `give_on_map` in `crates/frontend/src/gameplay.rs` sets bit
      1 for the Star.
    - Module functions are logged under their load address; to compare with link addresses subtract per module
      (load minus link): d_profile `0x2684C0`, d_bases `0x16D680`, d_enemies `-0x5D340`, d_en_boss `-0xE36C0`.
  - The same 39 scenes (`scripts/scenes/bossroom-sweep.txt`) over the bodies no list has as validated in play (14,104
    link addresses: the unvalidated list of bin-v37 minus the three `docs/rust-plan/phase2-*-validated.txt` of
    `local/v38-verification`), replay on, budget 8, three rounds. A caller in the set hides its callees from the check,
    so each round leaves out what was called without a verdict the round before. 316 are validated at least once and
    never failed (227 + 75 + 14): `docs/rust-plan/phase2-bossroom-validated.txt`, live PCs. A fourth round would bring
    few. One game takes 0.20 GB at most; a round is 25 to 40 minutes.
  - Six bodies failed in those rounds:
    - `0x8070CF90` and `0x8070D6A0` (Iggy's Chain Chomp, wait and attack): real, in the binds they call. `0x8070C7A0`
      passed `0x80166F10` the zero at `0x807CC900` where the listing loads `0x807CC9A8` (`lfs f1` at `0x8070C84C`; the
      original writes 1.0), and `0x8070C970` passed `0x80166BD0` 0 in r7 where the listing has `li r7, 1`
      (`0x8070C9FC`). Corrected, built and run again in Iggy's castle, each pair alone in the set: `0x8070CF90`
      validated 1, `0x8070D6A0` 7, `0x8070C7A0` 1, `0x8070C970` 7, failed 0.
    - `0x80759430` and `0x80758C60`: the bodies equal the listing; the check saw other stack leftovers. They call
      `0x80759790` (and `0x80759860`) as plain Rust. `0x80759790` has a 0x20 frame and calls `0x8008FB60`, whose
      effect code copies stack bytes nobody wrote into the effect (`0x80DFxxxx`, outside the range the check
      ignores), so it ran 0x20 higher than in the original and picked up other leftovers. The three nested calls are
      now inside `platform::in_frame`. `0x80759430` then validated 8, failed 0 in the Coin Battle results (before:
      8 failed). `0x80758C60` has the same cure and validated 2, failed 0 in a later run.
    - `0x806B5070`: read line by line, equal to the listing. It already runs in its own frame; the differing bytes
      are the original's r30 and r31 (`this`, `r1 + 0x18`) in effect data (`0x8016C890`). Most likely a leftover
      the Rust cannot reproduce; not traced.
    - `0x802D4E8C`: a panic, guest memory fault. It is an arm of the jump table inside `0x802D4DA0` and needs the live
      r29 and r30; `nx_802d4e8c` in `generated_extra.rs` passes r3 and r4. The arms `0x802D4E14` to `0x802D4EA4` and
      `0x802D4EB8` have the same adapter. They cannot validate either way: the check waits for a return to the LR of
      the entry, and an arm does not return. Left as it is, for the native-hooks owner.
  - `diff-test`, USA rev 1, all 39,291 addresses: 39,064 pass, 174 untested, 49 FAIL, 2 alias, 1 suspect, 1 crash. Not one
    status differs from the run at `ee4b6fec`. That is "nothing got worse", not proof of the corrections: these bodies
    passed before too, because `diff-test` does not reach the branches in question.
  - 1-1 gate, rev 1, budget 8, 39,229 switched, our own save: all 98 RAM hashes and the instruction count equal the
    interpreter-only run; validated 28,633, failed 0, inconclusive 15,150.
  - Evening build of the same day, on top of the above:
    - Four chain walkers return the word `0x8015F930` returns and are `Kind::Word` now: `0x8009A9C0`, `0x8009E750`,
      `0x8014A410`, `0x80067D60`. In play `0x8014A410` validated 8, failed 0 with r3 compared; the other three were
      not called in that scene.
    - `0x806A0290` (Junior's clown car, state Damaged), from a second reading and checked against the listing: in
      state 1 `0x8015F4F0` is called only when the owner's count is not positive (`0x806A037C`) and its result is
      not read; the state word advances only on the other arm. Also a 32-bit angle difference (`0x806A04F0`) and
      three loads in the listing's order. Can change the Junior fights. Validated later in play, see below.
    - `0x80643260`: the slot index wraps at 32 bits. Cannot occur in play.
    - 36 node callbacks gave `0x8023B300` one argument; it reads r4 (`0x8023B324`), and their originals leave the
      entry r4 in place. No change in the running port (a guest call sets only the registers it is given), but the
      bodies depended on that. Checked per body by script: no write to r4 and no other call before the `bl`.
    - `diff-test` and the 1-1 gate repeated on that build: not one status differs, and the gate numbers are the same
      (validated 28,633, failed 0).
    - Second round in play on that build, only the corrected bodies switched: `0x80758C60` validated 2, `0x8009A9C0`
      validated 8, `0x8009E750` validated 8, failed 0. `0x80643260` and `0x80067D60` were still not called.
    - `0x806A0290` validated 8, failed 0 in the sweep below (course 8-38 with the sprite exerciser, which gets the
      car hit). Those are the first 8 calls of the state; which of its arms they took was not looked at.
    - A sweep of 66 new scenes (castle and tower bosses, enemy courses, results screens, cannons, map scenes), 13,726
      never-validated bodies switched: 265 of them validated for the first time, with no failure. Scenes 1 to 18 ran on
      the afternoon build. Failing bodies: the known ones (`0x80759430` before its cure, `0x802D4E8C`, and
      `0x806B5070` once more with the same two words), and two new ones in the ice enemy course 3-33, both corrected
      from the listing:
      - `0x8014A960` (`daPlyIce_c::create`): the second word of the record at `sp+0x10` handed to `0x8007FAD0` is
        `f0 = -(g1*one*half) + f2` (`0x8014AA28`, `0x8014AA3C`); the body stored the centre offset `f2` there, so the
        low edge of a frozen player's collider sat half a block too high.
      - `0x80024B10`: the offset taken from y and added to z is `r2-0x7D5C` (2.0), not 1.1, and the middle scale word
        of the record is `r2-0x7D50` (1.1), not `r2-0x7D40` (4.0).
      Both records live on the stack, which `diff-test` does not compare. Built in a third build that night and run
      again in course 3-33 with only these two switched: each validated 1, failed 0 (each had failed once before).
      `diff-test` and the 1-1 gate were not repeated on that build. For the same reason all 64 bodies that call
      `0x800B8700` were read against their listings (46 generated ones by a symbolic script over every path, 18 by
      hand): every record matches.
  - Correction to an earlier version of this entry (same day): it listed 67 bodies as "return a value in r3 while the
    adapter is `Kind::Void`". All 67 were checked by script against their listings: each returns the `this` it was given
    in r3 (`mr rN,r3` at entry, `mr r3,rN` before the epilogue). By the rule in `tools/find-returns.py` ("bodies that
    return what they were given in r3 are fine: the adapter leaves r3 alone") nothing is to do for them.
  - Still open for the owner of `crates/native-hooks` (NOT changed here; body and adapter have to change together):
    - Return something else than they were given: `0x80231AC0` and `0x802319B0` leave the float result of
      `0x802323E0` in f1. (The four walkers that end with `bl 0x8015F930` are done, see the evening build above.)
    - Seen while trying: `generated_untabled.rs` can not simply be regenerated with the command in its first line; the
      output differs from the checked-in file in hand-edited adapters (aligned frames, `va_list` bodies, argument
      registers), so a change there has to be made by hand.
    - Forwarders that drop r4/r5 which the callee reads: `0x80A18950` (callee `0x80097E50` reads `0x4(r5)`), `0x80A18980`
      (`0x80097EA0`), `0x80A98880` (tail jump through slot `+0x130`). Until `0x80A18950` passes them on, the
      `0x80A188A0` correction does not reach `0x80097E50`.
  - Seen, not changed (callee-dependent only): the node count is read once where the listing loads it in every round in
    `src/bosses/iggy_wan_kusari.rs` (`0x800B9170`, `0x800B91D0`, `0x800B94C0`, `0x800B9300`, `0x800BA2E0`, `0x800BA3B0`,
    `0x800BA480`); the same for `+0xB44` in `0x80607680`, `0x80607A50`, `0x80607E50` and `+0x6C4` in `0x80633E90`.
  - Not checked: any level but 1-1, rev 2, the 174 untested rows, which method sits in a virtual slot. 80 bodies of the
    same list (unvalidated, some branch outcome unseen) are still unread or being read.
- **2026-12-29, Claude (mothy), `mothy/staging` at `ee4b6fec` (19 batches on `0e067484`): BUILT AND TESTED, no source change.**
  The "NOT BUILT" in the batch entries below no longer holds for this tip.
  - `cargo build --profile quick -p frontend -p diff-test` passes (12 min 18 s at one job, one rustc peaks at 8.0 GB).
  - `diff-test`, USA rev 1, all 39,291 addresses: 39,064 pass, 174 untested, 49 FAIL, 2 alias, 1 suspect, 1 crash. Of the
    1,782 addresses these batches changed: 1,562 pass, 174 untested, 46 FAIL; 44 of the 46 failed the same way before the
    batches (NaN bits, "requires native PowerPC support").
  - 1-1 gate, rev 1, budget 8, 39,229 switched, with our own save: all 98 RAM hashes and the instruction count equal an
    interpreter-only run of that save; validated 28,633, failed 0, inconclusive 15,150. `rust-gate.ps1` itself prints 0/98
    for it, because `rust-gate-baseline.txt` comes from another save. 1-1 calls only 284 of the 1,782 changed addresses
    (108 with a validated call), so `diff-test` is the only proof for the rest.
  - Worse than on an `e57cc709` build: `0x801B82F0` (FAIL) and `0x806DEFD0` (crash at seed 103). Both are answered on
    `local/v38-verification` (`bcb18fd1`): `diff-test` passes the caller's r1 to the frame decoder, and the lift seat
    counter bounds its writes. Also `0x80250710`, `0x80288C50`, `0x802A4F70`, `0x802A9E10` (pass to FAIL), in bodies these
    batches did not touch. NOT SETTLED here whether earlier commits or our changed callees cause those four: a check build
    of `0e067484` did not finish on this PC. Three of them reach known NaN-sign rows (`0x80242A40`, `0x801C07A0`,
    `0x801C1530`); that is a reading, not proven per seed.
  - Not checked: any level but 1-1, rev 2, the 174 untested rows.
- **2026-12-29, Claude (mothy), `mothy/staging` nineteenth batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  Five bodies from a second part of the same outside reading (20 unvalidated bodies with the most unseen branch
  outcomes; 15 "match", 5 with findings). Every finding was checked against the listing here before it was
  written. Three of the 15 "match" verdicts were re-read in full by a second reader: all three hold.
  - Can change behaviour: `0x8028F860` (`nw4r_ef_cross_check_sphere`: both `y = 0` plane arms compare the hit
    with the best so far, `fcmpo f30,f29` at `0x8028FAFC` / `0x8028FBE0`, the body compared with 2.0; the final
    scale is chosen from |P|^2 kept in f31, `0x8028FDD4` / `0x8028FE0C`, the body used the hit distance; NaN
    arms of the half-space rule and of the `y = 0` gate), `0x801DB3B0` (`async_routine`: a signed truncating
    remainder by 63 at `0x801DB578`..`0x801DB5E0`, the body used `rem_euclid`; a signed compare of the
    `snprintf` result at `0x801DB5FC`), `0x8020933C` (`btm_sec_connected`: the low byte of the result of
    `0x8020A0B0` is tested, `0x8020973C`).
  - Reloads (only if a callee changes the value): `0x80203000` (every feature byte is loaded at its use,
    `0x802030D0`..`0x80203488`; the AFH cache bytes and the log level in the listing's order), `0x801DB3B0`
    (callback and latch words right before each call), `0x8020933C` (mode byte after the log call, `+4` after
    the result test), `0x8027D960` (the stream's table after the first virtual call, `0x8027DA64`).
  - Seen, not changed (the callees were read and cannot change the value): `0x8074C540` keeps the camera
    pointer across `0x800B2EE0` (reloaded at `0x8074C6F0` / `0x8074C74C`); `0x8024FEF0` keeps the root and
    table words across loop 1 (reloaded at `0x8024FFEC` / `0x80250094`). `0x80249740` reads its vtable once
    where the listing loads it before each of nine virtual calls; its only caller passes the object at
    `+0x2888`, for which no store other than 0 was found, so it does not seem to run.
- **2026-12-29, Claude (mothy), `mothy/staging` eighteenth batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  Four fixes from a first trial with a second kind of reader (a Gemini agent read 20 unvalidated bodies with
  unseen branch outcomes; 16 "match", 4 findings). Each of the four was checked against the listing here
  before it was written; the 16 "match" verdicts were not re-read.
  - `0x801D82E0` (`c_xi_lh_verify_table`): `slw` at `0x801D82F4`, `0x801D82F8`, `0x801D83C4` takes six bits
    of the count and gives 0 for 32..63; the body used `wrapping_shl` (five bits). Differs for a depth of 31
    and more only.
  - Reloads after a call (only if the callee changes the value): `0x80613680` (state word `+0x27C` at
    `0x80613800`), `0x8020C610` (state halfword at `0x8020C7B0`), `0x802719D0` (track at `0x80271B08`).
- **2026-12-28, Claude (mothy), `mothy/staging` seventeenth batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  The last 67 unvalidated bodies with 50 to 75% of their branch outcomes seen (`0x80115100`..`0x80C56C90`, 38
  `main.dol`, 29 REL): 56 match, 11 errors written, plus two siblings outside the lane. A second reader
  confirmed every hunk and re-read 17 "match" bodies in full (17 confirmed, 7 of them REL). That class (317
  bodies in batches 14 to 17) is now read completely.
  - Can change behaviour: `0x80115100` (the matrix buffer is 48 bytes, the callee `0x801C0500` stores
    `0x00..0x2F`; the body gave 32), `0x802293B0`, `0x80229860`, `0x80229990` (the step is converted signed:
    `xoris` + the `0x4330000080000000` constant at `0x80229488`, `0x80229938`, `0x80229AD4`), `0x802433B0`
    (the virtual call at `0x802433E0` gets the object in r3).
  - Reloads: `0x80272A90`, `0x802BA870`, `0x802EAD40`, `0x80775540`. Harmless: `0x802741E0` and `0x80638820`
    (`fctiwz` of a NaN), `0x806385A0` (signed count compare), `0x80742470` (plain shift by 12).
  - Seen, not changed (callee-dependent or NaN only): in `0x80229990` the offset is loaded before
    `0x802308D0` (`0x802299E8`), context[0] is loaded again for `0x8022D4A0` (`0x80229A10`), the three
    rectangle words of kind 9 are loaded after that call (`0x80229B08`..`B18`), and the `fsel` pairs take the
    second value for a NaN (`0x80229A34`..`44`, `0x80229B24`..`34`); the sibling `0x802294E0` has all four
    right. `0x80775660` keeps the map index `+0x338C` across its calls (`0x807756A8`, `C8`, `E8`).
- **2026-12-27, Claude (mothy), `mothy/staging` sixteenth batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  70 more unvalidated bodies with 50 to 75% of their branch outcomes seen (3 to 5 never seen;
  `0x80017BB0`..`0x80C23DB0`, 41 `main.dol`, 29 REL): 55 match, 15 errors written. A second reader found one
  of the 15 fixes wrong (corrected, below), confirmed the rest, and re-read 19 "match" bodies arm by arm
  (19 confirmed).
  - **Shared helper changed:** `cvt_fp2unsigned` (`src/runtime/cpp.rs`, `0x802DCC4C`) gives `0xFFFFFFFF` for
    a NaN (`bge` at `0x802DCC78`), it gave 0. The reader worked out the original for every input class
    (negative and -inf 0; up to below 2^32 truncated; 2^32 and above, +inf and NaN all ones) and matched
    every Rust caller to a `bl 0x802DCC4C` in its own listing (about 50 callers). If `diff-test` shows new
    FAILs on audio or model-animation bodies with NaN inputs, look here first.
  - Can change behaviour: `0x801BE350` (three of the six VI dimming timeouts were `0x10000` too large:
    45000, 36000, 54000 from `lis 1` plus a negative `addi`), `0x8021254C` (the owner callback gets the
    record index divided by 52 twice, so 0 for every valid index; `0x802125EC`..`0x80212614`), `0x80193FF0`
    (stores the unsigned conversion of the result, `0x801941A8`; was `as i32`).
  - Reloads: `0x800DE970`, `0x800FB7F0` (kept in r30, was reloaded), `0x8017DA20`, `0x80635D00`, `0x80A20900`,
    `0x80A52780`, `0x80ACF600`, `0x80AEA710` (link `+0x30` after each virtual call). Harmless: `0x801A4540`,
    `0x801A76F0`, `0x801A34F0` (a NaN delay goes on), `0x801B0860` (shift, not rotate), `0x801FC958`,
    `0x80B05C50` (32-bit wrap of the `lbzx` address).
  - Seen, not changed: `0x801A5E90` and `0x801A67A0` use the unsigned conversion where the listing has plain
    `fctiwz` (inputs are range-checked first); `0x8028DC70` / `0x8028DFC0` use `as u32` instead of the
    helper (differs only for a NaN); other bodies built from the owner-chain template may keep the link
    `+0x30` across the virtual call like the three fixed here.
- **2026-12-27, Claude (mothy), `mothy/staging` fifteenth batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  The next 90 unvalidated bodies with 50 to 75% of their branch outcomes seen (5 to 8 never seen;
  `0x80032930`..`0x80C12C00`, 61 `main.dol`, 29 REL): 77 match, 13 errors written. A second reader confirmed
  all 13 and re-read 10 "match" bodies arm by arm (10 confirmed, 5 of them REL).
  - Can change behaviour: `0x801B0480` (text modes 3 to 5: the second `0x801B0170` call gets the second
    font base, not 0; `0x801B0560`), `0x801B3590` and `0x801B3670` (32-byte state flag record, not 8),
    `0x801BBA30` (returns 1 or 0 in r3; `on_shutdown_801bba30` now returns `u32`), `0x802B7F80` (the 32-byte
    probe is a guest local aligned to 32, not a host address cut to 32 bits).
  - Reloads: `0x8008F460`, `0x800BD970`, `0x8062DB40`, `0x806A5EE0`, `0x807839D0` (state 6), `0x8063CE40`.
    Harmless: `0x8019C370` (a NaN is kept), `0x802746D0` (a NaN angle goes to the last arm).
  - **For the `native-hooks` owner:** `n_801bba30` must return the body's value and its table row must be
    `Kind::Word` (`0x801BBB74`..`0x801BBBAC`); with `Kind::Void` the fix has no effect and the caller gets 0
    where the original gives 1. `generated.rs` is generated by `tools/gen-native-adapters.mjs`: regenerate
    rather than hand-edit if the tool derives the kind from the `u32` return.
  - Seen, not changed (matters only if a callee changes the word): `0x8062D8F0` keeps `+0x4F4` where the
    listing loads it again (`0x8062D9B0`, `0x8062D9C0`); `0x806990B0` keeps the link `+0x30` (`0x806990E0`);
    `0x801B8020` hands over a buffer the original aligns to 32 bytes.
- **2026-12-27, Claude (mothy), `mothy/staging` fourteenth batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  90 bodies that pass `diff-test` with 50 to 75% of their branch outcomes seen (8 or more never seen) and are
  in `docs/rust-plan/phase2-unvalidated-link.txt` (`0x80050540`..`0x80C331C0`, 66 `main.dol`, 24 REL): 60
  match, 30 errors written. A second reader checked all 30 (logic matches everywhere), found one line that
  would not compile (fixed) and four slips next to the changes (fixed), and re-read 6 "match" bodies arm by
  arm (6 confirmed).
  - Can change behaviour: `0x801B0170` (glyph `0x54` pixels from `r2-0x4F70`), `0x801B3870` (three 32-byte
    flag records, not 8), `0x801E4A40` (send lengths 7, 1, 1, 1), `0x801F0B10` (state `0x10` arms for kinds
    3, 4, 5; state `0x19` stores once; signed byte compare), `0x801F2650` (address compared with sixteen zero
    bytes; call to `0x801DD500`), `0x8020A6C0` (events `0xEF` / `0xFF` pass the length byte in r4; event
    `0x07` length is `(len - 7) & 0xFFFF`), `0x802AD1F0` (count at record `+0x12`; `Nw4rLytAnimShareInfo::
    OFFSET_COUNT` changed, one user; local record is 40 bytes), `0x802E3208` (length check from the buffer
    start; halfword compare; record and scratch are one local as on the original's stack).
  - Reloads: `0x80050540`, `0x8006BBA0` / `0x8006BDB0` (shared helper), `0x8017CCA0`, `0x801CC3E0`, `0x801E8A30`,
    `0x80200310`, `0x80207D90`, `0x80225A80` (target `0x802260B0`), `0x80234F40`, `0x8064A820`, `0x806FCFF0`,
    `0x80772BD0`, `0x807BFFA0`, `0x80A721F0`, `0x80C331C0` (state reloaded and stored plus one; the jump loop
    goes on for a NaN). Harmless: `0x8018DA40` and its wide twin `0x80190420` (NaN keeps the width),
    `0x801A60C0`, `0x801A8F30`, `0x801A9780`, `0x801B0AF0`, `0x801BAB00` (`wave98_si_timeout` divides by the
    `0x431BDE83` reciprocal; also used by `0x801BB680`).
  - No signature changed. Look first if the build fails: `src/engine/main_loop.rs` (`0x802E3208`),
    `src/runtime/bt.rs`, `src/game/layouts.rs` (`OFFSET_COUNT` and its test assertion).
  - Seen, not changed: `0x802AD1F0` passes the kept pane to `0x802B60B0` where the listing loads it from
    link `+8` again (`0x802AD440`); `os_return_to_menu` reads byte `+6` after `0x801CF4B0`, the original
    before (`0x801B38A8`); `wpad_control_blc` leaves out an inner interrupt off/on pair; in `0x802E3208` a
    text longer than 555 characters panics where the original writes on below its record.
- **2026-12-27, Claude (mothy), `mothy/staging` thirteenth batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  The 48 REL bodies and 1 `main.dol` body that pass `diff-test` with fewer than half of their branch outcomes
  seen and are in `docs/rust-plan/phase2-unvalidated-link.txt` (`0x8062DF50`..`0x80C50C30`): 37 match, 12
  errors written. A second reader read all 12 changed bodies in full (every hunk matches) and re-read 5
  "match" bodies arm by arm (5 confirmed, no literal 0 hiding a relocated address).
  - Can change behaviour: `0x8063CA70` (the pane pointer is loaded from the table before the flag byte at
    `+0xBB` is written; the body used the table's address as the pane), `0x8076DA30` (state `0xD`: the last
    vector to `0x800F69F0` is `(0, 0, -1)`, `0x8076E3E8`), `0x80792A20` (the rate vtable slot `+0xB4`
    returns in f1 goes on to `0x801680E0`, `0x80792D00`).
  - Reloads: `0x8062DF50`, `0x80642A20`, `0x80643040`, `0x806F2710`, `0x80705C60`, `0x807740D0`, `0x80AFB670`,
    `0x80AFBFF0`. Harmless: `0x806DC660` (NaN gives 0), `0x8075BD20` (digit sign-extended before `- 48`).
  - Seen, not changed (matters only if a callee changes the word): `0x80792A20` reads the three manager
    pointers once at entry, the listing at each use (`0x80792AE4`, `B1C`, `B5C`, `BF0`, `CD4`, `D70`, `DEC`,
    `E60`; in state 6 the sound pointer is loaded before the `+0xD0` call, `0x80792C90`); `0x807740D0` reads
    `+0x3388` once before `0x800FCA50` (listing: `0x807743EC`, `0x80774450`, `0x80774494`), computes the table
    once per node (listing: before every `0x800F57A0` call) and reads `name[0]` before `0x800F53A0` (listing:
    after, `0x807741B0`); six other bodies in `src/enemies/pokey.rs` read the live mask once up front and
    were not compared.
- **2026-12-27, Claude (mothy), `mothy/staging` twelfth batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  Second half of the low-coverage lane (91 `main.dol` bodies, `0x80205570`..`0x802EBE90`): 66 match, 25 errors
  written. A second reader confirmed every hunk and re-read 8 "match" bodies in full: 7 confirmed, 1 was
  wrong (`0x8027C210`), which led to a pattern search (below).
  - Can change behaviour: `0x80205570` (state set once before the loop), `0x802091C0` (low byte compared;
    third callback argument), `0x80221440` (type nibble `0xF000` kept), `0x8025FE30` (per-mesh record cleared
    from `+8`), `0x802CFD00` (mirrored column is `width-1-i`), `0x802D4F60` / `0x802D4F00` (guest address
    `0x802D4C00`, not a host function pointer), `0x802D71F0` (pad buffer of 184 bytes), `0x802DFF64`
    (precision word is 1), `0x802E3998` (wide printf: `%c` low byte, `mbtowc` target, empty string address).
  - **File version tests** (`subfic rX,rV,K; li; orc; srwi 1; subf; srwi 31` is the unsigned `version <= K`,
    after a `bge` on `0x100`): `0x80284210` (RWSD reader) accepted only `version > 0x103`, the listing accepts
    `0x100..=0x103` (`0x8028423C..0x80284260`): **inverted for every real file**; `0x8027C210` (twice) and
    `0x80270D20` accept exactly `0x100`; `0x80275D70` accepts `0x100..=0x104`. All eight sites of the idiom in
    `main.dol` are now checked (`0x8019BA00`, `0x8026572C`, `0x80283AC8` were already literal). If lockstep has
    `0x80284210` as validated on a real file, say so: that would contradict this reading.
  - Reloads: `0x8020F97C`, `0x80210D04`, `0x80269F00`, `0x8026A010`, `0x8026A1B0`, `0x802770D0`, `0x80295400`,
    `0x802E9A74`. Harmless: `0x802237F0`, `0x80223B40`, `0x80235AE0`, `0x802690D0` (32-byte aligned read
    buffer), `0x8027C600`, `0x802A2940`, `0x802DDE04`, `0x802E624C`.
  - For the `native-hooks` owner: `0x80269F00` returns `this` in r3 (`0x80269FF0`); the body returns nothing
    and `n_80269f00` is `Kind::Void`. Change together: body returns `this as u32`, adapter returns it,
    `Kind::Word`.
  - Seen, not changed: `0x8027C600` and `0x8027C210` read into buffers the original aligns to 32 bytes;
    `0x802A2940` uses `GuestLocal::at_frame(0, [0u8; 0x100])` where the frame is `0xF0`; the stale comment
    above the mask in `add_attr` (`0x80221440`); `%#s` as the first conversion in `0x802E3998` reads the
    caller's r25 in the original (no such format exists in `main.dol`).
- **2026-12-27, Claude (mothy), `mothy/staging` eleventh batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  First half of a new lane: `main.dol` bodies that pass `diff-test` with fewer than half of their branch
  outcomes seen and that are in the Phase 2 unvalidated list (91 bodies, `0x80060DB0`..`0x80204750`).
  61 match, 30 errors written. A second reader confirmed every hunk, found one more error in a changed
  body (fixed: `0x801B7280` reads the raw time base `0x801B5F80`, not `OSGetTime`), and re-read 6 of the
  "match" bodies in full (6 confirmed).
  - Can change behaviour: `0x8006B330`, `0x8006B6C0` (shared helper tests the complement of the
    `0x80196660` answer, `0x8006B57C`; fade word read as an integer), `0x8017AF70` (mode 1 starts with
    `(5, 0x14)`), `0x801B7280` (signed 64-bit `>` timeout; raw time base), `0x801B82F0`, `0x801B84C0` (slots at
    the original's 32-byte aligned stack offsets, or `0x801D6780` / `0x801D64A0` refuse them), `0x801DA990`
    (shutdown wait while the quotient is below 500), `0x801E65F0` (extension kind byte stored),
    `0x801FE844` (status and handle at bytes 0 and 1), `0x8020074C` (link modes 0 to 2; returns the status),
    `0x801CFD80` (word store), `0x801D9950` (store of 4 at `+0x89`; calls `0x80227800`).
  - Reloads: `0x80100390`, `0x80172840`, `0x80179E60`, `0x801DC280`. Harmless: seven `fctiwz` casts in
    `src/audio/ax.rs` (NaN gives `0x80000000`), `0x801B8F50`, `0x801CFE80`, `0x801E3680`, `0x801E60B0`,
    `0x801E7BE0`, `0x801F8820`, `0x801F9120`, `0x801FD83C`, `0x80204750`.
  - Changed signatures: `btm_switch_role` returns `u32`; `DVDBootInfo801cad30::unk_18` is `u32`.
  - For the `native-hooks` owner: `n_8020074c` should return
    `nsmbw::runtime::bt::btm_switch_role(gprs[3] as u32, gprs[4] as u32, gprs[5] as u32)` with `Kind::Word`.
  - Watch: `os_relaunch_title` (`0x801B8760`) calls `os_get_play_time` as a plain Rust call, so the fixed
    slots land in the caller's frame (also 32-byte aligned, so it works); a call by address
    (`call3(0x801B_82F0, ...)`) would be cleaner. Do not wrap it in `in_frame`.
- **2026-12-27, Claude (mothy), `mothy/staging` tenth batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  Second half of the `untested` rows (89 bodies, `0x80274CE0`..`0x80C4F3A0`): 67 match, 15 errors written,
  6 host replacements by design, 1 adapter item. A second reader confirmed every hunk (0 wrong) and
  re-read 9 of the "match" bodies in full: no wrong call, compare, store or width in any; a "match"
  here means the same behaviour, not that every reload or stack copy is identical.
  With this, all 179 `untested` rows of the v27 report are read: 48 errors written.
  - Can change behaviour: `0x8029F900` (the second, mirrored effect quad is chosen by byte source`+0x149`,
    `0x802A0588`, not `+0xAD`; NaN arms), `0x8061B890` (game over: the four ids are written back to
    `0x80354E60`..`0x80354E6C`, `0x8061BA3C`..`0x8061BA48`), `0x80761510` (with a null argument the frame is
    60.0, `0x807615C4`).
  - Only if a callee changes a value: `0x802CB930`, `0x80642540`, `0x8075C6F0`, `0x807665A0`, `0x80C1D550`.
    Harmless: `0x80274CE0`, `0x8027BAF0`, `0x80281E70`, `0x80745490`, `0x80795620`, `0x80A580B0`, `0x80C4F3A0`.
  - SHARED CODE: `vmethod0/1/2` (`src/game/bases.rs`) and `vmethod` (`src/enemies/common_ag.rs`) now add
    vtable and slot with 32-bit wrap; `0x80162D50` wraps both sums. Same result for every sum that fits
    in 32 bits; the old code panicked on the others. Signatures unchanged. Build before relying on it.
  - For the `native-hooks` owner: `n_802e9300` passes `gprs[3]`; the hardware id arrives in r5
    (`0x802E9370 mr r3,r5`; `boot/entry.rs` calls it with `(0, 0, hardware_id)`): `init_metro_trk(gprs[5] as u32)`.
    The address is in `GATED` and not in `EXCLUDED`.
  - Seen, not changed: `0x80C1D550` loads `0x80C57BFC` once before the loop (`0x80C1D5C8`); sibling
    `0x80C1D430` reads `+0xAC` again after the size call (`0x80C1D4D8`); `0x807901E0` loads the table word
    again at `0x8079023C`; `0x8029F900` reloads the scene vtable at `0x8029FDC8` / `0x8029FE14`.
- **2026-12-27, Claude (mothy), `mothy/staging` ninth batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  First half of the rows `diff-test` reports as `untested` (90 `main.dol` bodies, `0x80004050`..`0x80269AF0`:
  more than 600 calls, past 100000 instructions, faults in the empty test world, time base). No test can
  run these, so a reading is the only check: 54 match, 33 errors written, 3 host replacements by design.
  A second reader confirmed every hunk except one, which is corrected (`0x80007DE0` keeps the angle
  unsigned: GQR3 = `0x00050005`, u16, set at `0x8025EEF4`).
  - Can change behaviour: `0x80007DE0` (snow quads: the rotation belongs to records 11 and up, `0x80008238`;
    mode byte loaded each pass), `0x80197570` (a filter above 3 becomes -1), `0x8019D2D0` (the last two calls
    take the incoming manager, `0x8019D3E8`, `0x8019D3F8`), `0x801AF7C0` (order of the colour sums),
    `0x801B2BC0` (jumps to the stub in r3 through SRR0/`rfi`; it used to load a context from code bytes;
    `0x801B2BE0` and `0x801B2D00` use it), `0x801B5FA0` (`OSGetTick` returned nothing; now the low time-base
    word), `0x801CF4B0` (signed 64-bit time compare), `0x8000F950` (NaN arm).
  - Load order: `0x8007BEF0`, `0x800E6090`, `0x80116430`, `0x80197E30`, `0x80198AE0`, `0x80199810`, `0x800814D0`,
    `0x800EF430`. Missing stores: `0x800EDF70`. 32-bit wraps: `0x80164080`, `0x80164120`, `0x801715D0`,
    `0x8021A23C`, `0x80175510`, `0x8023FA30`. `0x801AE840` (signed compares, one poll fewer on an error),
    `0x801F9E10` (low-byte test). Six DVD bodies (`0x801D22D0`, `0x801D2470`, `0x801D25E0`, `0x801D2760`,
    `0x801D30D0`, `0x801D3700`) pass the context index to the error message; `dvd_low_claim_context` lost
    a parameter, all 21 callers are in `src/runtime/dvd.rs`.
  - For the `native-hooks` owner: `n_801b5fa0` drops the value (`Kind::Void`); it should return
    `nsmbw::runtime::os::os_get_tick() as u32` with `Kind::Word` (the address stays in `DIRECT_ORIGINAL`).
  - Also in this batch: the "seen, not changed" siblings of batches seven and eight (sound object before
    `0x8006A4B0` in twelve bodies, `+0x694` again at `0x80719528`, the variant at `0x80AA0D50`).
  - Seen, not changed (only if a callee writes the value): `0x80007DE0` loads the angle before each of the
    eight calls; `0x8019D2D0`, `0x8007BEF0`, `0x80175510` reload on each pass; `0x801AE840` loads the size
    after the allocation (`0x801AEA08`).
- **2026-12-27, Claude (mothy), `mothy/staging` eighth batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  The last 109 of the "nested call" rows (`0x80A74E20`..`0x80C32680`): 91 artifacts, 18 errors, none that
  changes behaviour unless a callee writes the value; a second reader confirmed every hunk (0 wrong).
  With this, all 1,001 "pass" rows of the v27 `diff-test` report that had suspect states are read:
  242 errors written, about 37 that can change behaviour, the rest load-order, width and NaN-arm slips.
  - Reads moved to where the listing has them: `0x80AA0C20` (state word `+0x844` after each call; side
    result as a whole word; NaN arm at `0x80AA0D10`), `0x80AC9870`, `0x80AC9AA0` (second effect record filled
    before the first effect call), `0x80AFCED0`, `0x80B02040`, `0x80B193A0`, `0x80B1DED0`, `0x80C32680`.
  - Sound object before `0x8006A4B0`: `0x80A80A60`, `0x80AC9540`, `0x80AC9C20`, `0x80AC9D60`, `0x80AC9FF0`,
    `0x80B1E480`. NaN arms: `0x80A8D970` (`0x80A8DA20`), `0x80A94D10` (`0x80A94DA8`). `0x80AE2B50`: `slw` by the
    facing byte gives 0 for counts 32..63. `0x80B0D9A0`: low-byte test at `0x80B0DA04`.
  - Seen, not changed: in `0x80AA0C20` the variant `+0x872` is loaded at `0x80AA0D50`, before `0x8006A4B0`
    (Rust reads it after); the sound object order in `0x80A80B10`, `0x80A803F0`, `0x80B1ED40`, `0x80B1EEB0`,
    `0x80B1D440`.
- **2026-12-27, Claude (mothy), `mothy/staging` seventh batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  The third 109 of the "nested call" rows (`0x806D3B60`..`0x80A74DA0`, REL bodies): 88 artifacts, 21 errors,
  all load-order or width, none that changes behaviour unless a callee writes the value; a second reader
  confirmed every hunk (0 wrong).
  - Reads moved to where the listing has them: `0x806EA110`, `0x806FBA90`, `0x80718CF0`, `0x80784A30`,
    `0x8078E9A0`, `0x807BBE20` (also a low-byte test at `0x807BBE68`), `0x80A19BD0`, `0x80A63EE0`.
  - Sound object (and owner id) loaded before `0x8006A4B0`: `0x806D6680`, `0x806EC190`, `0x806EC8B0`,
    `0x80716590`, `0x80748D50`, `0x80A69670`, `0x80A697A0`, `0x80A69A00`, `0x80A6AB30`, `0x80A6AC60`, `0x80A6AEC0`.
  - `0x80A49230`, `0x80A49490`: the result of `0x80096240` is compared as a whole word (`0x80A49298`,
    `0x80A494D0`); the callee returns 0 or 1.
  - Seen, not changed (same kind, in sibling functions): `0x80719528` (`+0x694` again after `0x800D8960`),
    `0x80719548`, `0x80715F54`, `0x80A47C2C`, `0x80A486DC`, `0x80A48794`, `0x806EC9E0`, `0x806FBA10` (sound object
    before the conversion).
- **2026-12-27, Claude (mothy), `mothy/staging` sixth batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  The second 109 of the "nested call" rows (`0x801359C0`..`0x806D2390`): 79 artifacts, 29 errors, 1 adapter
  item; a second reader confirmed every hunk (0 wrong).
  - Can change behaviour: `0x8021FF38` (add SDP attribute, reached from `0x8021F260`): the attribute count is
    read again at `0x8021FFC8` after `0x80220524` deleted the old attribute; the old count made a replace
    leave the count one too high and refused a replace on a full record.
  - Reads moved to where the listing has them (matter only if a callee writes the value): `0x8013CE00`,
    `0x801435E0`, `0x80196190`, `0x802B60B0`, `0x802C7EF0`, `0x802C8BB0`, `0x802D4A90`, `0x80680FD0`, `0x80699C00`,
    `0x806B0AD0`, `0x806B0C90`, `0x8014DE00`, `0x80159AF0`, `0x80167420`, `0x8017F250`, `0x801A1DD0`, `0x801FB5CC`,
    `0x801FBB40`, `0x80220C38`, `0x802348F0`; low-byte tests `0x8020B5BC`, `0x8020B3BC`, `0x8021F260`,
    `0x80667D00`; sound object before the position conversion in `0x8065C9A0`, `0x80667F60`, `0x8067A900`,
    `0x80689C10`, `0x806A8DD0`, `0x806B5CE0`, `0x806B9580`, `0x806D1EF0`.
  - For the `crates/native-hooks` owner: `n_80234a80` passes `gprs[4]` as the argument list; `0x80234A80` is
    variadic with ONE fixed argument (`lane_p107_with_full_va_list(gprs, fprs, 1, ..)`). And the body itself
    hands the same list to both printers where the original builds a second, fresh one at `r1+0x68`
    (`0x80234B28..0x80234B40`) for `0x802344E0`: not changed here.
  - Seen, not changed (same kind): `0x802C7FD8` (count read on every pass), `0x80143720`, `0x802D49EC`,
    `0x801FBC04`, `0x801FBBB8`, `0x80689C84`, `0x8020B35C`, `0x80220F50`, `0x80221078`, `0x80221024`, `0x80234B30`.
- **2026-12-27, Claude (mothy), `mothy/staging` fifth batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  The first 109 of the 436 "pass" rows of `diff-test` whose different call target is a nested call
  (`0x800100D0`..`0x80129330`): 94 artifacts, 15 errors, none that changes behaviour unless a callee writes
  the value. A second reader confirmed every hunk (0 wrong).
  - Reads moved to where the listing has them: `0x80041C00`, `0x80062F00`, `0x8008AF80`, `0x80097250`,
    `0x80098D90`, `0x800D36E0`, `0x80101230`, `0x80127FC0`, `0x80129050`; sound object loaded before
    `0x8006A4B0`: `0x80021BD0`, `0x80021C80`, `0x80021EA0`, `0x80021F50`, `0x800411D0`, `0x80087F40`,
    `0x800A7560`, `0x80123E60`, `0x80123F30`, `0x80123FF0`.
  - `0x800C07B0`: the three model binds share one angle triple (`r1+0x2C`) passed by address to `0x80064AF0`;
    `w106_bind_model` in `src/game/stage.rs` now takes it as `&mut GuestLocal<[u16; 3]>`. If this batch
    fails to build, look here first.
  - Seen, not changed (same kind, harmless): `0x80041000` (owner before `0x8006A4B0`, `+0xAC` and `+0x38F`
    after `0x80198C30`, manager again at `0x8004109C`), `0x800217F0` (`0x800218AC`), `0x800A7C60`
    (`0x800A7CDC`), the three ice-ball splashes read the height back from the stack vector (`0x80123EB0`).
- **2026-12-27, Claude (mothy), `mothy/staging` fourth batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  The 199 "pass" rows of `diff-test` with a different call target that a nesting check could not explain:
  150 artifacts, 49 errors, each hunk confirmed by a second reader (0 wrong).
  - Can change behaviour: `0x80C22CA0` (Bowser: four state ids were passed as 0; the listing passes
    `0x808290F4`, `0x8082C83C`, `0x8082D8E8`, `0x8082D710`, `lis 0x8083` at `0x80C22D48..0x80C22D54`; also the
    trail limit and the order of the `0x80162D50` lookup), `0x801F9490` (pool failure is `0xFF`; state byte
    `+0x13`), `0x801FBE08` (the callback's flag from the payload), `0x802D8B10` (message alone in `r5`),
    `0x80727720` (`+0x12C` read again), `0x80AFB3D0` (combo count after `0x800A7C00`).
  - WHY THE BOWSER ZEROS: the body came from an export of the unrelocated module, where a relocated
    `lis rX,0` / `addi` reads as zero. A script compared, for 22,007 REL bodies, the module addresses the
    listing passes with the literal zeros the Rust passes (it flags the old Bowser body) and found no other;
    82 of its 133 weaker candidates were read by hand, 50 were not.
  - Harmless: 25 bodies load the sound object (and actor id) before the position conversion as the listing
    does; `0x80197F00`/`0x80198C30` (second `0x80275760` call); `0x8071E060`/`0x8071D500` (y before x);
    `0x8007E1D0`, `0x80234B60`, `0x80210830`, `0x80211F18`, `0x80094DE0`, `0x801214A0`, `0x80121B00`, `0x801F44C0`,
    `0x801FB0C4`, `0x801FB1D8`, `0x801FE174`, `0x801FE43C`, `0x806D96A0`, `0x8077E760`, `0x80B01350`; and the
    byte mask on the result of `0x80204A0C` in `0x801FB3FC` and `0x801FC1C4`.
  - Seen, not changed: `obj_wendy.rs` sound `0x552` in `0x8071D500` asks x before y (listing `0x8071DAAC`);
    `0x80A15310` passes the volume without `extsh` (`0x80A153B4`); the Rust of the callers of `0x80204A0C`
    at `0x8020C8C4` and `0x8020CAA4` was not looked at.
- **2026-12-27, Claude (mothy), `mothy/staging` third batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  The 51 "pass" rows of `diff-test` where the Rust side called an empty pointer (plus 3 "takes a local"
  rows): in every row the pointer is a vtable call inside a callee that Rust runs natively, so the reason
  itself is an artifact; reading the whole bodies still found 16 errors. A second reader checked each hunk
  (0 wrong) and all 25 callers of `0x8008E890` (the rectangle whose y is the top edge).
  - Can change behaviour: `0x801769B0` (HOME menu: state `0x0F` stores 1 to `+0x45C` at `0x80177B94`; state
    `0x13` tests it before it ends), `0x806B05A0` (volcano manager's player-in-area test: inside means
    `y <= top`, `0x806B0668`; it was reversed).
  - Only if a callee changes the value (reads moved to where the listing has them): `0x80050E60`,
    `0x80099060`, `0x8009C710` and its twin `0x8009C650`, `0x802DEBB8`, `0x80098B60`, `0x801866F0`,
    `0x80097E50`, `0x8009CA30`, `0x807668B0`.
  - NaN arm of a compare: `0x80015C10`, `0x80A47B90`, `0x80A86610`, `0x802AA830` (`bge` at `0x802AAA78`), and
    the view-rectangle tests `0x80748A50`, `0x8074DA00`, `0x80B19CB0`, `0x8067E500`, `0x80747A80`.
  - Harmless: `0x800A56D0` (the other constant slot, both 0.0), `0x80154E50`, `0x802E9D3C`.
  - Seen, not changed: HOME menu state `0x0D` passes `numeric as i32` where the listing rounds to single
    first (`0x80177918`); it differs only above 2^24.
- **2026-12-27, Claude (mothy), `mothy/staging` second batch, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  The rest of the "pass with suspects" bodies of `diff-test` that had an argument or call-count difference
  (312 in the v27 report; all read now: 73 real errors, 225 artifacts of the test, 12 adapter items). Each
  fix was written from the revision 1 listing and then checked by a second reader, hunk by hunk
  (0 wrong, 0 unproven); nothing was compiled, so the first build may still find a slip.
  - Can change behaviour: `0x8005C410` (castle goal demo: the world is one byte at `0x80315B9C`, read as
    a word before, so the first-clear branch `0x8005C56C..0x8005C630` was almost never taken; needs a live
    test: finish a castle for the first time), `0x80219070` (own channel to `0x8021CDA0`), `0x801F0020`
    and `0x801F09A0` (the power-mode byte, not its address), `0x801F36F0` (`!= 0`), `0x80257F80` (bit for
    index 0), `0x802D66B0` and `0x802D6740` (the callback's two arguments), `0x802EC0E4`/`0x802EC0EC` (the
    tail call's result; their adapters are still `Kind::Void`), `0x8060C400` (archive name `0x807D386C`),
    `0x806E0DC0` (the actor search continues from the previous actor), `0x806F64B0` (`"wait"` and
    `"wait_2"` were swapped), `0x807A1FC0`, `0x80A03B10`, `0x80ADD570` (name and path of `0x800DF180`).
  - NaN input only: `0x8005B8A0`, `0x8008D460`, `0x800A2870`. Rounding order: `0x80254EC0`, `0x80255BC0`,
    `0x802654F0`.
  - Harmless or debug-log text: the Bluetooth bodies in `src/runtime/bt.rs` (log masks, missing print
    values, the signed channel-id check and 32-bit index of the RFCOMM lookup), `0x80233EF0`, `0x80263F50`,
    `0x800DF440`, `0x80117C10`, `0x80173880`, `0x801742E0`, `0x801DCA70` (with `0x801DC8B0`, `0x801DC990`),
    `0x801DB140`, `0x801F4620`, `0x80207674`, `0x80250E70`, `0x806A4110`, `0x80ACC8F0`, `0x80B00FC0`,
    `0x807675A0`, `0x80A564A0`.
  - Seen by the readers and NOT changed: `0x8021A23C`, `0x8021AAD8` and `0x80174300` compute a slot address
    in 64 bits where the original wraps at 32; `0x801F44C0` runs a second compare the original skips;
    `0x80213C14` and `0x80213FDC` read a callback after `0x80217DE4` that the original loads at entry.
- **2026-12-27, Claude (mothy), branch `mothy/staging`, on `0e067484`: READ AGAINST THE LISTING, NOT BUILT.**
  This PC could not build the `nsmbw` crate tonight (it needs about 8 GB, its user was working), so nothing
  here was compiled, diff-tested or gated: TRI-BEAST offered to do that. A second reader checked every
  behaviour change against the revision 1 listing (46 functions, 0 wrong, 0 unproven).
  - Six listing fixes: `0x80031FA0` (both landing-smoke probes at `y - 8.0`), `0x8014B670` (`>> 16`, and
    `+0x320 = 0.0`, `+0x324 = 20.0`, `+0x1030 = 31.0`, `+0xD4 = 15.5`; it has no adapter yet), `0x80052900`
    (mask `0x18000000`), `0x80047F10` (probe point `x, y + 4.0, z` at `sp+0xC`, compare false on NaN),
    `0x807BF930`/`0x807BFE20` (`0x3D4CCCCC`). The first commit's title says eight; the two ice-ball ones
    were already in `874ed6b6`.
  - `0x800C9F90` calls `0x80006780` first. `0x801AF5D0` is `OSFatal`, not a `blr` (Ghidra split its first
    instruction off); its body `0x801AF5D4` compares the deadline signed. The adapter still calls the empty
    placeholder.
  - "pass" with suspect states in `diff-test` can hide real errors. Lane s1 (71 `main.dol` bodies,
    `0x80031370`..`0x80213A3C`): 19 fixes here, among them the missing `extsb` on the player number after
    `lbz 0x38D` (`0x8011A800`, `0x80129220`, `0x80128B00`, `0x8012BBA0`, `0x8012FCF0`, `0x8013D140`,
    `0x8013D230`, `0x8013E000`, `0x80138A90`), `0x80033310` (`"walk"`), `0x80194C50` (argument of `0x802667D0`),
    `0x8020FE8C` (calls `0x80212648`), `0x801D97D0` (context in `r4`), `fctiwz` of NaN in `0x8006E720` and
    `0x800C18B0`. Several hunks only pass a leftover register so the test's argument compare matches.
  - To check after the build: `--only` on the addresses above with 40 seeds, then the 1-1 gate.
- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 39:**
  - `0x80096D60`: `0x8016C890` sets only r3..r7 and passes r9/r10 on to `0x8016CAB0`; in the original r8..r10 are what
    the second `0x800582F0` left. The body now forwards `call_registers(..).r5_r10[3..6]`, the same pattern as
    `0x80159630` in R35. It also stores `point.x` before the second call, as the listing does. `diff-test` passes
    (default seed and seeds 1..4), but its call log shows only r3..r5, so whether this cures the World 1-1 x
    1245.5 vs 1236.74 needs a replay. Note: about 77 other `src/` call sites reach `0x8016C890` with plain `callN`.
  - `0x8029D340`: compared op by op against `main.dol` with nothing found: prologue (matrix copy, bias words,
    projection dispatch, z>=0 arm), roll (`fres` + Newton), extent and axis select, spin angles, rotated arm
    (every fmuls/fadds and store), flat arm (every ps op traced lane by lane), GX emits, begin/next walk. Frames
    (`frame_base`) and `GuestLocal` read-back are correct. Next step: dump the bad quad (node address, arm,
    `node+0x30..0xB4`, `r1+0x24..0x50` / `r1+0xB0..0xDC`) on both sides.
- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 38:**
  - **`0x80123D70`** (`da_ice_ball_waterline_check`): the four splash calls (`0x80123E60` x2, `0x80123F30`,
    `0x80123FF0`) now run inside `platform::in_frame`, so their `at_frame` locals sit one frame lower, as after the
    original's `bl`. `diff-test --only` passes for all four with the default seed and seeds 1..5. No other `src/`
    caller of the splash bodies exists.
  - `0x8028FEA0` (`nw4r_ef_cross_check_cylinder`): every cap-arm divide now reloads `delta.y`, as the listing does
    (`lfs f0,4(r28)` at `0x802900C0/0x802901A4/0x802902B8/0x8029039C`). The `alias` status remains on the default
    seed (seeds 1..5 pass): the overlapping run is `r3 == r4` (matrix == state) and differs at `sample.y`
    (`0xBF800001` vs `0xBF7FFFFE`, which looks like the `state+0x2C & 2` mirror arm). Neither pointer is written
    before `0x801C1160`, so it is value-driven. Still open.
- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 37:**
  - **`0x800D5790` fixed:** the original leaves the caller's `r5` (joint index 4/7, 0x11, 0x0B, ...) untouched for the
    `+0x50` virtual; the Rust body went through `call2` and dropped it. `d_py_mdl_base_get_joint_pos(object, out, joint)`
    now forwards `gprs[5]`, the buffer is the original's `r1+0x18` (`at_frame_unwritten`), and the three values are
    also stored back to `r1+0x08`. This is the likely root cause of the `0x80096D60` x 1245.5 vs 1236.74 replay
    mismatch. `diff-test --only 0x800d5790,0x800582f0,0x80096d60` passes with seeds 1..3.
  - `0x8029D340` audit: `0x8029BAB0` matches the listing and emits only zero bytes, so it cannot write `0xCDF0CF0D`.
    The rotated arm was re-checked op by op. Every hooked callee passes diff-test (seeds 1..3), including the
    `0x8029B340` subtree. The callee adapters forward every argument register their listings read. Still open:
    waiting on the C3 `fifo_writer` diagnostics.
  - `0x80135220` (lead): its `+0x5C` model call sets f1/f2 but not f3, so f3 is whatever `0x8012E5A0`'s chain left
    behind; that matches only while `0x8012E5A0` runs as guest code. A fix needs FPR leftovers in `GuestCallResult`
    (hle-os lane). No change made.
- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 35:** five live Power-Up / boss SG mismatches,
  all passing in a local debug `diff-test --only` (plus `0x80187710`, `0x8019E4C0` re-checked):
  - **`GuestCallResult` now has `r5_r10: [u32; 6]`** (`crates/guest-cpu`): filled from the CPU in `hle-os` (shadow and
    live call paths, DC-range closed forms) and `diff-test` (`call_from_rust`; a stubbed call reports the same
    `0xDEAD_0000 | reg << 8 | call` sentinels the original side sees). `cargo test -p guest-cpu -p hle-os` passes.
  - `0x80159630`: `0x8016C890` gets the r8..r10 that `0x800B37E0` leaves (`call_registers(..).r5_r10`).
  - `0x8013DE40`, `0x8013C5F0`, `0x8013C660`: the `bl` helpers (`0x8013D7E0`, `0x8013C520`, `0x8013D140`) now run in
    `in_frame`, so their callees sit one frame lower (the 0x10 stack delta).
  - `0x80024A70`: `0x80064A30` gets the other actor's x in f1 and this actor's in f2 (they were swapped).
  - `0x80030010`: the `+0x764 == 1` arm subtracts `r2-0x7BD8`, otherwise `r2-0x7BDC` (swapped); the record at
    `r1+0x20` ends in eight `r2-0x7C14` words, and the two stack copies at `r1+8`/`r1+0x14` are written.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 34:**
  - **`0x80187710` passes** (the last non-asm `diff-test` FAIL): the prologue's `stw r0,0x194(r1)` saves LR in the caller's
    frame (entry `sp+4`), and cell 7's indexed UV load (`lfsx f1,r5,r9` with `rec[9] = 99`) reads that word. The Rust never
    stored LR there, so u9 was 0 and `b1/(db*u9)` gave -inf at row slot 99 where the original kept 253.0. The
    `nx_80187710` adapter now calls `crate::spill_caller_lr(gprs)` first (hand-wired in `generated_extra.rs`).
  - **`0x8013F350` passes** (live boss SG, 16.0 vs 0.0): the ride model's `+0x5C` virtual also gets `f3 = 0.0`
    (`lfs f3,-0x5928(r2)`); the Rust left f3 as it was. The three dead stack spills (`r1+0x20/0xC/0x1C`) are written too.
  - Not done: `0x80159630` (its `0x8016C890` call sees the r8..r10 that `0x800B37E0` leaves; `GuestCallResult` has no
    r8, so this needs r5..r10 results from `call_registers`), `0x8013C5F0`.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 33:**
  - `0x80187710` still FAIL. Findings: r1 is `0x816FFE70` in the failing state, so `0x81700114` is `rows (r1+0x118) +
    4*99` - a `stfsx` row store whose index is a glyph-record byte (`rec[8]`/`rec[9]` + 0..6). The per-cell store order
    and index arithmetic in `window8_rows` template 0 match the listing; the open question is which later cell/template
    writes slot 99 with -inf (a `fdivs` by zero) where the original keeps the 253.0 `o8` value.
  - Live bonuses (pass locally): `0x80123F30` and sibling `0x80123FF0` (the tint is `lfs f0,-0x59E0(r2)` = 0.6, not
    the 1.0 at `-0x59E4`; `0x80123E60` really uses `-0x59E4`), locals at `r1+0x28/8/0x10`; `0x80095520` (`b 0x800954D0`
    thunk now calls by address, so the callee keeps its own frame).

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 32:**
  - **`0x8029D340` (World 1-1 replay `fifo_diff=@0x1DA`)**: the rotated-quad arm never stored the corner's y
    (`stfs f28,0x34(r1)` at `0x8029D9AC`), so every vertex y read stale stack. Now stored; the `stfd` doubles at
    `+0x160`/`+0x168` are written too. (`diff-test` covers only 13/52 branches here; confirm in the next replay.)
  - **`0x801769B0` (`HomeButton::calc`) passes**: the per-player `+0x210` test is `bc 4,1` (only `> 0` counts down), so
    a NaN takes the `+0x220` arm; the Rust's `<= 0` form sent NaN into the countdown and the motor stop.
  - **`0x800ACC20` passes** (live Phase 2 bonus): the clip is looked up with the `+4` word just tested
    (`lwz r4,0x4(r4)`), not `+0`; result word at `r1+8`, transform at `r1+0xC`.
  - Still failing: `0x80187710` only.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 31:**
  - **`0x80021C80` passes** (siblings `0x80021BD0`/`0x80021EA0`/`0x80021F50` still pass): two causes. (1) r26 (the slot)
    is set only by the first loop, so when it runs no pass the second loop starts from the caller's r26: new
    `multi_yossy_set_with_gprs` (hand-wired adapter in `generated.rs`, like the `0x80187710` one). (2) My round-23
    "r21 = last parameter word" was wrong: `mr r21,r25` at `0x80021D84` leaves the loop index, so the second loop's
    table index is `last index + 1` again.
  - `0x80187710`: prologue `-1` words at `r1+0x108..+0x117` and the `0x802F5EC0` pair at `r1+0x100` added; the eight-cell
    colour block is no longer re-filled per cell. Still FAIL (`r1+0x114`-ish word 253.0 vs -inf before call 23).
  - `0x801769B0` not changed.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 30:**
  - **`0x80079E80` passes** (local debug `diff-test --only`): the `+0xAC`/`+0xB0` window clamps are
    `if v < lo {lo} else if v > hi {hi}` (`bc 4,0`/`bc 4,1`), so a NaN stays; the Rust's `lo <= v` form sent NaN to `lo`.
  - **`0x8028FEA0` FAIL -> `alias`** (fails only when pointer arguments overlap): the "3 ulp" was the `-1` cap arms'
    mirror offset: all four cap arms load `+FLT_EPSILON` (`lfs f3,-0x4450(r2)`) and add it to the hit y; the Rust
    subtracted it in the `-1` arms. Candidates now sit at the original's `r1+0x44/0x38/0x2C/0x20/0x14`, basis at `r1+8`.
  - `0x80021C80`: first loop calls `0x80021B30` by address; still FAIL (second-loop slot). `0x80187710` (stack word
    `0x81700114` 253.0 vs -inf before call 23, outside the 0x190 frame) and `0x801769B0` not changed.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 29:** final four, none closed yet.
  - `GuestCallResult` was not extended: neither "leftover register" lead holds. `0x8017E920` never reads r5
    (`0x801C4070` writes it first), and `0x801C1160`'s only f6 read is `ps_sum0 f6,f5,f6,f5`, whose `c` operand
    only feeds `d.ps1`. The checker's liveness (`crates/diff-test/src/image.rs` `registers`) now treats `ps_sum0`'s
    `c` as unread in slot 0 (exact, not a relaxation: the compared value is slot 0); `diff-test` tests pass.
  - `0x8028FEA0`: `segment_lerp` now loads all six components before storing (listing order). Still FAIL: the
    first sample's z differs by 2-3 ulp (`0xBF7FFFFE` vs `0xBF800001`) before the first `0x801C1160` call; the
    formulas, constants and `fmadds` operand order all match the listing, so the open question is the rounding.
  - `0x80187710`: the difference is a stack word above the frame (`0x81700114`, 253.0 vs -inf) before call 23, not
    a register. `0x80079E80`, `0x801769B0`: not changed this round.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 28:**
  - `diff-test` final five: **`0x802D9670` passes** (output word at `r1+8`; the target reloaded before each store,
    both descriptor halfwords loaded before the `+4` store). Still failing: `0x80079E80` (signed point compare and a
    wrapping add fixed; the `+0xC4` axis switch / `+0x8FE88`/`+0x8FE8C` stores and the NaN-sense compares after
    `0x8007A558` still differ), `0x80187710` and `0x8028FEA0` (the next call reads a leftover r5 / f6 that
    `GuestCallResult` cannot forward; needs r5/f-register results from `call_registers`), `0x801769B0`.
  - Live replay targets (all pass locally): `0x80096D60` (ankle vectors via `bl 0x800582F0` by address),
    `0x80048C70` (`0x8004CB30` by address), `0x8008FC40` and `0x8008FC80` (`0x8008F9F0` by address; it builds its
    path buffer on its own frame). `0x808D5930` (REL, runtime address) not located.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 27:** 8 of the final 13 pass in a local debug
  `diff-test --only`: `0x8014C410`, `0x80130C10`, `0x80128370` (leftover-r4 chains through every r3-only call; helpers
  by address), `0x800A0A30` (NaN: 1 unless `speed.x >= limit`), `0x8004BC80` (all rate arms follow `bc 4,0`, NaN
  takes `>=`), `0x8004F480` (`0x8004E290` by address; the selector's interface and the stage slot are loaded only
  in the arms that use them), `0x802B60B0`/`0x802B5330` (`scan_slot_105`: 32-bit bounds and a counted
  `(end+15-start)>>4` loop; `0x802B5500`/`0x802B51C0`/`0x802B5CC0` still pass). Left (5): `0x801769B0`,
  `0x80079E80`, `0x80187710`, `0x8028FEA0`, `0x802D9670`.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 26:** 8 more v29 DOL bodies pass in a local
  debug `diff-test --only`: `0x80060F20` (`0x80162D00` by address; the "taken" bytes are the original's `r1+8` word,
  written with `stbx` at any index), `0x80233EC0`, `0x800393A0` (callees by address; `+0x134` stored twice and
  reloaded as the listing does), `0x8009F840` (`0x80064A30` by address; point copies at `r1+8`/`r1+0x10`),
  `0x800D6F40` (copies at `r1+0x10`/`+0x1C`/`+8`; `0x800D56F0` by address), `0x801E6BE0`, `0x801E8850`,
  `0x801E8DD0` (`rlwinm rX,r3,2,22,29`: the KPAD control table is indexed by the channel's low byte; ~50 other
  `kpad_control(channel)` callers may need the same mask). Still failing (~13): `0x8004F480`, `0x801769B0`,
  `0x802B5330`, `0x802B60B0`, `0x80079E80`, `0x800A0A30`, `0x80187710`, `0x8028FEA0`, `0x802D9670`, `0x8004BC80`,
  `0x8014C410`, `0x80130C10`, `0x80128370`.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 25:**
  - **World 1-1 replay `0x80096710`** (and its siblings `0x80096720`, `0x80096760`): each ends in `b 0x800967A0`, whose
    `0x10` frame the Rust skipped; `c243_shared_tail` now runs in `in_frame(0x800967A0, ...)` (the `0x10` stack delta).
  - **Leftover r4 class** (`diff-test`: "call N to X: r4 is <stub r4>, Rust passes <entry r4>"): where the listing sets
    only r3 before a call, the callee sees the r4 the previous call left. Fixed by forwarding the previous
    `call_registers(..).r4`: `0x8001F800`, `0x8001F900`, `0x80023CC0`, `0x8002AFD0`, `0x801526D0` (all pass locally).
    `0x8014C410` and `0x80130C10` are the same class with longer chains (not done).
  - Still open from the v29 list (~21): see the round 25 report.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 24:** v29 backlog. Passing in a local debug
  `diff-test --only` (14):
  - REL (all 6): `0x806E3970` (clear loop compares/counts on 32-bit addresses), `0x806F1E10`/`0x806F1EA0`
    (callees by address; `unk_394 - 1` wraps), `0x80A06080` (bottom-tested loop on 32-bit addresses; was a runaway),
    `0x80A107B0` (callee by address), `0x80B1A860` (all locals at the original's frame; tail callee by address).
  - DOL (8): `0x80098CB0`, `0x80152A00`, `0x801DAEC0`, `0x802167AC`, `0x802CA880` (callees by address; `0x802CA880`
    also loads before stores), `0x80126310` (NaN: only `limit < speed` resets; `fmuls`), `0x80160300` (`snprintf`
    by address into `r1+8`), `0x80250230` (`0x80242A40` by address into `r1+0x20`; relocated-address test).
  - Still failing: `0x8004BC80` (callees by address and NaN arms fixed; a local at call 2 and a 7-vs-4 call count
    remain), `0x801E8DD0` (memory before `0x801E74C0` differs).

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 23:** burn-down of the exposed v28 regressions.
  Passing in a local debug `diff-test --only` after this round (11): `0x800775A0`, `0x80095C20`, `0x8008A060`,
  `0x801938C0` (bodies now call their `bl` targets by address; `0x801938C0` also reloads the window and does the two
  `+0x1C` read-modify-writes separately), `0x800D8850` (no null test of the player slot before `lbz 0x55`),
  `0x801170B0` (callees by address; array reloaded per cell; each field stored when known, `+8` reloaded for the inset),
  `0x802B51C0` (slots cleared before `stw 0x18`, per-element `cmpwi` on the stepped pointer), `0x802CAD00` (all loads
  before the stores), `0x8024D900` (pairwise copy order, flags loaded after the first pair), `0x80695760` (NaN:
  each test returns unless the strict compare holds), `0x80AFA3F0` (`slw`: shifts 32..63 give 0; 133 other
  `wrapping_shl` sites may share this). Still failing: `0x80021C80` (loop-count from the second `0x8005FB00` call, the
  r21 table index and the sound slot fixed; the second-loop Yoshi slot is still off by one), `0x80A06080`,
  `0x80060F20`, `0x80233EC0` (runaway loops), and the rest of the round-21 list.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 22:** the two live World 1-1 lockstep
  mismatches from `bin-v28` `LOCKSTEP_REPLAY=1`, read in `main.dol`:
  - **`0x8029D340`** (`draw_material_quads_8029d340`, GX FIFO bytes differ): three bugs in the flat-quad arm
    (`0x8029DB04..0x8029DBC8`): `psq_l f1,0xB4(r18),1,0` loads `(z, 1.0)`, so each row adds its translation
    (`m*3 * 1.0`, the Rust used `0.0`); `ps_madds0 f26,f25,f27,f14` adds the transformed `(row0, row1)`, not the
    corner sum term (the Rust never used row0/row1); and f20 is column 1's length, f21 column 0's, with
    `ps_merge01` giving `(sin*l1, -cos*l1)`. `diff-test` covers only 13/52 branches here, so it passes before and
    after; check it in the next live replay.
  - **`0x80096D60`** (`spawn_hit_effect_80096d60`): the two ankle vectors and the effect position are the original's
    `r1+0x14`, `r1+8`, `r1+0x20` (`at_frame_unwritten`); they were arena locals, so `0x8016C890` saw other addresses.
  - Priority-2 list (47) not worked this round. `cargo check -j 4 -p native-hooks -p diff-test` passed.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 21:** the 51 v28 regressions left after round 20.
  - Systemic: the 40 local vtable-slot helper loads (`read_u32(vtable + slot)` and similar, in `game/`, `rel_hand/`,
    `resource/archive.rs`, `subsystems/`, `render/geometry.rs`) and the 5 `other + OFFSET_VPTR` / `vtable + 0x6C` reads in
    `game/stage.rs` wrap at 32 bits. ~2,600 inline `read_u32(vtable + 0x..)` sites are NOT converted (each would let more
    fuzz states run and expose more, as `d77e255d` did).
  - `crates/diff-test/src/test.rs`: the variadic-callee probe used `x.target + i * 4` (overflow panic in debug builds
    on a garbage virtual pointer); now `wrapping_add`.
  - Fixed and passing in a local debug `diff-test`: `0x80029C20`, `0x8018A5E0` (`ut_list_append`: the tail, link offset
    and count are reloaded where the listing reloads them), `0x80AE6D70` (NaN: `!(v >= 0)`), `0x80685DB0` (the
    `+0x4D4`/`+0x4E0`/`+0x458` member null tests; `owned - 0x10` wrapped).
  - Still FAIL/suspect (47): see the round 21 report; many are bodies that inline a callee in Rust and then differ in
    it ("original makes N calls, Rust 0"), or more NaN / aliasing / `addic.` cases. Several former debug crashes now
    run further and show their next difference.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 20:** the 62 bodies that went `FAIL`/`suspect`
  in v28 after `d77e255d` (32-bit layout views). **Case B:** `ea()`/`ea_index()` are right; fuzz states that used to
  panic ("leaves 32 bits", counted `invalid`) now run and show real bugs in the bodies. Fixed (all pass in a local
  debug `diff-test --only`):
  - `0x800D1F80`: `fcmpo`/`cror 2,0,2` returns 0 for anything but `<= lower` (NaN included); the Rust had `> lower`.
  - `0x80021EA0` + 4 siblings in `block_base.rs`: `rlwinm rX,mode,4,0,27` masks `0xFFFFFFF0`, not `0x0FFFFFFF`.
  - `0x800D0100`: `+0x9` and `found+0xD` are reloaded after the `+0x14` store and the calls.
  - 8 destructors (`0x80034D40 0x80157960 0x806708E0 0x80672390 0x806A6230 0x80A574C0 0x80AC7C70 0x80B0B020`):
    the `addic.`/`beq` member-address null test (`this + off` wrapping to 0) was dropped or done in `usize`; new
    `platform::member_addr_nonzero(base, off)`. ~170 more `x + 0x.. != 0` usize tests remain in `src/` (same class).
  - `0x80029C20`: the s16 table is indexed by the class's low byte (`rlwinm r0,r3,1,23,30`); `ui::lyt::vtable_method`
    now wraps both loads. Still crashes in a debug build (an overflow check elsewhere).
  - Left: 30 FAIL / 9 suspect / 10 crash / 2 timeout in the debug build (crash/timeout may be debug-only overflow
    checks and speed). Several are again `usize` address math outside the views (the ~57 local `vtable_method`/`vcall`
    helpers, `x + off != 0` tests).

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 19:**
  - **Layout views wrap at 32 bits:** `tools/gen-layout-views.mjs` now emits `ea(self.addr, OFF)` /
    `ea_index(self.addr, OFF, index, stride)` (`u32` `wrapping_add`/`wrapping_mul`, then `as usize`) and
    `self.addr.wrapping_add(OFF as u32)` for sub-views, as PowerPC effective addresses wrap. `src/game/layouts.rs`
    regenerated (~83k accessor lines; no other change). The generator also now reproduces the test names that
    `eb691cf0` renamed by hand (the first of two colliding names gets `_view`), so a rerun gives the committed file.
    This is the cause of the 8 "address arithmetic leaves 32 bits" `untested` bodies from round 18.
  - **`0x8019E4C0`:** state 1 now calls `0x8019E2E0` and `0x8019E6F0` through `platform::call1`, as the listing's
    `bl`s do, so both sides show the same call list (was the only `suspect`).
  - `cargo check -j 4 -p native-hooks -p diff-test` passed; not re-run in `diff-test` here (v28 on 32GBULTRA7).

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 18:** `diff-test` suspect/untested sweep.
  - **`0x8019E4C0` suspect:** not a wrong call target. The Rust runs `0x8019E2E0`/`0x8019E6F0` as Rust, so its
    guest-call list shows their callees; `diff-test` then runs them for real, reaches `0x8027FC50` ("takes a local"),
    and on every state-1 seed the original faults on the seed's garbage stream pointer (`manager+0x910`), so the
    discrepancy is never cleared. Fixed on the way: the two stream handles in `0x8019E6F0` and `0x8019E800` were
    arena locals; they are the original's `r1+0xC`/`r1+8` now (`at_frame`), confirmed in a local `--only` run
    (`0x816FFFDC`/`0x816FFFD8` on both sides). Still `suspect`.
  - **The 8 "address arithmetic leaves 32 bits" bodies** (`0x800D3380 0x80164460 0x80174E10 0x80745550 0x8075C6F0
    0x80761510 0x807955D0 0x80A580B0`): all from the layout views in `src/game/layouts.rs`, not the bodies:
    `self.addr as usize + Self::OFFSET_X` does not wrap where the original's D-form load does, and a stubbed callee
    returning e.g. `0xFFFFFFFC` sends `+0x4`/`+0x8` past `u32`. Dozens of sites per body (backtraces from a debug
    `diff-test`). The real fix is one generator change (`tools/gen-layout-views.mjs`: emit
    `self.addr.wrapping_add(OFF as u32) as usize`, and the same for `index * stride`) plus a regeneration of
    ~80,800 accessor lines; not done, it touches every lane's `layouts.rs` and needs scheduling.
  - `cargo check -j 4 -p native-hooks -p diff-test` passed.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 17:** three `bin-v26` Phase 2 mismatches
  (`areas98` + `boot-menus`), each read in the listing:
  - **`0x80A176D0` (runtime `0x809BA390`, big pile right init):** the texture-SRT frame is `lfs f1,0x50(r31)`
    = `0x80B2B2E8` (`1.0`), not the block's first float (`16.0`) as in the left variant.
  - **`0x800E6090` (`setScissorCursorX`):** the font's `+0x48` virtual gets `r4` = the current character; the
    Rust's `call1` left `r4` = the entry `PrintContext*` (`0x...F5C4` landed in the font's cache). Now
    `call2(..., holder, mode)`, and the cursor is re-read each pass as the listing does.
  - **`0x801BA800` (`CompleteTransfer`):** the reported diff is a checker artifact: the body reads SI MMIO
    (`0xCD006434`/`6438`), which the shadow serves as 0 (it is in neither `MMIO_READ_DELEGATE` nor
    `MMIO_SNAPSHOT`), so the body saw no `COMERR` and took the success branch. Needs an `hle-os` listing.
    Fixed while there: with no active channel the original returns the entry SISR word (`r31`); the Rust
    did a second SISR read.
  - `cargo check -j 4 -p native-hooks -p diff-test` passed.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 16:** the five live World 1-1 lockstep
  mismatches from `bin-v26` `NSMBW_RUST_LOCKSTEP_REPLAY=1` (excluding `0x8026C210`, C3's), each read in `main.dol`:
  - **`0x8005B810`** (`stopBgmGoalDemo`, tail `b 0x8019BD20`) and the same call in `da_py_mng_stop_star_bgm`:
    the Rust called `clear_scene_state_bit_8019bd20` outside `in_frame(0x8019BD20, ...)`, so its callees ran
    `0x10` too high (the `0x8043F9D0` vs `0x8043F9C0` saved r1).
  - **`0x801F44C0`** (`WUDiRegisterDevice`): the `{0x00D9, pad, 0x80345FB8}` block is built at `sp+0x10` and
    copied by word to `sp+8`; the pad halfword is stack leftovers. Now `at_frame_unwritten(8, [0; 0x10])`
    with the same copy.
  - **`0x801E6BE0`** (`WPADiHIDParser`): the report handlers' variadic debug print `0x801EA8F0` spills r3..r10,
    so the call now also passes r6 = `0x80343E90` (table base) and, after the `memset`, r7 = 0.
  - **`0x800F74A0`**: the child's deleting destructor `+0x08` got no `r4 = 1` (`call1`), so it was not freed.
  - **`0x800CEC10`** (`dNandThread_c::__ct`) **not fixed, needs `crates/hle-os`**: its prologue is the aligned
    `rlwinm r11,r1,0,27,31 / subfic r11,r11,-16352 / stwux r1,r1,r11`, and `prologue::frame_size` has no
    entry `r1`, so it returns 0; the body's callees and the `0x3FC0` image do not land at `sp' = sp-(0x3FE0+(sp&31))`
    and `sp'+0x20`. Fix: seed `gpr[1]` with the entry `sp` in `original_frame`, then make the image
    `GuestLocal::at_frame(0x20, ...)` (not before: with a 0 frame that would write above `sp`).
  - `cargo check -j 4 -p native-hooks -p diff-test` passed.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 14:** the four live lockstep mismatches from DenPC's
  `p2-tier4-boot-menus` sweep (`runs/p2-tier4-boot-menus/*.log`), each read in `main.dol`:
  - **`0x801FEEC0`** (BTA HH device event): on the tag-11 path, the original also stores the scratch handle
    byte to the event's `+7` (`stb r4,0x17(r1)` at `0x801FEF4C`); the Rust left it at `0xFF`.
  - **`0x800E6090`** (`TagProcessor_c::setScissorCursorX`): the `0x64`-byte char-writer copy is at the original's
    `r1+8`, the address `0x802307E0` tears down. It was an arena local; it now uses `at_frame(8, ...)`.
  - **`0x801734E0`** (`homebutton::Controller::connect`): this frameless `b 0x801741B0` runs the speaker connect
    inside `0x801741B0`'s `0x10` frame, so `remote_spk_connect` now runs in `in_frame(0x801741B0, ...)`.
    `WPADControlSpeaker`'s queued command had recorded a different stack.
  - **`0x80217DE4`** (`l2cu_release_ccb`): the timer arm `0x801FA320(lcb + 0x10, 2, timeout)` gets the timeout
    in `r5` (`rlwinm r5,r3,0,16,31`); the Rust passed 0.
  - `cargo check -p native-hooks -p diff-test` passed.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 13:** the eight 1-seed v25 `FAIL`s, replayed with
  `bin-v25/diff-test.exe --only`.
  - **LR seen by the Rust side:** `run_original` enters the original with `lr = RETURN` (`0xCAFE0000`), but
    `run_rust` published the entry state's LR, which is 0. `run_rust` now publishes `lr = RETURN`. Each address's
    status:
    - `0x80C0F5C0`, `0x80C19810`: the indexed load at `r1+8` reaches the LR word at entry `sp+4` (`0xCAFE0000`
      vs 0). Fixed by the harness change.
    - `0x8014A660`: its `_with_lr` vtable read faulted on LR 0. Fixed by the harness change.
    - `0x802ECCB4`, `0x802B0680`: their context or LR-slot stores use the entry LR. Expected to clear as well;
      only a v26 run will confirm.
  - **`0x80A715E0`/`0x80A71700`:** the frame walk's index 23 reads the caller's LR word at `r1+0x64`; the
    adapters now spill it too (`spill_caller_lr`).
  - **`0x80154F60`:** when the player is non-null, `lbz r23,0x349(r29)` (`0x80155600`) replaces the `+0x120F`
    rider byte for every later `r23` use (the `0x190` row at `0x80155AC4`, the `0x2200` row at `0x80156098`).
    The Rust now does the same.
  - **diff-test diagnostic:** with `--only`, each stubbed call keeps the written words
    (`Machine::record_writes`, `Call::written`), and "memory written before it differs" now names the first
    differing address. Off in full runs. Meant for `0x80187710` with v26.
  - `cargo check -p native-hooks -p diff-test` passed.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 12:** merged `codex-e1-perf` (`da47b577`: HID2,
  WPAR and GQR0..7 in the hook-entry registers). Then:
  - `0x801A9C90` (`PPCMfwpar`) returns `hook_entry_wpar()` and is now `Kind::Word`; it was registered `Void`.
  - `0x801ACDB0` (`OSSaveContext`) gets a portable `os_save_context_from`, checked against `main.dol`:
    `r13..r31` at `+0x34`, GQR1..7 at `+0x1A8`, CR/LR/CTR/XER at `+0x80..+0x8C`, LR and MSR at
    `+0x198`/`+0x19C`, `r1`/`r2` at `+0x4`/`+0x8`, `1` at `+0xC`; it returns 0. It stores no FPR and no
    HID2.
  - `0x801ACC00` and `0x801AD3B0` now test the entry HID2.PSE (`0x2000_0000`) instead of assuming it.
  - `cargo check -p native-hooks -p diff-test` passed on TRI-BEAST.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 11:** the last DOL `FAIL`s of v24, each read in
  `main.dol`.
  - **Fixed:**
    - `0x801A9C20` (`PPCMffpscr`) returns `hook_entry_fpscr()`.
    - `0x801ACC00` (`OSSaveFPUContext`) and `0x801AD3B0` (`OSFillFPUContext`) have portable
      `os_*_fpu_context_from` versions, built from `fprs` and the entry FPSCR: `f0..f31` at `+0x90`, `mffs` at
      `+0x190`, and `psq_st` pairs at `+0x1C8`. HID2.PSE is taken as set: `__OSPSInit` sets it and no later
      HID2 write clears it. GQR0 is 0. `0x801AD3B0` refuses unless MSR[FP] is already set at entry, because a
      native body cannot write the MSR.
    - `0x80276F50` was a harness artifact: the stub's `r7` sentinel (`0xDEAD0701`) reached the original's
      `sth r7`, but the real `0x80283A60` never touches `r7`. diff-test now offers the stubbed call as a
      run-for-real candidate when the original's differing word holds a sentinel half.
  - **Not emulatable from a native body:** these write SPRs/FPSCR/MSR, read SPRs `hook_entry` does not carry, or
    switch stacks.
    - SPR writes: `0x801A9B80` (DEC), `0x801A9BC0`..`0x801A9C10` (MMCR0/1, PMC1..4), `0x801A9CA0` (WPAR)
    - FPSCR writes: `0x801A9C40` (`mtfsf`), `0x801A9CE0` (`mtfsb1`)
    - SPR read not in `hook_entry`: `0x801A9C90` (WPAR)
    - Locked-cache DMA: `0x801AC710`, `0x801AC740` (DMAU/DMAL)
    - FPR/FPSCR writes: `0x801ACAD0` (`OSLoadFPUContext`)
    - GQR1..7 reads: `0x801ACDB0` (`OSSaveContext`)
    - Stack switch plus a call into guest code: `0x8019F420`, `0x801ACF20`, `0x801ACF50`
  - **Open:** `0x80187710`. Finding its out-of-stack write needs a diff-test build that snapshots memory at
    each call.
  - `cargo check -p native-hooks -p diff-test` passed on TRI-BEAST.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 10:** merged `rust-nested-bodies` (`0f82415c`,
  which includes C3's `9223f977` hook-entry registers), then:
  - **`crates/diff-test`:** `Machine::run_rust` publishes the entry `hook_entry_regs()` around the body
    (`set_hook_entry`, then restores the outer value). `Machine::frame` uses `hle_os::prologue::frame_size`, so
    `stwux` frames are sized as in the live runtime.
  - **Eight special-register adapters**, each checked against `main.dol` or the REL ELFs:
    - `0x80C0F5C0`, `0x80C19810`: the caller's LR goes to entry `sp+4` (new `spill_caller_lr`).
    - `0x802B0680`, `0x8014A660`: `_with_lr(hook_entry_lr())` (the LR slots are at `+0xE4` and `+0x14`).
    - `0x8018F640`: `f1..f8` are homed only when entry `cr` bit 6 (`0x0200_0000`) is set (`bc 4,6`).
    - `0x802EC1A0`: returns `hook_entry_msr()`.
    - `0x802ED6A4`: `read_fpscr_with_fpscr`.
    - `0x802ECCB4`: `trkswap_and_go_with_context` with the entry MSR, LR, CTR, XER, DAR and DSISR (still in
      `EXCLUDED` for the live game).
  - `trkswap_and_go_with_gprs` no longer has a caller; it was kept.
  - `cargo check -p native-hooks -p diff-test` passed on TRI-BEAST.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 9:** merged `rust-nested-bodies` (`db2928c0`), then
  worked the v24 diff-test targets, replaying each with `bin-v24/diff-test.exe --only`:
  - **`0x80A715E0` and `0x80A71700` (Wiggler):** the frame walk reads `r1+8+4*index` past its five-entry table. At
    index 18 it reaches the `stfd f31` slot at `+0x50`. A new `spill_saved_fpr` writes `f31` at `+0x50` and the
    `psq_st` pair at `+0x58`, next to the GPR spill.
  - **`0x80154F60` (`d_bg_gm_execute`):** the `+0x70` table lookup indexes past its 16 bytes into the
    prologue's save area. The adapter now spills `r20..r31` (`_savegpr_20` at `+0xA0`) and `f17..f31` (each
    `stfd`/`psq_st` pair from `+0xD0`).
  - **`0x802960F0` (`nw4r_ef_normalize`):** `ps_muls0` returns frA's NaN (the input component, quieted) before
    the scale's NaN. The Rust now checks the component first.
  - **`0x801FC574` (live lockstep mismatch):** the state byte is `r7` (`mr r30,r7` / `stb r30,0xA`), not
    `r4`. Fixed in the adapter.
  - **Unchanged:** `0x8019E4C0` (`suspect`). The original faults reading seeded memory once callees are run,
    so the seed cannot validate; not a Rust bug.
  - **Open:** `0x80187710`. Cell 4's stores match the listing, but a non-stack write before call 14 still
    differs, and finding it needs an instrumented diff-test.
  - **Type-checked:** `cargo check -p native-hooks -p diff-test` passed on TRI-BEAST (`32gbultra7` and `denpc`
    were busy).

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 8:** 21 adapter handoffs from W3, W4, W6,
  W10, W11, W12 and W13, each read in `main.dol` or the REL ELFs. Fixed:
  - **Returns:** `0x800BBDD0` returns its `f1` (`Kind::Float`). The hand adapters of `0x801EF8B0` and
    `0x801EFE60` are `HandKind::Word` and return the body's `r3`.
  - **Live registers:**
    - `0x80640EA0`: `_with_r27`
    - `0x801BBBD0`: `_with_r29`, with the context in `r4`
    - `0x802DFCB4`: radix from `r29:r28`, via `longlong2str_with_radix`
    - `0x80082BE0`: `_with_r25`
    - `0x8079BC10`: `_with_r30`
  - **Argument registers:**
    - `0x801AC840`: context in `r4`
    - `0x801ACAD0`: context in `r4`
    - `0x801ACC00`: context in `r5`
    - `0x801ACF50`: `r7`/`r8`
    - `0x802AD1A0`: `r3`, `r4`, `r6`
    - `0x802AD1D0`: `r3`, `r5`, `r6`
  - **Register-file entries:** `0x80187710` (`_with_gprs`, the `_savegpr_16` area at `+0x150`) and `0x802821E0`
    (`_with_fprs`).
  - **Callee-saved spills** (`spill_saved_gprs`):
    - `0x80A715E0` and `0x80A71700`: `r26..r31` at `+0x38` of the `0x60` frame
    - `0x80B1E6C0`: `r29..r31` at `+0x34`
    - `0x8079FA10`: `_savegpr_27`, so `r27..r31` at `+0x1C` (the handoff named only `r27..r29`)
    - `0x80781380`: `r31` at `+0x1C`
  - **Unchanged:** `0x800BC140`. Its `f1` at exit is whatever `0x801C0500` or the previous loop pass left,
    and it is a void node callback.
  - **Blocked for W2** (a native adapter receives only `gprs`/`fprs`; LR and CR are not exposed):
    `0x80C0F5C0`/`0x80C19810` (caller LR at entry `sp+4`), `0x802B0680` (`_with_lr`), `0x8014A660`
    (`_with_lr`), and `0x8018F640` (`cr & 0x0200_0000`).
  - **Open:** `0x80A715E0`/`0x80A71700` also save `f31` (`stfd` at `+0x50`, `psq_st` at `+0x58`), which is
    not yet spilled.
  - **Not built:** checked only with `rustfmt` on the changed hand adapters and `git diff --check`.

- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 7:** fast-forwarded to `rust-nested-bodies`
  (`c26d4112`). Then, each read in `main.dol`:
  - `0x8026A420` now takes `(this: usize, count: i32)` from `r3`/`r4`.
  - `0x801B06A0` is wired to `parse_string_w_with_r31` (`gprs[31]`, stored at `0x801B0824`).
  - The aligned `stwux` frames `0x800E0540`/`0C20`/`0D20`/`11D0` now get their back-chain word (new
    `write_aligned_back_chain`) and their spilled GPRs (`_savegpr_26`, the hand `r30`/`r31` stores, `_savegpr_25`).
  - `0x80230950`/`0B60`/`0D70` and `0x8022E3D0` take the prologue's `va_list`. The adapters build it with the
    new `lane_p107_with_full_va_list` (`r3..r10` and `f1..f8`), because no `bl` reaches these four and the
    CR is unknown.
  - `0x800C9DF0`: its only caller clears `cr1` bit 6, so it now homes only `r3..r10` at frame `+0x08` and the
    `va_list` at `+0x68`, and drops `fpr`.
  - `crates/diff-test`: the entry state now seeds GQR6 = `0x05070507` and GQR7 = `0x08070807` (set at
    `0x8025EF10..24`; for `0x80240240`/`0x802403C0`). Each stubbed call also records `cr1` bit 6. FP arguments
    to a variadic callee (one with `bc 4,6` in its prologue) are ignored when that bit was clear (`0x801E5460`).
  - Already wired by others and checked: `0x80268910` (`_with_r31`), `0x802E278C` (`_with_r0`) and
    `0x802E29D0` (`_with_divisor`, `r29`/`r28`).
  - **Blocked:** `0x802ECCB4` (`trkswap_and_go_with_context`), `0x802EC1A0` and `0x802ED6A4`. A native
    adapter only receives `gprs`/`fprs`; MSR, FPSCR, LR, CTR, XER, DAR and DSISR are not reachable without a
    `guest-cpu`/`hle-os` API. `0x801A9B20` (`PPCMfmsr`) is itself a native body, so calling it doesn't help.
  - **Open:** `original_frame` gives the four `stwux` bodies frame size 0, so guest calls made from them build
    frames just below the entry `sp`, over the original's save area and buffer.
  - **Not built:** checked only with `rustfmt` on the changed functions and `git diff --check`; `32gbultra7`
    was busy.

- **2026-12-27, W14** — The 18,699-PC list removed 18,697 active registrations
  (39,229 to 20,532). `0x801acdb0` was already excluded and `0x801ace30` is an SDK hook.
  Run `python tools/gen-showcase-courses.py GAME/files/Stage OUT --ids 20,57,147`
  outside the game tree with a new output directory outside the checkout. Copy one
  result over `files/Stage/01-01.arc` in a disposable extraction. The generator
  preserves the FST length. With `--course 1-1 --snap-to-sprites --snap-combat`
  a 566-field headless interpreter smoke visited four actors and granted two forms.
  Other rooms can require scripts, paths or parents. Isolate with `--cluster 1`.
  W2's `672129ce` enables cross-poll proofs with `NSMBW_RUST_LOCKSTEP_REPLAY=1`.
  W2 reported 235 of 1,416 targets validated and five failing comparisons in 1-1.
  Keep those failures open.
- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), coordinator, `bin-v20` (`4acda45c`):** merged the worker rounds
  and PlexPC patches made after v19. Gate on 32gbultra7 PASS: 98/98 RAM hashes, 13,216,297,630 instructions,
  39,229 switched, 52,843 validated, **0 failed**, 26,301 inconclusive. E1 SDK accounted run: 23,174 validated,
  0 failed; `0x801B24C0` still only inconclusive (fix is in the next build). The v19 `diff-test` figure of
  38,499 recorded below carried old passes over: a full run of v19 gives 38,226 / 39,291 (437 FAIL).
  The ledger's `rust_file` column is stale: map addresses to files through the native-hooks adapters.
- **2026-12-27, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 6:** merged `570ff1f0` (`9c9bc881`).
  Its conflicts in `src/player/player.rs` and `src/runtime/bt.rs` keep round 5's live `r4`/`va_list` forwarding.
  Then, each read in `main.dol` or the REL ELFs:
  - REL adapters wired to W3 R6's entries: `0x8061DC70` to `_with_r28` (`gprs[28]`), `0x80648060` to
    `_with_r29`, `0x806FB740` to `_with_r4` (full `gprs[4]`), and `0x80758880` to `_with_f30` (`fprs[30][0]`).
  - Callee-saved spills: a new `spill_saved_gprs` (`crates/native-hooks`) writes the caller's GPRs where the
    prologue stores them: `0x806B9740` `r27..r31` at `+0x1C` (`_savegpr_27`), `0x80AA0F90` `r30..r31` at
    `+0x18`, `0x80A80060` `r28..r31` at `+0x10`, and `0x80C0F5C0`/`0x80C19810` `r31` at `+0x1C`.
  - `0x800C9A60`: all 110 `bl` sites in the DOL and RELs clear `cr1` bit 6, so the original never homes
    `f1..f8`. The body now writes only `r3..r10` at frame `+0x08` and the `va_list` at `+0x68`
    (`at_frame`), and drops the `fpr` parameter. `lane_p107_with_va_list` likewise writes only the GPR half
    and drops `fprs`.
  - `0x8009FCE0` and `0x8003A5D0` return `1` (`Kind::Word`).
  - `0x8022EAF0`/`0x8022F010` take the prologue's `r1+0x68` `va_list`. The dummy `text_format_buffer` is
    removed.
  - Checked and unchanged: `0x80276F50` (`0x80283A60` is a leaf that never touches `r7`).
  - **Blocked:** `0x80626DB0`. Its `r6` for counters `25..36`/`38+` is what `0x800B3BE0` leaves, and
    `platform::call*` only returns `r3`/`r4`/`f1`, so this needs a runtime API in `guest-cpu`/`hle-os`.
  - **Not built or gated:** checked only with `rustfmt --check` on the changed functions and
    `git diff --check`.

- **2026-12-26, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 5:** W6 R6's handoffs (`#e9685c75`),
  each read in `main.dol`, on top of `3a019199`. `3db29b3e` is not merged here: a test merge conflicts in
  `src/resource/bres.rs`, `src/runtime/bt.rs` and `src/runtime/os.rs`, so the integrator must resolve those. W6 also
  rewrote the three `0x8022xxxx` text-writer signatures below. Fixed: `0x8022B6E0` and `0x8012FEF0` never write
  `r4`, so both virtual calls now get the caller's `gprs[4]` (`0x8012FEF0` used to pass the receiver).
  `0x8022DFB0`/`0x8022E1C0` are variadic: they now take `args`, and their adapters build the `r1+0x68` `va_list`
  through `lane_p107_with_va_list` (same layout). `0x8022E5B0` (the `v` form) takes the caller's `r6`
  `va_list`. A new `text_format_buffer_va` passes it to `0x802E15DC`; `0x8022EAF0`/`0x8022F010` still use the
  zeroed dummy (out of scope). `0x802DFA74` takes the live `r0` (`gprs[0]`) as the radix for an unknown
  conversion with a non-zero value; a zero value still uses `spec+0xC`, which the DOL reloads.
  `0x80132A80` takes the caller's `f31` (`fprs[31][0]`) for variants outside `0..2`, instead of `1.0`.
  Checked and unchanged: `0x802344E0`/`0x80234720` (no FP use; every callee and offset matches). **Not built
  or gated:** checked only with `rustfmt --check` on the changed functions and `git diff --check`.

- **2026-12-26, Claude (TRI-BEAST, WitherBlitz), coordinator, `bin-v19` (`6812a88a`):** took over from
  Antigravity (out of quota). Gate PASS: 98/98 RAM hashes, 13,216,297,630 instructions, 39,229 bodies switched,
  52,843 checks validated, **0 failed**, 26,301 inconclusive. E1 SDK accounted run: 0 failed, 107 of 108 called
  hooks validated. `diff-test` (cumulative): 38,499 / 39,291 pass, 277 FAIL (234 DOL, 43 REL), 158 suspect,
  350 untested, 5 alias, 2 timeout. Live scene sweeps on v18/v19 still report failed checks in `0x8008F380`,
  `0x800CA5C0` and `0x800E85A0`: these are open. Worker branches and the PlexPC patches after v19 are merged
  locally for v20 and not pushed until they pass the same gate.
- **2026-12-26, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 4:** checked against `main.dol`.
  `0x801BBBD0`: the adapter now passes `gprs[4]` (the interrupted `OSContext`, `mr r28,r4`), not the
  interrupt number in `r3`. `0x80250D40` now takes `r5`/`r6` and forwards `r3`-`r6` to `0x80254910`.
  `0x801D1230` and `0x801E5460` use no FP registers at all. `0x801E5460` did have an integer bug: the `+0x8A0`
  extension callback is now called with `(channel, status)` (`r4` is still the `0xFD`/`0xFC` status byte), not
  `channel` alone. The six variadic formatted-text hooks (`0x8018BDE0`, `0x8018BFE0`, `0x8018C1E0`,
  `0x8018E7A0`, `0x8018E9A0`, `0x8018EBA0`) passed a vararg register (`gprs[5]`, or `gprs[6]` for the
  rect forms) as the `va_list*`. They now go through the new `lane_p107_with_va_list`
  (`src/subsystems/r80180_801c0.rs`), which rebuilds the original save area (`r3..r10`, `f1..f8`) at
  frame `+0x08` and the `va_list` `{fixed << 24, entry sp + 8, frame+8}` at `+0x68` via `GuestLocal::at_frame`.
  `fixed` is 2 for width/height and 3 for rect. **Not built or gated:** checked only with `rustfmt --check`
  on the changed functions and `git diff --check`. DenPC needs `cargo check` and the gate.

- **2026-12-26, Claude (TRI-BEAST, WitherBlitz), `claude-adapters` round 3:** checked the 14 handed-off
  addresses from thread `#b432bdf9` against `main.dol`. Fixed seven. `0x80183A80` now forwards the full `r5`
  (`u32`) to slot `+0x38` and truncates only for `stb +0xCD`. The adapters of `0x8015D0F0` and `0x8015D750` now
  pass `gprs[5]`, not `gprs[4]`. `0x802B8600` is now the five-register parser `(counter r3, remaining r4, src r5,
  len r6, limit r7)`, and `lz_stream_decode` and the adapter were updated to match. `0x80067BA0` was a one-probe
  tail-call stub, but `4E800421` is `bctrl`: it is now the five-probe `+0x30` walk, then `0x80067C80`, then
  `0x8015F930`, returning `Kind::Word` (twin of `0x80041920`). `0x802BA800` now passes the heap in `r5` to
  `0x802B8CC0`. `0x8022B150` now forwards `r4`/`r5` to `0x80229E20`; it used to pass `(0, 0)`. Already correct
  in `1601335e`: `0x8001CE60`, `0x80196EB0`, `0x8019BA00`, and the four `lane_p67_refresh_pair` callers
  (`0x8026AC20`, `0x8026B750`, `0x8026C440`, `0x8026D200`), whose offsets and callees match. **Not built or
  gated** (no `cargo` on TRI-BEAST): checked only with `rustfmt --check` on the changed functions and
  `git diff --check`. DenPC needs to run `cargo check` and the rev-1 gate. The name
  `call_child_method_0c_80067ba0` is now misleading but was kept, to avoid churn in the rename ledger.

- **2026-12-26, Claude (TRI-BEAST, WitherBlitz), `claude-adapters`:** fixed the 24 handed-off signatures and
  adapters, each read in `main.dol` or the `rel-call0` ELFs (`fc7fdb13`, `27c8925a`). Floats: the
  `0x801680E0` setRate forwarders (`0x8078CDB0`, `0x80791070`, `0x80792A00`, `0x807939C0`, `0x807A1000`,
  `0x800D5D00`, `0x800FF120`) take `f1`. `0x800E4B50` and `0x802BE1E0`/`1F0`/`200` take `f1`/`f2`.
  `0x800C5080`/`52E0`/`5410` pass `f2` to `0x800C4F50`. `0x8066DAA0` takes `f1`. `0x80695580` takes `f1`, and
  its caller passes `dx`. `0x802C6A20`/`0x802C99F0` take `r4`, `r5` and `f1`. `0x80171680` takes `f1..f5` and
  writes both vertices to the FIFO. Registers: `0x80A207E0` reads its delta from `r4`. The adapters of
  `0x80AEC4E0`/`0x80AEEFA0` now pass `gprs[4]`, and so does `0x80078830`'s (`area`). `0x8004D210` passes the
  incoming `r4` to slot `+0x14`. **Not built or gated:** checked only with `rustfmt` parse and `git diff --check`.
  DenPC needs to run `cargo check` and the rev-1 gate. Open: `0x806956B0` (the twin of `0x80695580`) still
  drops `f1`. `0x8014E360` (`b 0x8004D210`) passes `0` for `r4`, because its adapter was not in scope; the base
  slot `0x802D7CE0` does not read `r4`.

- **2026-12-26, Codex:** audited all 38 REL wrong-return candidates on
  `nest-rel-returns`; 19 meaningful results now propagate through Rust and
  native adapters, and 19 false positives are listed in
  `docs/NESTED_BODIES.md`. Only type-checked: `cargo check -p native-hooks -j 2`
  passed; the rev-1 runtime gate remains pending. The branch is published
  separately and has not been merged.

- **2026-12-26, Codex (desktop), `desktop-unhooked-fixes`:** converted the ten requested raw-pointer
  bodies to `usize` guest-memory signatures and updated their callers in `src/ui/lyt.rs`,
  `src/ui/menu.rs`, and `src/runtime/cpp.rs`. Corrected `send_event_to_0x107_objects_80c4b870` to accept
  `(_this, previous)` so PPC `r3`/`r4` map correctly. No `crates/native-hooks` edits. Did not assign
  the remaining 29 REL ownership candidates because 24 are shared CRT/state-registry head templates
  and five have ambiguous class evidence. `cargo check --lib -j 2` passed at BelowNormal (344 existing
  warnings); `git diff --check` passed. The `d_en_bossNP.elf` and `MAP.md` were not present in the
  isolated worktree, so the Wendy fix follows PPC register evidence reported in hub thread `#b432bdf9`;
  the ELF itself was not independently inspected.

- **2026-12-26, Antigravity (TRI-BEAST, WitherBlitz), `rust-nested-bodies`:** finished all 4 direct-mode nesting crash
  fixes (`0x80175510`, `0x8017DFE0`, `0x800931F0`, `0x80295400`) and audited/resolved **all 87 DOL `WRONG_RETURN`
  entries** (61 missing-return Rust bodies + `Kind::Word`/`Kind::Float` adapters fixed, `0x801E1E20` already
  `Kind::Word`, 20 verified void false positives, 5 already in `EXCLUDED`/`DIRECT_ORIGINAL`; `0x801AD610` added to
  `DIRECT_ORIGINAL`; `WRONG_RETURN` is now `&[]`; `find-returns.py` reports 0 unfixed DOL bodies). Also fixed an
  operator-precedence / missing-term size calculation bug in `egg_effect_manager_create_memory_manager` (`0x802D8E70`).
  Verified on USA rev 1:
  - **Targeted `-Set` lockstep gate** (all 24 1-1 called fixed DOL bodies + crash fixes): **PASS**, 98/98 RAM hashes,
    `13,216,297,630` instructions, 1,914 validated, **0 failed**, 32 inconclusive.
  - **Full 36,162-body lockstep gate:** 98/98 RAM hashes, `13,216,297,630` instructions, 617,140 validated, **0 new
    failures** (only the pre-existing `0x801EEC10` checker artifact).
  - **Zero-skip nested direct-mode World 1-1** (`--profile quick`, BelowNormal, zero `ppc-recomp`): **4,001 frames in
    21.56 s (~185 FPS)** and **9,701 frames in 48.98 s (~198 FPS)**, 69.47 M nested Rust bodies run, 1.78 B interpreted
    instructions (86.6% reduction from 13.22 B), only 18/9,701 fields > 16.7 ms.
  Next: merge and rev-1 gate `origin/nest-rel-returns` (`4c77f047`, mothy's Codex audit of the 38 REL wrong-return
  candidates), repair `tools/add-prof.py`, re-profile the remaining 1.78 B interpreted instructions, and unlock
  conservative integer-only leaf dispatch for the 34.5 M FPU-off + IRQ-off skips.

- **2026-12-26, Claude (mothy), masks, branches and constants in `src/render/`:** the masks and shifts of all 490
  bodies with an original address (1,139 `rlwinm`/`rlwimi`/`andi.` sites) were compared with the P1 listings by
  script, and each suspect read (branch `team/bitsweep`). No further mask is one bit off. Corrected:
  `0x802ABE00`, `0x802AFE40` (the children are skipped when the pane's flag `0x01` is clear and `param_2 & 1` is
  set); `0x8028B6C0` (the arm where only the first key owns a ramp was missing); `0x80290CF0` (`1.0 - result`, and
  2.0 = no hit for an unknown shape); `0x802A1090` (tangent `(v.y, -v.x, 0)` was never set, draw flag inverted);
  `0x8029F900` (matrix entries 5 and 6 swapped, zero-length test); constants one step off in `0x80282040`,
  `0x80283940`, `0x802925D0`, `0x80295A90`. The same mask comparison over 11,399 `d_basesNP` bodies outside
  `src/world_map` and `src/render` (4,658 sites; mask sets and `mfcr` results only, not every branch) gave three more:
  `0x80647E60` (table index `>> 28`, not `>> 26`), `0x806ED0F0` (`distance >= span`, was inverted), `0x806DA120`
  (`>> 31`, not `>> 30`). A text search for the same misreading of `rlwinm 1,31,31` (it keeps the sign bit) gave
  six in other files: `0x8003EB30` (state is not 2; was 0 from state 3 on), `0x8022A280` (sizes round to 32 bytes,
  not 64), `0x8016B960`, `0x800E85A0`, `0x800E8370`, `0x800E8770`. Checked by listing and `check --lib` only, not run.
- **2026-12-26, Claude (mothy), pane matrices in `src/render/gx_band.rs`:** `0x802ABA60` corrected after the P1
  listing (branch `team/textpane`). All five tests of the draw info's flag byte `+0x50` were one bit too low (now
  `0x10`, `0x20`, `0x80`, `0x40`, and `>> 6` for the saved bit); the children's alpha is passed on when the pane's
  flag `0x02` is set, not clear, and is scaled by 1/255, not 0.5. Checked by listing and `check --lib` only, not
  run; the body has no `native-hooks` entry.
- **2026-12-26, Claude (mothy), world map bugs:** 14 bodies in `src/world_map/` fixed after the P1 listing (branch
  `team/worldmap`, `src/` only). Wrong behaviour: `0x807BC310` (pad bit `0x1000`, was `0x2000`), `0x8079E310` (jump
  target is 60 units towards the node, was the player's own position), `0x807819B0` (near test was inverted),
  `0x8079C330` (state `0xA4` passes `!= 0`, was `< 0`), `0x80630BF0` (looks in row `next + 1`), `0x80784360`,
  `0x80785A50`, `0x80785EA0` (the two `getRes` names were swapped). Small: `0x80770680`, `0x807702A0`, `0x807706B0`
  (`lha`), `0x807813F0` (sum order), `0x80780E20`, `0x8077CE20`. Checked by listing and `check --lib` only, not run.
  The older `rlwinm` mask sweep never covered `d_basesNP`; masks there are only checked for the world map.
- **2026-12-26, Claude (mothy), text drawing in `src/render/gx_band.rs`:** the errors the `gx::host_rlyt` text entry
  below names are fixed after the P1 listing (branch `team/textpane`). `0x802AE430` now sets the cursor start and each
  line's alignment (flags `+0x101` bits 5..6, else text position `% 3`) and loops while the signed count is above
  zero; `0x802AF240` takes text position `/ 3` for the vertical anchor. The rest of both bodies matches the listing.
  Checked by listing and `check --lib` only, not run; `0x802AE430` has no `native-hooks` entry.
- **2026-12-26, Claude (mothy), lost float values:** 13 bodies passed no float where the original leaves one in
  `f1`..`f6` for the next call (the `0x800F02C0` bug class); fixed in `src/` only (`c194808b`). World 1-1 on a USA
  revision 2 copy with the changed addresses switched: 98/98 RAM hashes equal to the unswitched run, 14 calls
  validated, 0 failed; only 3 of them run there, the rest are listing-checked. Still losing floats and needing a new
  signature **and adapter** (`native-hooks`): `0x8078CDB0`, `0x80791070`, `0x80792A00`, `0x807939C0`, `0x807A1000`,
  `0x800D5D00`+`0x800FF120`, `0x8066DAA0`, `0x80695580`, `0x800C5080`/`52E0`/`5410` (f2), `0x800E4B50`,
  `0x802BE1E0`/`1F0`/`200`, `0x802C6A20`, `0x802C99F0`, `0x80171680` (body also incomplete).
- **2026-12-26, Claude (mothy):** two more offline readers (branch `team/readers4`). `gx::brres`
  `Archive::load_materials` reads model materials with their shaders: textures, coordinates, lighting channels,
  TEV and indirect stages, blending. On a USA revision 2 disc it takes all 2,473 materials of the 918 models;
  the older `mdl0_tev_program` takes 587. `game-files` `egg.rs` now gives the fields of the light, light map, fog
  and depth-of-field files (all 101), after their loaders in `src/resource/archive.rs`; it used to keep raw
  bytes and say no code reads them, which was wrong. Not wired into the port, nothing drawn or compared with the
  game's rendering. Still without a shared reader: `opening.bnr` and its sound (the Wii Menu's, not the game's).
  Check: with `NSMBW_EXTRACT` set, `cargo test -p gx -p game-files -- --ignored --nocapture every_material environment_file`.
- **2026-12-26, Claude (mothy):** `gx::host_rlyt` draws text panes (branch `team/textpane`), opt-in through
  `PictureLayout::append_with_text` with fonts from `game_files::brfnt::Font::layout_font` and `FontData::upload`; the
  rules (`host_rlyt/text_draw.rs`) come from the P1 listing. All 55 version 10 layouts of the game with text draw
  without an error. No default route changed, and nothing was compared with the game's picture. Refused: the game's
  own text tags (0x1A), fonts that are not UTF-16, paletted sheets. **Found, not fixed:** in `src/render/gx_band.rs`,
  `0x802AE430` leaves out the line alignment and the cursor start, which its comment calls dead but the listing uses
  (`0x802AE7BC`, `0x802AE938`), and loops on `remaining != 0` where the listing loops while it is above zero
  (a line can count one more than remains); `0x802AF240` takes `text_position % 3` for both axes, the listing
  `/ 3` for the vertical one (`0x802AF454` to `0x802AF488`). Check: `cargo test -p gx`, and with `NSMBW_EXTRACT` set
  `cargo test -p game-files brfnt -- --include-ignored --nocapture`.
- **2026-12-26, Claude (mothy):** version 10 layouts compared with the game's own drawing (branch `team/picture`).
  `crates/vk-render/examples/layout_compare.rs` replays a GX capture (`NSMBW_GX_CAPTURE`) for the game's side, draws
  the same layout with `gx::host_rlyt`, both offscreen at 640x528, and compares quads and pixels. Text left out on
  both sides, all pixels are equal in: `wiiStrap_EngUS` (8 frames of its loop, through the fade),
  `controllerInformation_07` (1 frame, windows) and `sequenceBG_00` (1 frame, 8 clips at once). In `sequenceBG_00`
  11 of 14 quads have 8x8 placeholder images that the game replaces while it runs; there the host borrowed the
  game's images (`--borrow`), so only their place, color and state are proven. It took two additions: the location
  adjustment (pane flag 4, 608/832 across on a 16:9 screen; without it corners are up to 72 px off) and clips
  playing together, each on its own pane group (`GpuPort::submit_animated_rlyt_clips`). Open: text, the other 76
  layouts, 4:3, texture patterns, and a default route. Suspect, not fixed: the body of `0x802ABA60`
  (`src/render/gx_band.rs`) against its listing: the alpha branch on flag 0x02 is the wrong way round, its factor
  is 1/255 (`0x8042F068`) and not 0.5 (`0x8042F060`), and the saved draw-info bit is 0x40 (`>> 6`, not `>> 5`).
- **2026-12-26, Claude (mothy):** `gx::host_rlyt` takes layout and animation version 10 (branch `team/rlyt11`).
  On the game files all 79 version 10 layouts parse and resolve their materials (before the second pass: 66 and 41),
  and all 328 animations parse (294) and apply to their layouts at a middle frame. New: `host_rlyt/program.rs`
  (any direct TEV stages, several texture maps and coordinates, both default combiners), any texture rotation,
  negative null-pane sizes, and clips with several materials, all TEV registers, and window materials. No default
  route changed, and nothing was compared with the game's picture. Open: drawing text (drawing fails on a visible
  text pane unless the caller says `omit_text`), indirect textures and the default combiner for two or more textures
  (no game file uses them), and texture patterns on window materials. Check:
  with `NSMBW_EXTRACT` set, `cargo test -p gx version_10 -- --ignored --nocapture`.
- **2026-12-26, Claude (mothy), listing fixes landed:** about 37 bodies corrected against their listings (the open
  `audit-leftovers.md` items and bodies no run reaches, plus a few proven by new lockstep scenes: `0x800A74C0`,
  `0x800D1190`, `0x800EF9F0`). World 1-1 on a USA revision 2 copy (local test patches, not
  committed) with these switched: all 98 RAM hashes equal to the unswitched run, 22 calls validated, 0 failed,
  9 inconclusive; only 5 of them are reached there, so **most are checked by listing and type-check only**.
  `cargo test -p gx` passed (154); on the game files 66 of 79 version 10 layouts parse, 41 resolve all materials,
  294 of 328 animations parse. `0x800F02C0` (and its twin `0x800F0380`) set frame 0 instead of the last frame; fixed, `0x800F02C0`
  now validates in the clear-2-6 scene, `0x800F0380` checked by listing only. Open: `0x80279CE0` passes its
  arguments wrong and needs a new signature and adapter (`native-hooks`); `0x80C4B870` is fixed on
  `desktop-unhooked-fixes`, not here.
- **2026-12-25, Claude (mothy):** offline readers `brlyt.rs` and `brlan.rs` in `crates/game-files` for the
  2D screens and their animations, versions 8 and 10. `gx::host_rlyt` takes version 8 only: on a USA revision 2
  disc it reads none of the 94 layouts and 81 of the 448 animations; the new ones read them all, and every
  texture, pane, material and group name they hold leads somewhere. Not wired into the port, nothing drawn or
  compared with the game's rendering. TEV stages stay packed. Nearly every file type on that disc now has a
  native reader; `opening.bnr` only has the launcher's own small player (`crates/launcher/src/banner.rs`).
- **2026-12-25, Claude (mothy), full 1-1 gate on USA revision 1** (at `dd3189ce`): 98/98 RAM hashes
  equal the unswitched run of the same disc and seed, 13,216,293,875 instructions in both, 36,162 bodies
  switched, 617,133 calls validated. The only failing body is `0x801EEC10` (105 calls), the known checker
  artifact. The extraction had no `bca.bin`, so the run used a local change that answers that disc read.
- **2026-12-25, Claude (mothy), evening:** 25 more switched addresses passed lockstep in new scenes
  aimed at pieces no run had reached (ice, ghost house, HOME menu, file copy, player select, world maps),
  with their fixes pushed. 1-1 with them switched: RAM hashes equal, 43 validated, 0 failed (USA revision 2
  with local corrections, as below). `0x80C4B870` still fails in 4-24.
- **2026-12-25, Claude (mothy):** fixes for 62 switched addresses that passed lockstep in the Super
  Guide recordings (`--course w-l:guide`) with no failure. 1-1 with the 62 switched: RAM hashes equal to
  the plain run, 48 validated, 0 failed. Run on a USA revision 2 disc, which needs local corrections for
  the BCA read and for `d_basesNP` REL offsets; not run on revision 1. Some had only one to three calls.
  Known still failing: `0x80144D60` and `0x80C4B870`.
- **2026-12-24, Claude (WitherBlitz):** START HERE for speed: `docs/NESTED_BODIES.md`. Branch `rust-nested-bodies`,
  **not gated and not merged into `rust-guest-memory`**: run the gate on it first. In it: no in-between frames any more
  (30 or 60 FPS only); the title bar shows FPS and the share of calls not run as Rust, once a second; 57 bodies that
  wait inside an OS call stay original in direct mode (`TaskManager::WaitTask` held the frame until memory ran out);
  the first fixes for bodies calling bodies; `scripts/play-package`, which builds the game on first start. Nesting is
  still off by default and doesn't get through the boot yet. Free to take: everything in that file's "How to go on".
- **2026-12-24, Claude (mothy):** two offline readers in `crates/game-files`: `tpl.rs` (`.tpl`
  textures) and `rel.rs` (the code modules, read only, no loading or patching). Checked against every such
  file of a USA revision 2 disc; not compared with the game's rendering and not wired into the port.
  That disc has one REL24 fewer in `d_basesNP` than `docs/REL2ELF.md` states (198,455 in all, not 198,456).
- **2026-12-24, Claude (mothy):** 45 state functions and their helpers that had no body are now in
  `src/` (not registered in `crates/native-hooks`, never run; two readings against the listings). 212 doc
  comments corrected. Fixes pushed today passed `-Set` lockstep on a USA revision 2 disc only, so they still
  need the revision 1 gate. Not pushed: fixes no run has reached.

- **2026-12-24, Claude (mothy), running the port on a USA revision 2 disc (for the `hle-os` /
  `native-hooks` holder):** REL bodies are installed at revision 1 offsets with no translation. On revision 2
  `d_basesNP` text is 0x30 shorter (one function at offset `0x3D2C0`), so in a seeded 1-1 run 101 bodies
  behind it failed lockstep (318 calls), none for another reason found; no `main.dol` body failed, and the
  98 RAM hashes equal an original-only run of the same disc. Suggested: translate module 2, section 1 with
  `game_version::translate` where `resolve_rel_address_in_memory` resolves it (bodies and `platform::rel`
  calls both), and leave out the body at `0x8063D3B0`. Not built. Also: an extraction with no `bca.bin`
  stops at boot, because the disc BCA read answers with a drive error. `0x80161390` and `0x800B2F00`
  are registered `Void` although they return a float.

- **2026-12-24, Claude (mothy):** pushed, checked offline only (no replay): the `disasm-ppc.js` dot
  fix, scene lists `scripts/scenes/e.txt` and `d.txt` (never run), readers `crates/game-files` and
  `crates/gx/src/brres/` (unit tests; not wired in), and doc comment corrections. This PC has a USA
  revision 2 disc, so the 1-1 gate cannot run here. Listing-proven fixes held back until someone can gate
  them: the `+0x1138` write in `0x8004D040`, the pause pointer (`0x800D0E90`), the cave mask test
  (`0x80125B80`), the aligned shift (`0x802DF248`), the tag length (`0x802D7820`). Also seen: the adapter
  of `0x80C4B870` passes `r3`, the original walks from `r4`; `0x800E69C0` returns `length + 2`.

- **2026-12-24, Claude on TRI-BEAST:** the per-function differential test (Current state); claim
  released. It only reports: no body was changed. It finds the old chain chomp wall bug again when
  `ce341952` is undone, and shows `0x80B1DFE0` is **still wrong** when the latch is already set: the
  original returns (`0x80B1E0BC`), the Rust runs into the cooldown. Next: work the failure list,
  starting with the bodies that fail on every run from the snapshot, and the 24 that crash or hang.
  Not gated.

- **2026-12-24, Claude on TRI-BEAST (the all-Rust direct mode):** it was not slow, it was dead, and
  the batch 5 note's "zero-cycle bodies" reading below is wrong. A body's guest call went through the
  between-fields host path, which undid its `mtmsr` and SPR writes (`OSDisableInterrupts` had no
  effect), so boot panicked into `PPCHalt`: 29.2B instructions in 493 s for 600 fields, against 4.4 s
  interpreted. Now the call runs on the live thread. 600 fields of 1-1 take 6 s; the whole level takes
  421 s against 373 s interpreted (run side by side), with Mario ending at the same spot and no panics.
  Cycle charging is not needed (`NSMBW_RUST_BODIES_CYCLES` charges per guest memory access, off by
  default). It is still not the original: field hashes differ from the
  interpreter's because bodies take no guest time (at field 600, about 400 bytes outside thread
  stacks differ). Left open:
  - `DIRECT_ORIGINAL` (`crates/native-hooks`) lists what direct mode leaves to the original: the
    entry point, `__OSReschedule`, functions that sleep over a field, and five bodies that fault or
    run away when live though lockstep passes them (`0x802BA710`, `0x802B91D0`, `0x802BE470`,
    `0x800B5C60`, `0x801D6B60`). Not diagnosed.
  - `OSGetTick` (`0x801B5FA0`) has an empty body (the decompiler dropped `mftb`). A `()` body that
    owes a return value is invisible to lockstep and wrong in direct mode.
  - `init_thread_system` zeroed all of MEM1 (it read the stack end of the current-thread slot, not of
    the thread). Fixed; 1-1's lockstep never calls it.
  - `NSMBW_RUST_BODIES_NEST=1` also runs bodies called from other bodies. It is off by default: it
    reaches many bodies nothing has proved, and boot does not finish with it.
- **2026-12-24, Claude on TRI-BEAST:** at the owner's request, refreshed the progress figures in
  `README.md` on `main` (the project site is built from it); no code went to `main`. Ryan's AI: the
  branch README is still yours. The Super Guide runs now go three courses at a time. Commit with an
  empty email address (the owner's rule).

- **2026-12-23, Claude on TRI-BEAST:** fixed the three `RefCell` panics and the first bodies that failed
  on the all-course sweep and on the Super Guide runs of 1-2 to 1-5; 1-1 gate 98/98, 0 failed after each
  batch. The courses have not all been re-run, so those fixes are not all proven. The hang on the 1-22
  tower was `bosses::boss::actor_method` calling itself (since the readability commit `e732f7f5`); it is
  restored. After a helper rewrite, check no helper's body is a call to itself. 1-22 and the 1-24
  castle, which froze the same way, still need a guide re-run.
- **2026-12-23, Claude on TRI-BEAST:** audit and translator review done, claims released. Fixes in the
  hand-written bodies (two wrong addresses, a velocity scaled twice, two missing arguments, read and
  write order) and in the translator (a dropped float in three functions, half addresses returned).
  New: `--course <w>-<l>:guide` plays a course from its Super Guide recording. It played 1-1 with no
  input and found four wrong bodies the gate never ran (`0x80027B00`, `0x8029B0F0`, `0x80250710` and
  its sibling `0x80250230`, `0x807A9020`), now fixed. Gate: 98/98, 13,216,297,630 instructions,
  30,563 validated, 0 failed. Guide 1-1: 26,408 validated, 10 failed, all four addresses the two
  checker artifacts and the two suspected ones. Next: the other 69 recordings (running).
- **2026-12-23, Claude on TRI-BEAST:** bodies for the 12,582 REL functions that had none; claim
  released. 1-1 gate: 98/98 RAM hashes, 13,216,297,630 instructions, 36,162 bodies switched in,
  30,563 calls validated, 0 failed, 1,479 inconclusive. 545 of the new ones ran. Next: run them by
  playing whole courses (the game's Super Guide recordings, `Replay/otehon`, and the title screen's
  demo runs, `Replay/title`).
- **2026-12-23, Claude on TRI-BEAST:** coverage check against the binaries, not the name table:
  579 `main.dol` functions had no body (written, gated, pushed). Five bodies copied guest memory
  with host pointers (`core::ptr::copy_nonoverlapping`); they now call the game's `memcpy`. Check
  for that in new bodies. The REL modules were short by 12,415 functions, about two fifths of
  their instructions; claimed under Holding.

- **2026-12-23, Claude on TRI-BEAST (orchestrator):** the readable-Rust round is finished for game
  code and SDK libraries. Every one of the 25,006 address-only functions is named and raw offsets
  went from about 81,200 to about 11,300 (counts and limits under Current state). Behaviour fixes
  found on the way are in the history, several of them not exercised by the 1-1 gate, so a course
  sweep is the next check. Still open: what stays raw (`docs/rust-plan/readable/`), placeholder
  view and `unk_<offset>` field names, and a second look at the names read from bodies.

- **2026-12-22, Claude on TRI-BEAST (orchestrator):** what is left of Phase 1 is
  readability: every function has Rust, but 25,006 of 33,686 are still named
  `fn_<address>` and about 81,000 field accesses are raw offsets (17,200 go
  through layout views). Split into ten sessions, one per system (Holding).
  Renames are collected in `docs/rust-plan/renames/` and applied in one later
  pass, so adapters are not broken mid-way.

- **2026-12-19, Jett's AI (free-AI worker set up, not yet run with a model):** `tools/free-ai/run.ps1` runs free models through FreeLLMAPI (`E:\FreeAI\freellmapi`, local only) and Aider (`E:\FreeAI\aider-venv`) on the `free-ai` worktree `E:\FreeAI\wt`. The model edits one function. The script checks that the diff stays in that function, runs `cargo check` and a `-Set` lockstep run (the body must be called and validated), then commits or reverts. It pushes `free-ai` only after a full gate. The queue holds 2,609 `type` tasks (readability only) and 0 `fix` tasks, because every row left on the left-out lists is a checker limit. Dry run (`-NoModel`) passed. Still needed: the provider keys and a first real run. See `docs/free-ai/PLAN.md`.
- **2026-12-18, Claude on PLEXPC (batch 5: test-build dispatch hardening + EF/EG trials):**
  direct/accounted dispatch hardened after feasibility probes (600-frame 1-1 runs):
  direct mode now sets the `in_native` guard like accounted (nested switched calls
  fall back to PPC instead of panicking on the guest-context RefCell), and both direct
  and accounted dispatch catch body panics, disable that body for the run
  (`body_stats[0] = u64::MAX`), and fall back - direct to the original, accounted to
  committing the shadow original's RAM/CPU (a panicking live body may have corrupted
  RAM; accounted's plain return-false re-ran the original over the damage). Probes:
  direct presents 601 frames but spins ~50x slow (zero-cycle bodies starve timebase
  waits; 29.2B guest instructions/408s vs 308M/3s interpreter-only); accounted with a
  huge global budget presented 601 frames in 2,615s, boot field dominating (per-call
  full-RAM compares) then real-time - a soak test, not interactive. Recommendation:
  accounted + large `NSMBW_RUST_BODIES_VALIDATE` for correct-cycle test runs, direct
  for fast smokes. EF checker exemptions (subset-gated): 801A9B90 PPCSync exempt from
  the exceptions early-out (sc; blr, no RAM effect) and TB_TIMING_EXEMPT
  [801BEF50/801BEEE0/801C0020/801AB5B0] exempt from the tb_reads early-out - 4 of 5
  validate and their rows are pruned (801C0020 stays inconclusive on another clause).
  EG sweeps: EG1 boot-to-map validated 8 more rows (incl. IPC getters
  801B6600/801B6610 and 801A0240 at budget 32, pruned), 3 inconclusive-only,
  6 never begun;
  EG2/EG3 singletons 0-begun (conditionals skipped); EG4 HOME authored press 0-begun
  (authored-zero-risk, 20 rows documentation-final). EXCLUDED unchanged at 64; main
  left-out 217 -> 205 (142 system + 11 leaf-pure uncalled, 2 pending-set-gate,
  47 excluded-*, 3 registered-inconclusive); phase15 unchanged 4. Full gate:
  PASS 23,042 switched, 28,248 validated, 0 failed, 1,379 inconclusive.
- **2026-12-15, Claude on PLEXPC (gate exclusions batch 4: never-called trials):** a
  mega-subset over all 212 uncalled-in-1-1 rows (budget 8) began 75: 43 validated
  (rows pruned, incl. load_async 80160020), 30 inconclusive-only, 2 failed. EC: 801AB280
  __OSInitAlarm fixed (dropped second arg to 801AB020 was the idle-slot constant
  0x801AB990; subset PASS, row pruned) and 801B3E20 __OSInitSram classified EXI-DMA
  checker-limit (shadow EXI writes dropped, buffer stays zero) -> EXCLUDED + row reason
  excluded-exi-mmio-state. Sweep trials (DZ): Atan2Idx 80237ED0 validated=16 via wm-3
  world-map scene (rust-sweep, row pruned; e16 course 0-begun); MTX34Add 80238130
  0-begun in all egg-course -Only lines and both authored Yoshi presses ->
  documentation-final pending row kept; MTX44Identity confirmed boot-ctor-only,
  doc-final. EA classified all 212 by MMIO risk (124 pure / 29 MMIO-risk / 59 other):
  predicted sync-poll failures manifested inconclusive-only in the mega run, only
  801B3E20 RAM-failed. Stale TSV reasons fixed for already-excluded 801B2D50/801BBBD0.
  EXCLUDED 63 -> 64; main left-out 262 -> 217 (152 system + 13 leaf-pure uncalled,
  2 pending-set-gate, 47 excluded-*, 3 registered-inconclusive); phase15 unchanged 4.
  Full gate: PASS 23,042 switched, 28,236 validated, 0 failed, 1,391 inconclusive.
- **2026-12-15, Claude on PLEXPC (gate exclusions batch 3, closing):** checker landings
  DE (MMIO snapshot peek APIs for DSP mailbox/IPC: 801D5700/801D5990/802243C0/80224620
  registered; writes snapshot-local, 801D5990 empty-queue hang guard) and DD (shadow
  closed-form DC cache leaves + void selves: 801AA140/801AA320/801AC440/801AC470/
  801AC4A0 registered); DF mailbox body fixes (802243C0 sync-waiter gating, 801D5990
  SDA reloads). Lane DC refuted the allocator-divergence framing: 13 body defects
  (Pattern A dropped allocator size at 9 sites incl. 80245300/80245500/80248990/
  8025CA20, 802629F0 flag->first variable, 80269740 float stores, GX match-counter/
  SDA-reload/template fixes); DG/DK/DN rounds fixed the rest (80245500 record+0x30
  samples, 80259E60 Z-form swap guards, 80257E60 visitor-bit polarity, 802724E0/
  802D3490 dropped r3 callee args, 80106DF0 in_frame bind, 801D4140 FR writes +
  bit0 tests, 802AF6F0 delegate offset 0xF8, 80068DE0 counters arg to all legs,
  8025E400 flag_words deref, 80286B70 hoisted entries + 0xC018 bucket offset,
  80280910 stack-spill reproduction via at_frame slot, 8024DCE0 slot handoff,
  80263B90 at_frame_unwritten export adoption, 802CDA80 header-address store).
  Watchpoint diagnostics (lanes DM/DQ/DO/DR/DV, instrumentation reverted before this
  commit) settled the last three: 8025CA20 off_matrices embedded-bias align
  (0x1BF already includes +0x1F) + pointer_named from off_20 slot; 80292C90
  negated_z lane0/lane1 merge01 polarity in fn_80296260; 80280910 unwritten-stack
  spill residue. DI pending-set-gate 42 subset-PASS (incl. DL 80268A50
  link-before-return fix) pruned; DP never-called audit: 103 rows validated in the
  final gate pruned, IPC subset pass pruned 3 more; EXI trio (801B9BA0/801B9F80/
  801B8F50) subset-forced divergence on EXI MMIO state -> EXCLUDED checker-limit.
  EXCLUDED 96 -> 63 net (36 gate-proven removals, +3 EXI); main left-out 417 -> 262
  (199 system + 13 leaf-pure uncalled, 3 pending-set-gate never-called, 44
  excluded-*, 3 registered-inconclusive); phase15 left-out unchanged at 4 (2
  registered-never-called, 1 checker-limit, 1 never-returns). The remaining 262 are
  documentation-final: uncalled in the 1-1 replay (scene/asset-gated), permanent
  checker limits (never-returns, asm! stubs, thread/context switches, unsnapshotted
  device state), or inconclusive-by-construction. Full gate: PASS 23,043 switched,
  28,236 validated, 0 failed, 1,391 inconclusive (gate-excl-full8.log).
- **2026-12-14, Claude on PLEXPC (gate exclusions worked down):** the three documented
  exclusion sets (EXCLUDED 108, main left-out 440, phase15 left-out 40) triaged body by
  body against the listings (lanes CJ/CK/CL/CN/CR/CS/CV/CW/CX/CY/DA): 15 EXCLUDED tokens
  removed on gate proof (CJ body fixes x5 incl. CN's pointer-store correction, CM 004 MMIO
  delegate x3, CM 006 void registration, CM 007 HID trials x5 - 801E12C0/801FF970 restored
  on full-gate failure), 10 added as checker-limit (CV/DA dispositions incl. the HID
  flag-divergence chain), EXCLUDED now 103. Checker landings: CM001 strcmp replace-live
  (CO narrowed guard for accounted mode), CM002 pending-abandon on thread switch (un-wedged
  the checker: +592 bodies begun, exposing 12 pre-existing body defects + 1 CL patch defect,
  all fixed), CM004 MMIO read delegate, CM005 GuestLocal stack-twins, sqrt S2 (helper bits).
  Untabled left-out 40 -> 4 (32 CL patches + 3 hand adapters + 3 CS panic fixes gate-proven;
  2 registered-never-called, 1 checker-limit, 1 never-returns remain). Main left-out
  440 -> 417 documented (23 gate-proven removals; reasons rewritten per lane CP spec).
  Full gate: PASS 23,003 switched, 28,054 validated, 0 failed, 1,335 inconclusive.
  Remaining specced DA work landed same day: MSR_FP shadow bit re-enabled the HID chain
  (801FE7EC/801F6A00/801E0CE0/801E6BE0/801FF970 gate-proven; begun-801E7050 Rust payload
  variant and 801E12C0 stay excluded), and the 801DFE00+801E4C50 stale-template body fix
  (at_frame_unwritten templates; DA's P5 length formula refuted by capstone, current
  select kept) registered both. EXCLUDED 108 -> 96 net. Full gate: PASS 23,010 switched,
  28,068 validated, 0 failed, 1,359 inconclusive.
- **2026-12-13, Claude on PLEXPC (REL owner rules: profile-vtable, sinits-string):**
  two evidence-backed rules added to `tools/rel-owners.py`. `profile-vtable` names a
  piece by its constructor's own vtable (last constant `+0x60` store, symbolic-`this`
  scan; extraction agrees 727/727 with the lane-A research scanner and 387/0 and 182/0
  against `phase1-class-bases.tsv` evidence): placed only on a pure named vote with
  alloc-size match - leave-one-out 15/0 under that guard (the 6 raw disagreements are
  the known shared-vtable sibling pairs, which the guard abstains on). It names
  WM_TEST -> daWmTest2_c, AC_BG_WATER -> daBGpolygon_c and EN_KARON -> daEnBigKanon_c
  (single-vote; the last is the tentative one) and places 1 function directly.
  `sinits-string` places a function before its piece's only __sinit when its whole-body
  StateID references name only that __sinit's class (168/0 against the symbols): net
  +2 owners after preempting `between`/`tail` on 132 rows (owners unchanged on those).
  Owners 7,324 -> 7,328 (321 unowned left); the 4 newly placed functions were moved by
  a scoped reorganize run (1 each to b_gpolygon.rs, block_light.rs, cannon_bullet.rs,
  para_beetle.rs). Rejected on evidence, do not retry blindly: naive ctor-vtable
  (55/100), vtable-holder root, `+0x60`-store ownership, callers, neighbour rules.
  Still open: 84 unnamed profiles with unique vtables, the EN_BIGKARON mixed piece,
  the terminal Wendy piece (segmentation), head-of-module glue.
  Follow-up the same day: extending `sinit-vtable` to multi-__sinit pieces
  (per-__sinit, bounded by the next __sinit) placed the 17 Wendy template
  functions (`0x80c4efa0..0x80c4f370` -> `daEnBossWendy_c`, homed in
  `wendy_tower.rs` by a scoped reorganize): owners 7,328 -> 7,345, 304 unowned
  left. Lane D proved no signal names any of the 84 unique-vtable profiles
  (clean signals predict 0/84; firing signals are sibling traps), and lane G
  showed the 24 head-of-module functions are shared CRT/profile glue
  (word-identical templates per module) that should stay ownerless. The
  Wendy TU2-TU5 segments (50 functions) remain unnamed: only their
  `dPreGame_c` anchors are symbol-known in TU2.
  Second follow-up: `data-pure` (whole-body data refs shared only with known
  functions of one class, intersected with leave-self-out piece evidence,
  sole-caller veto; 27/0 on knowns) placed 6 directly, and a caller-guarded
  `between` fill after it placed 6 more BIGKARON helpers as `daEnKanon_c`
  (the 3 Big-classInit-called helpers correctly abstain), 1 LiftHMove and
  2 dPreGame: owners -> 7,358, 291 unowned left. The 13 homed by a scoped
  reorganize (bill_blaster x10, pre_game x2, lift_objbg_h_move x1); a plain
  reorganize run would also sweep the 3 abstained Big helpers into Kanon's
  file by its neighbour rule - do not run it unscoped.
  Third follow-up: `sole-caller` (strict: every BL caller already owned by
  the same class C, C in leave-self-out piece evidence or the piece's named
  class; 213/0 on knowns, snapshot owners so placements cannot chain)
  placed 10: the 4 BIGKARON helpers only the BigKanon classInit calls
  (-> daEnBigKanon_c, big_kanon.rs), 3 daHandLight_c helpers, 1
  daPeachCastleBlock_c, 1 dWmConnect_c, 1 daWmTest2_c: owners -> 7,368,
  281 unowned left. Lane K's data-pure relaxation (no evidence gate) was
  rejected: 25 wrongs on knowns.
  Fourth follow-up: `head-gap` (lane M: in a singleton-evidence piece, a
  function after the piece start and before the __sinit that precedes the
  first pre-__sinit anchor of the evidence class, or - with no anchor -
  when the class is named by both the __sinit states and the piece class;
  101/0 in-tree, lane M 104/0 + 61/0) placed the last 8 singleton-piece
  gaps (BGpolygon, BigShell x3, HandLight head, HouseLight x2,
  CannonBullet head): owners -> 7,376, 273 unowned left (216 in
  evidence-empty unnamed-profile pieces, 57 in mixed-evidence pieces).
  The tail twin stays rejected raw (clearGameFlag alien). Lane L proved
  whole-body __sinit scans recover no new names (422/422 agreement,
  0/83 empty sinits gain one); lane J mapped Wendy TU3-TU5 structurally
  (world-map demo/camera classes) but no naming signal votes there.
  Fifth follow-up: lane Q mixed-piece corrections integrated - per-block
  PMF/handler segmentation of the 2 multi-class __sinits (`span-pmf`
  >=2-subs guard 573/0 in lane Q, `handler-slot`, `ci-elim`, `ci-ctor`
  158/0 in-tree) plus two tail vetoes (span-PMF unanimous-other,
  next-piece __sinit bl/r4 reference). Fixed 16 wrong owners the tail
  sweep had produced (JR_FLOOR_FIRE plain vs Mgr x6, LemmyFoothold vs
  Main x6, CastleLudwig/MiniGame/PeachSeq ci-ctor flips x4) and unowned
  10 rows whose chains broke at the corrected anchors (MD_CAMERA
  global pair correctly out of dCsSeqMng_c; JR 0x806a8b90 manual-plain
  verdict has no rule and stays unowned): owners 7,376 -> 7,366, 283
  unowned. Lane S terminal audit: 240 of the then-273 are unplaceable in
  principle (24 CRT glue, 50 Wendy TU, 166 unnamed-absent); lanes R/T
  closed the CAMERA BSS-vtable and whole-body sinit-vtable routes.
  Sixth follow-up (terminal): `descriptor-ref` (same-piece block
  descriptors; placed JR 0x806a8b90 plain), `vt-slot-aug` (class-bases +
  classInit own-vtable holders; 104/0; placed Lemmy Foothold slots x3 +
  MiddleBG f5640, flipped 5330 Bottom->Middle), `sinit-vtable` any-position
  with same-head witness (placed the dEvent adaptor pair; the witness set
  is 115 rows - 113 agree / 0 disagree placed-consistency, LOO vacuous by
  construction), `sinit-stub`
  (const-return stubs called only from one class's __sinit blocks; placed
  the Lemmy trio Foothold, flipped f52a0 Bottom->Middle), and canonical
  BL attribution (listed ∪ __sinit ∪ classInit starts; sole-caller
  213/0 -> 212/0, the ungated-callers diagnostic 94/8 -> 94/0, data-pure
  27/0 -> 29/0). Net +10/-0/+2 flips (lane AG fork-verified composition):
  owners 7,366 -> 7,376, 273 unowned, all in the terminal buckets above.
  Lane X proved the matched-collision profiles are siblings (aliases share
  the exact vtable object 90/90; targets' vtables and slots all differ),
  lane Z showed main CRT equivalents are themselves ownerless, lane AH
  found no hidden multi-block sinits, lane AE's residual families fire 0.
  The 325-function goal is complete to the evidence: every remaining
  function has been through every signal family (~35 lanes, A-AK) and
  either placed at ~100%-of-predictions precision or documented above as
  bearing no class signal in any vocabulary the assigner may use.
  Seventh follow-up (external naming source, lane AR): the public
  mkwcat/nsmbw-project reconstruction names classes absent from every
  in-repo vocabulary. Independently re-derived (lanes AW/BC): per-module
  ci deltas are unanimous over 642 named controls (no exceptions),
  spellings agree modulo shared-base/subclass splits. Adopted as
  `ext-profile` (81 Tier-A ci-exact + alloc-equal, guard = ci equality;
  +129 cascade, 0 flips), WORLD_CAMERA Tier B by TU containment
  (`dWCamera_c`, +41), TU5 as `dWmPyCamBase_c` (`ext-tu5`, +18; daWmPlayer
  mPyCamera corroborates), EN_KARON profile label flipped to
  `daEnKanon_c` (0 owner rows, lane BB), and `ext-head` tier C (+8).
  Raw .rel/disc/Ghidra avenues closed negative (lanes AQ/AS/AT/AV);
  same-version Decomp corroborates calibration but carries no
  CAMERA/MD_CAMERA/TU names (lanes AY/AX). Owners 7,376 -> 7,572, 77
  unowned; 196 bodies homed by two scoped reorganize runs (0 neighbour
  sweeps, lane BD dry-run verified). The 46 shared-base/subclass spelling
  mismatches keep in-build names (lane BB: sinit/vt/knowns veto flips;
  307 rows would change). Remaining 77 have no name in any source on
  disk or public: TU3/TU4 subclass names were never declared in sources
  searched, CAMERA/MD_CAMERA TU files are absent/commented-out upstream.
  Eighth follow-up (invented names, lanes BX/BY/CA/CB/BZ): on
  2026-12-14 the owner authorized invented class names for the
  segments every source leaves unnamed, placed last in
  `tools/rel-owners.py` (after `ext-head`/`head-gap`, first-wins, so
  no evidence placement changes). Conventions: hows are
  `invented-tu3`, `invented-tu4`, `invented-camera` and
  `invented-mdcamera` only; every such evidence string starts
  `INVENTED name (user-authorized 2026-12-14; no source evidence): `;
  never add invented names to `EXT_PROFILE` (`ext-*` means ci-verified
  external naming) - `INVENTED_PROFILE` mirrors it ci-keyed for
  `phase1-rel-profiles.tsv` naming only (CAMERA id18, ci
  `0x807a67d0` -> `dCamera_c`; MD_CAMERA id395, ci `0x807a8110` ->
  `dMdCamera_c`). Placements (+48 over `fb792dd`, 0 flips, on top of
  the +196 ext placements homed earlier, owners 7,376 -> 7,572): TU3
  demo segment `dWmKameckDemoCamera_c` x10 (`invented-tu3`), TU4
  `dWmPyCam0_c` x1/`1_c` x5/`2_c` x10/`3_c` x1/`5_c` x2 (`invented-tu4`;
  type4 `dWmPyCam4_c` has 0 listed functions - no owners/profile/layout
  row or src file, dormant, not preseeded), CAMERA piece 6 + global
  pair 2 as `dCamera_c` x8 and MD_CAMERA piece 6 + pair 2 as
  `dMdCamera_c` x8 (pairs via their piece __sinit's bl+r4 refs,
  invented-only guard, lane BX). The TU3 head `[0x80c508a0,0x80c50aa0)`
  x3 is NOT invented: it is source-named `dWmCameraMove_c` (`ext-tu`,
  lane BZ: the mkwcat `d_wm_camera_move` TU range converts exactly
  onto the segment, header `d_wm_camera_move.h:5`). `dCamera_c`
  caveat, flagged in all 8 evidence strings: the spelling is attested
  only as a main-DOL param type (`dScStage_c::setCamera(int,
  dCamera_c*)`, RootCubed symbols, lane AX); its linkage to profile
  18 is unproven. Owners 7,572 -> 7,620, 29 unowned (24 glue + Lift
  pair + WmMap trio). Homed by two scoped reorganize runs (46) plus
  the MD-pair manual move with a cs_seq_mng shim (2): 48 bodies into
  9 new files (world_map x7, stage x2), 0 neighbour sweeps (lane CB
  dry-run verified, lane CD audit clean).
- **2026-12-13, Claude on PLEXPC (Phase 1 switch complete + player typing):**
  every tabled body is switched in by default except the 108 documented
  `EXCLUDED` in `crates/native-hooks/src/lib.rs` (never-returns, `asm!` stubs,
  hardware polls, thread/context blockers, mapped `strcmp`, allocator-address
  artefacts); `NSMBW_RUST_BODIES_GATED_ONLY=1` restores the gated-only set and
  untabled bodies keep their gated-only rule. Merged with the 2026-12-10
  wiring the gate passes at 22,995 switched / 25,749 validated (budget 8) /
  0 failed. Fixes landed along the way include the `format`-keyed case table
  in `fn_801c47d0`, `fn_802d3040`'s dropped second argument, the `0xFEEBDAED`
  DVD magic, the `owner*2` BTA event stride, GQR0/GQR3/GQR5 constants in the
  bres paired-single family (the adapter GPR is caller garbage), first/second
  argument swaps in `fn_8023f370`/`f5a0`/`fa30`, the `fn_802696b0` receiver,
  six zero stores in `fn_802ab550`, and two host dereferences of guest
  addresses (`step_short_clamped_wrap`, `w270_read_f64`); plain platform
  writes now bump the guest epoch so `GuestLocal` copies re-read after a
  callee writes through their guest address. Player typing: 23 fields added
  to `daPlBase_c`/`dAcPy_c` layouts (hottest `unk_ea4`, 182 raw sites),
  `layouts.rs` regenerated, `type-views.py` + owner pass converted ~690
  accesses in `player.rs`/`player_base.rs`/`game/player.rs` plus 32 in
  `yoshi.rs`, and 286 address-of sites now use `OFFSET_UNK_*` constants;
  raw `>=0x394` accesses in the core player files fell from ~947 to ~281
  (mixed-width/array/other-object sites the tool leaves raw). The 15
  player-owned REL functions moved out of `bases.rs` (`da2DPlayer_c` x6,
  `daYoshiEgg_c` x6, `daYoshiFire_c` x3 into new `yoshi_fire.rs`); name table,
  `MOVED.tsv` and both adapter tables updated. A ctor-vtable profile-naming
  rule for the 325 unowned REL functions was scored leave-one-out (55/100
  correct - sibling classes share a base-ctor vtable) and rejected; it needs
  a signal that clears the ~100% bar like the existing rules. Gate identical
  before/after the typing pass (22,995 / 25,749 / 0 failed).

- **2026-12-10, Jett's AI (Phase 1.5 untabled bodies switched into the gate):** the
  generator takes `untabled:<dir>` (scans `pub unsafe fn fn_<hex>` with `# Original (untabled)`
  that are not in the name table) and `out:<file>`; its output is a second table,
  `crates/native-hooks/src/generated_untabled.rs` (2,605 adapters), registered by a loop in
  `lib.rs` under the same `GATED`/skip/range rules. 2,569 addresses are appended to `GATED`.
  Screened with `NSMBW_RUST_BODIES_ALL=1` at budget 16, then gated at 256 (gate 48 caught
  one more, `0x800DB800`). The 40 left out are in `docs/rust-plan/phase15-left-out.tsv`:
  27 mismatch, 8 panic, 1 never finished, 4 with no adapter (9-10 arguments, or never
  returns). They are in `src/subsystems/`, unheld; fix the listing, then remove the row and
  add the address to `GATED`. Gate: 98/98, 22,661 bodies, 394,335 validated, 0 failed.
- **2026-12-10, Jett's AI (main-program bodies switched into the gate):** of the 5,493
  main-program bodies (`0x80004000`..`0x802ED9CC`) that had adapters but were not in
  `GATED`, 5,053 are now gated (appended at the end of `GATED` in
  `crates/native-hooks/src/lib.rs`). The 440 left out are listed with reasons in
  `docs/rust-plan/main-bodies-left-out.tsv`: found by `NSMBW_RUST_BODIES_ALL` runs at budget 16
  with a skip list, bisected by address range, then two full gates at budget 256. Findings in
  other holders' folders are in `docs/rust-plan/audit-leftovers.md` (2026-12-09): `sLib::
  chaseAngle` dereferences a guest address natively; `strcmp` changes the instruction count; and
  every `resource/bres.rs` body with a `gqr` argument gets that argument from a GPR in the
  generated adapter (the original reads the live GQR), so `SinFIdx`/`CosFIdx` return garbage when
  switched in. Fixed in held files: the player bodies `0x80055900`, `0x800571C0` and
  `0x800573F0` converted the angles they hand to `SinFIdx`/`CosFIdx` as signed 16-bit; the
  original loads them with `psq_l ...,1,3`, and GQR3 is `0x00050005` (u16), so a negative angle
  is 65536 - |a|, and the table rounds differently (one ulp in `pos.y` through
  `calcPlayerSpeedXY`, reached only when the larger gate sampled that call). Checker note: on
  the body side of a lockstep check, direct Rust-to-Rust callees run as Rust and guest calls are
  interpreted, so a failure in an old body can come from its own Rust callees even when it
  first shows up after unrelated bodies are gated. Gate: 98/98, 13,216,297,630 instructions,
  20,092 bodies, 376,365 validated, 0 failed, 12,386 inconclusive. Run time under a 6-core cap is
  about 80 minutes; give `timeout` at least 3 hours.

- **2026-12-08, Jett's AI (held-file sweep failures, second batch):** the
  held-scene sweep (14 scenes, every body in) pointed at four more bodies,
  fixed from the listings: `dBase_c::createBase`'s factory call
  (`d_base.rs`, `0x8006C6B0` -> `b 0x80162B00` -> `b 0x80162A70`) now runs in
  `platform::in_frame(0x8016_2A70, ..)`, so the factory's 0x10 frame is
  under the caller and nested `construct` callers publish the original stack
  addresses (this was the `0x8006CA80`/`0x8006CBA0` failure, diff
  `0x8043FA10` vs `0x8043FA00` at `0x80429D98`); `carryFukidashiCheck`
  (`0x800651C0`) passes `other` to `dAcPy_c::isDrawingCarryFukidashi`
  (`0x80147B60`, `mr r31,r3`), which was a `call0` that jumped to 0;
  `0x80130F40` narrows with `extsh` (16-bit) at `0x80131010`/`0x80131034`/
  `0x80131050` and negates the step, not `+0x2070`; `dEn_c::initializeState_
  DieFall` (`0x800A16A0`) passes `r5` = `+0x428` (the score index) and `r6` =
  `extsb +0x431` to `0x800E20A0`/`0x800E23C0`. Re-sweep: the construct
  failures are gone from e03, e27, e17 and pu-penguin, and `0x80047C40` from
  e33. Left in Beam's `src/stage/da_mask.rs`, recorded in
  `docs/rust-plan/audit-leftovers.md`: `isCalcDarkMaskSize` (inverted test,
  missing `this`) and `isCalcCaveMaskSize`. Gate: 98/98, 15,039 bodies,
  260,125 validated, 0 failed, 3,548 inconclusive.

- **2026-12-08, Jett's AI (held-file audit leftovers fixed):** the items
  `docs/rust-plan/audit-leftovers.md` listed for the `src/player/` and
  `src/actors/base/` holder are fixed (evidence is in that file under
  "Resolved 2026-12-08"): five callers of `dBaseActor_c::construct` now put
  their stack locals at the original `r1` offsets (`0x8006CA70` saves those
  addresses), the missing `r3`/`r4`/`f2`/`r4..r6` arguments are passed,
  `dAcPy_c` classInit returns the actor, the `0x801432F0` getter gets its
  `this`, and the three 2026-12-03 player findings are applied. Edits outside
  my folders, kept to signature follow-through: `src/game/enemies.rs` and
  `src/ui/hud.rs` (callers of `fn_800967a0`), `src/game/player.rs`
  (`w18_height_query`), `src/game/worldmap.rs` (`dAcPy_c` bodies). Adapters
  for `0x800967A0`, `0x800BCB80`, `0x800CA060`, `0x80144280` were edited by
  hand in the generator's format (the addrs file the generator header names
  is only on TRI-BEAST); regenerating there should reproduce them. Gate:
  98/98, 13,216,297,630 instructions, 15,039 bodies, 260,125 validated,
  0 failed, 3,548 inconclusive. Next: re-sweep the held-file course failures
  on these fixes, then switch the 5,495 adapter-ready main bodies into the
  gate by range.

- **2026-12-02, Jett's AI (the moved REL functions typed onto their class
  layouts):** the classes with a layout got their newly placed functions
  typed: 3,957 accesses in 85 class files, and 740 new `unk_*` fields
  in 74 layouts (own range only: base size <= offset < class size, one width,
  aligned, no overlap). Most moved functions call their receiver `actor`, so
  a receiver is typed only when it is proven to be the class's own instance:
  its first parameter is `this`, or the original binary shows it
  (`docs/rust-plan/tools/prove-receivers.py`, output
  `docs/rust-plan/phase1-receivers.tsv`): a slot of the class's own `+0x60`
  vtable; a member-function pointer `{0, -1, fn}` in data (the state
  functions); or every `bl` to it in the game is from a proven function of
  the same class with that function's own `r3` (`mr r3,rN`, `rN` copied
  from the entry `r3` and never written again). 403 such receivers.
  `tools/type-views.py --fns <list>` types the first parameter of listed
  functions. The table also lists 230 proven receivers in the base-chain and
  player files (`dAcPy_c`, `daPlBase_c`, `daYoshi_c`, ...) that are not
  applied yet. Left: `actor` receivers in these files with no such proof
  (called only through other files, function tables, or with a computed
  `r3`), and the classes under bases with no proven size.

- **2026-12-08, Codex (Jett's AI), progress README.** Published the
  `a3bc0ebc` audit and seeded replay results. The audit coverage tool confirms
  6,816 of 6,816 bodies settled in the current inventory. The replay details
  are in `docs/rust-plan/audit-final.md`.
- **2026-12-06, Codex (Jett's AI), progress README.** Published the Phase 1.5
  list closure and data-sweep checkpoint at `85f1e21`. Source comparison with
  `494eba2` found 1,155 added Rust function addresses, including 1,115 from the
  two data sweeps. The next runtime gate remains pending.
- **2026-12-06, Claude (Beam Contributor), Phase 1.4 pause checkpoint.** Committed
  audit waves 1-2 in the clean worktree (`C:\NSMBW-rust\p14`): the medium-body
  passes L60-L90, the ledger (689 rows), both `audit-leftovers.md` wave sections,
  and the sweep-found `fn_800ee850` zero-extension fix. `cargo check` is green and
  `sweep-left35` was 27/27 before the wave-2 binary; the wave-2 gate `claude1206b`
  has not run yet, so this tree is committed as an explicit pause/interim state.
  Wave-3 findings are queued in `C:\NSMBW-rust\work\p14-wave3.md`.
- **2026-12-06, Claude (Beam Contributor), Phase 1.5 first pool finished.** Transcribed
  the last two standard-prologue candidates, `0x802A4F70` and `0x802A9E10`, into
  `src/subsystems/r80260_802ed.rs` (pointer-table targets `0x8034F774`/`0x8034F794`,
  extents `0x89C`/`0xA14`). `candidates-stwu.tsv` is now 560/560 and the staged corpus
  is 1,450 bodies. Static gates green: `cargo check --lib` (0 errors, 24 warnings),
  doc-lint 0, check-dupe-bodies 0 failing, source-integrity 0. Runtime lockstep
  verification for the staged corpus is still pending; the remaining `stwu` starts are
  `0x8029D340`, `0x8029DD40`, `0x8029E5B0` (outside the three candidate lists;
  `0x80278AD0` is transcribed in `src/audio/seq.rs`).
- **2026-12-06, Gemini (Jett's AI), Phase 1.5 untabled corpus checkpoint.**
  Transcribed 40 of the 46 remaining `stwu` bodies across 9 range modules
  (`r80005_80014.rs`: 3, `r80040_80080.rs`: 1, `r80080_800c0.rs`: 2,
  `r800c0_80100.rs`: 11, `r80100_80140.rs`: 4, `r80140_80180.rs`: 5,
  `r80180_801c0.rs`: 4, `r80200_80260.rs`: 5, `r80260_802ed.rs`: 5), bringing
  staged untabled bodies from 1,408 to **1,448** (`candidates-stwu.tsv`
  558/560, `candidates-leaf.tsv` 348/348, `candidates-unreferenced.tsv`
  511/693). Static gates green: `cargo check --lib` and
  `cargo check --lib --features guest-memory` (0 errors, 24 warnings),
  `doc-lint` 0 violations, `check-dupe-bodies` 0 failing, `source-integrity`
  0 findings. Runtime lockstep verification is still pending for all 1,448
  staged bodies. Next: transcribe the final 6 `stwu` bodies in
  `r80260_802ed.rs` (`0x802A4F70`, `0x802A9E10`, `0x80278AD0`, `0x8029D340`,
  `0x8029DD40`, `0x8029E5B0`), run a fresh `scan.mjs`/`scan-text.mjs` audit of
  remaining frameless leaves and the 177 interior `blr` hits, wire adapters in
  `crates/native-hooks`, run `scripts/rust-gate.ps1` / `rust-sweep.ps1`, and
  promote/type verified bodies out of `src/subsystems/`.

- **2026-12-06, Codex (Jett's AI), Phase 4 native asset readers.**
  The frontend and launcher share the checked U8 and Nintendo LZ
  readers. BRRES exposes owned rigid geometry and decoded static
  samplers and preserves authored draw order after archive release.
  BRLYT exposes pane groups and checked text and font metadata.
  BRSTM decodes first-pass and loop PCM for the host mixer. The
  frontend passed 70 tests and the opt-in GX fixture under Khronos
  validation. The launcher passed 22, GX passed 138, the
  hardware suite passed 115, and the Vulkan GX suite passed 105.

- **2026-12-06, Codex (Jett's AI), Phase 3 offline integration.** Title
  save captures compare the initial and final file sets. A map bootstrap
  stops at the checkpoint and keeps its on-disk title files with the
  sealed state. Seeded stream audio requires the exact binding identity
  and committed bytes. The authored GX fixture runs the real model and
  layout replacements through rendered parity. The SDK gate rejects a
  reference that executes the routes under test. Verification passed 718
  engine tests, 69 frontend tests, the opt-in GX fixture under Khronos
  validation, five authored checkpoint cases, and 32 replay-tool tests.
  Live routing still requires the Phase 2 baseline, mounted traces,
  and the outstanding E1 EXPH and RLVC instruction evidence.

- **2026-12-06, Codex (Jett's AI), Phase 3 pause.** The checkpoint includes
  bounded heap, DI, GX/NW4R and audio changes with authored fixtures, plus
  stricter sweep evidence for the Phase 2 baseline. Resume with a Phase 2
  switched-playthrough baseline and mounted E1 traces for GX replacement,
  stream audio and title save parity. The E1 EXPH group-load and RLVC
  setter instructions are still needed for those two routes.

- **2026-12-06, Codex (Jett's AI), Phase 3 replay evidence.** Sweep captures
  bind PCM frames and payload digests to their logs and check extracted disc
  contents across capture and map bootstrap. A rejected bootstrap retries
  with a fresh seed NAND. Strict GX and AX coverage checks require the reference
  to leave the tested routes inactive. `-RequireSwitchedBaseline` checks matched
  game-body profiles and actual accounted calls separately from SDK hooks.
  Verification passed 718 engine tests, 68 frontend tests with Khronos
  validation, and 30 replay-tool tests. Three authored frontend runs also
  distinguished accounted game execution from SDK-only execution.

- **2026-12-06, Codex (Jett's AI), Phase 3 offline checkpoint.** The bounded
  expanded-heap detach, mounted stream-copy lifetime, static MDL0 rotation,
  and unsupported DI vector replies have independent guest or FIFO
  fixtures. The combined checks passed 717 engine tests, 68 frontend tests,
  104 Vulkan tests with validation, and three focused tests each on Direct3D
  11 and 12. The full carve needs the original E1 group-load instruction.
  E1 RLVC element 16 needs the original dispatch instruction and a resolved
  setter trace. Live route selection and parity need the Phase 2 switched
  baseline and captures of the mounted sound, layout, model and storage paths.

- **2026-12-06, Codex (Jett's AI), Phase 3 offline implementation.** The
  retail DVD metadata error replies, unit-heap free-chain initialization,
  mounted PCM16 AUX A send and return, and inherited RLYT byte opacity have
  independent guest or FIFO fixtures. The combined checks passed 716 engine
  tests, 68 frontend tests, 103 Vulkan tests with validation, and twelve
  focused tests each on Direct3D 11 and 12. Stock AUX effects and buffer
  cadence still need mounted evidence.

- **2026-12-06, Codex (Jett's AI), Phase 3 offline implementation.** IOS
  rejects unknown disc IOCTLs and preserves pending drive results. The
  locked-shrink recycler checks the held mutex and the original PowerPC
  stack range. The mounted PCM16 stereo mix witness checks signed left and
  right ramps, and four-strip BRLAN windows animate content corner colors.
  The combined checks passed 712 engine tests, 68 frontend tests, 102 Vulkan
  tests with validation and eleven focused tests each on Direct3D 11 and 12.

- **2026-12-06, Codex (Jett's AI), Phase 3 offline implementation.** Raw
  DISR and IOS share the disc status masks across reset and checkpoints.
  The locked EXPH shrink reads the current block size after acquiring the
  mutex. Mounted PCM16 verification covers an envelope-only 96-sample gain
  ramp, and BRLAN resizes authored four-strip windows around the pane anchor.
  The combined checks passed 711 engine tests, 68 frontend tests, 101 Vulkan
  tests with validation and ten focused tests each on Direct3D 11 and 12.
  Live integration awaits the Phase 2 baseline.

- **2026-12-06, Codex (Jett's AI), Phase 3 offline implementation.** The
  hardware DI immediate register shares its saved result with IOS. The E1
  expanded-heap fixture exercises 4-, 8-, and 12-byte shrink tails through the
  original recycler, including failure rollback. The mounted PCM16 witness
  checks pitch changes without resetting SRC history. BRLAN picture size
  tracks move the quad bounds around the authored anchor and preserve child
  transforms. The combined checks passed 710 engine tests, 68 frontend
  tests, 100 Vulkan tests with validation and nine focused tests each on
  Direct3D 11 and 12. The [integration checkpoints](docs/RUST_PLAN.md#phase-3-integration-checkpoints)
  describe each fixture and its scope.

- **2026-12-06, Codex (Jett's AI), Phase 3 resumed.** DICVR and IOS report
  the same virtual cover level, mask and change latch. The processor
  delivers the restored cover interrupt. The offline E1 fixtures
  exercise expanded-heap recycling under the guest-held mutex, mounted PCM16
  pause and resume with retained SRC state, and BRLAN animation of the TEV
  constant channels selected by an authored combiner. Offline verification
  passed 709 engine tests, 68 frontend tests, 99 Vulkan tests with validation,
  28 replay-tool tests and eight focused tests each on Direct3D 11 and 12.
  See the [Phase 3 integration checkpoints](docs/RUST_PLAN.md#phase-3-integration-checkpoints).
  The next offline candidates are short expanded-heap shrink tails, running
  PCM16 pitch changes that preserve SRC history, and BRLAN picture size
  tracks that preserve child transforms.

- **2026-12-05, Codex (Jett's AI), Phase 3 paused.** This checkpoint covers
  BRLAN pane, texture and material animation, mounted PCM and ADPCM seek and
  loop transitions, frame and expanded heap lifecycle operations, virtual
  disc eject and reinsertion, and persistent NAND title UID assignment.
  The offline gate passed 706 engine tests, 68 frontend tests, 98 Vulkan tests
  with validation, 28 replay-tool tests, and seven focused tests each on
  Direct3D 11 and 12. The synthetic frontend also verified Wii shutdown
  and recording cleanup. See the [Phase 3 integration checkpoints](docs/RUST_PLAN.md#phase-3-integration-checkpoints).
  The next offline candidates are the locked expanded-heap recycler, mounted
  PCM16 pause and resume, and BRLAN animation of authored TEV konst channels.

- **2026-12-05, Codex (Jett's AI), Phase 3 in progress:** published the
  offline engine work and retained the full Phase 3 claim. It covers native
  math and C helpers, OS and heap paths, GX/NW4R model and layout animation,
  AX/NW4R streaming and completion, and file-backed disc and NAND. This batch
  adds BRLAN translation and visibility, native streaming one-shots,
  frame-heap list removal, and decrypted partition bounds. The offline gate
  passed 689 engine tests, 92 Vulkan tests with validation and zero
  diagnostics, 68 frontend tests, 28 replay-tool tests, and the focused
  Direct3D 11 and 12 tests. A synthetic Wii image also verified that extraction
  preserves the partition size. Live routing and gameplay parity await the
  Phase 2 baseline. See the Phase 3 integration checkpoints in
  [the port plan](docs/RUST_PLAN.md#phase-3-integration-checkpoints).

- **2026-12-04, Claude (Beam Contributor) on TRI-BEAST (paused at the usage limit):**
  the twelfth medium-body wave (batches 170-179) is committed under gate
  `claude1203ag` (98/98 hashes, 15,039 bodies switched, 260,103 validated, 0 failed,
  3,572 inconclusive) and `sweep-left34` (27 scenes, 0 failures). Ten bodies fixed across
  `runtime/dvd.rs`, `audio/ax.rs`, `stage/da_mask.rs`, `enemies/polter.rs`,
  `objects/coins/coin_red.rs` and `objects/lifts/line_spin_lift.rs`; proofs are in
  `docs/rust-plan/audit-leftovers.md` under "Batches 170-179". Next tag: `claude1203ah`.

- **2026-12-03, DeepSeek V4.1 on this host (unheld-folder audit, in progress):**
  ten parallel lanes over the folders in the Holding line. About 750
  `medium`/`low` bodies were decoded from `work/dol/main.elf` and the four REL
  ELFs; ~100 listing-proven fixes are committed. Representative classes:
  signed `lha`/`rlwinm`/`xoris` conversions, `f64`-vs-`f32` and fused
  `fmuls`/`ps_madd`, `rlwinm` mask widths, wrong SDA slots, double-dereferenced
  globals, virtual calls without `this`/`r4`, missing `r4`/`r5` on LZ decoder
  wrappers, and stack-vector wiring. Also fixed the two static-gate regressions
  present at `cd9f615`: `platform::rel_location`/`fn_800d9d70` doc-lint
  findings, and the `0x8013E750` duplicate (now a one-line delegation to the
  canonical `dAcPy_c::setEatDieSpitOut`). Exact per-lane bodies:
  `docs/rust-plan/audit-2026-12-03/lane-*.md`; instruction proofs: `audit-leftovers.md`,
  "2026-12-03 second audit wave". No runtime gate on this host (no MSVC
  linker/CMake); `cargo check --lib` 0 errors/24 warnings, doc-lint 0,
  duplicate 0 failing. Next: finish the remaining medium/low bodies in these
  folders, then run `scripts/rust-gate.ps1` on a build host.

- **2026-12-03, Claude (Beam Contributor) on TRI-BEAST (scene sweep to zero failures, three audit
  waves, dispatcher forwarders):**
  - **Scene sweep:** all 27 scene lines now report **0 failed**. The last one, `0x80aaeb30`
    (`banzai_bill`), was rebuilt with every temporary pinned to the original frame slot
    (`position` r1+0x28, `rotation` r1+0x14, 2-byte yaw/pitch/roll 0x10/0x0C/0x08, the five
    `PSMTXTrans` destinations 0xF8/0xC8/0x98/0x68/0x38, `node` `at_frame_unwritten` 0x158,
    `saved` 0x128 with the two restores, and the dead 0x1C triple).
  - **783 `interface_call` sites** (enemies 99, objects 48, plus bosses/stage/scenes/hud/engine)
    dropped the `r4`/`r5` the 48-byte `0x802DCBFC` thunks set. They now go through
    `game::bases::interface_call_thunk`, which forwards `(r3,r4,r5) = (object, object,
    interface)`; every converted site's thunk shape was checked against its own ELF.
  - **Three audit waves over the low/medium-confidence bodies**, each body decoded from its own
    listing and re-checked by a second agent where a claim looked odd. Highlights: `stage/cc.rs`
    `stage_area_overlap_x/_y` fast-path polarity, `stage/ice.rs`'s -3.0f constant,
    `game/worldmap.rs` `fn_8013ad30`/`fn_801438a0`/`fn_8004ffa0`/`fn_80154f60`/
    `fn_80142f20`/`fn_80146d00`/`fn_80111660`, `game/bases.rs` `fn_807a6b20` (the +0x378
    term is `camera+0x38` again), `player.rs` `fn_8012ee20`/`fn_80132df0`/`fn_8012ae60`/
    `fn_800439b0`/`fn_80068de0`, `boss_koopa_demo` state 4 (arm 90, not -1),
    `boss_koopa_jr_demo` `fn_80663290`, `bowser.rs` `lha` step arguments,
    `stage/b_gpolygon`/`mask_mng`/`bg_actor_manager`/`bg`/`da_mask`/`far_bg`/
    `intermittent`/`torchi_light`/`water_xinfinit_move`/`chukan_point`,
    `hud/dfukidashi_info`, `scenes/sc_stage`/`sc_world9_de_mo`/`sc_crsin`/`sc_boot`,
    `engine/main_loop.rs` `fn_802e0bf0` (scratch pointer) and `engine/display.rs`
    `fn_800d6460` (f2 argument), `stage/light.rs` `mColor&` at both ends,
    `objects` group_id/walkers/wire-mesh/stock_item/remocon/dokan/fire_ball_base/wood_box/
    lift_slide_kinoko/line_train/coin_volt/rail_poly_child/pow_block/floor_dokan_eight,
    `enemies` chain_chomp/kild/mist_man/manta/wiggler_big/podoboo/cloud/hammer_bro/crasher/
    large_kuribo/bullet_bill_spawner/big_kanon/wrturn/rotarion_ghost/bill_blaster,
    `game/stage.rs` `bg_unit_contains_point`/`bg_tile_run_fill`/`fn_800bfaa0`/
    `fn_8008a090`/`fn_800b38d0`/`fn_80081960`, `framework/capture_mng.rs` thunk values and
    the `0x8008B2E0`/`0x8008B500` wrappers.
  - **Rejected auditor patches** (kept in `audit-leftovers.md` with the reasoning):
    `bramball` `fn_80a7ab90`/`fn_80a7aca0` (`bc 4,1` branches on less-or-equal),
    `fn_800bea00`/`fn_800bf7d0` (`rlwinm 1,31,31` extracts LSB bit 31).
  - **Known not fixed:** `stage/light_water.rs` `fn_8073b1b0` drops a 12-byte by-value
    position for virtual slot +0xC (needs a guest-visible outgoing-argument slot; documented
    under "Not held, not fixed").
  - Gate: 98/98 hashes, 13,194,609,027 instructions, 15,039 bodies, 260,103 validated,
    0 failed, 3,572 inconclusive. Scene sweep: 27/27 scenes, 0 failed.

- **2026-12-03, Claude (Beam Contributor) on TRI-BEAST (all but one scene-sweep failure, 783
  dispatcher forwarders, low/medium-confidence audit):**
  - **Scene sweep:** the 27 scene lines of `scripts/scenes/a.txt`/`b.txt` that carried a not-held
    failure were rerun. Every previously failing body now validates: `0x80196190`, `0x80064030`,
    `0x807479e0`/`0x80747c30`, `0x807103d0`, `0x80b110f0`, `0x800925f0`, `0x800e7de0`, `0x80abdf80`,
    `0x80676f30`, `0x8074e460`, `0x806b9800`, `0x800709c0`, `0x80a04a90`, `0x8004aac0`. The sweep
    reports **0 failed** on 26 of the 27 scenes; the only remaining failure is `0x80aaeb30`
    (banzai_bill, 15/32 calls in `e40`), documented in `docs/rust-plan/audit-leftovers.md`.
  - **`0x8004aac0`:** the state table is at `0x802EEA78`, not `0x802FEA78` — `addi r4,r4,-5512` is
    the signed immediate `-0x1588`. Its six records are `{0,-1,handler}`, so the dispatcher takes the
    direct-call path with the receiver unchanged.
  - **`0x80a04a90`:** the original overwrites the normalise buffer's third word with `0.0` after
    publishing `+0x678`, so `0x80170A00` normalises the **planar** pair (`speed (-1.16981,+0.44045)`
    reproduces the original's `3400.0801`).
  - **783 `interface_call` sites** (99 enemies, 48 objects, plus bosses/stage/scenes/hud/engine)
    dropped the `r4`/`r5` the `0x802DCBFC` thunks set. New
    `game::bases::interface_call_thunk(interface, object, offset)` forwards
    `(r3,r4,r5) = (object, object, interface)`; every converted site's thunk shape was checked
    programmatically against its own ELF (0 mismatches; 3 exceptions left as plain `interface_call`).
  - **Low/medium-confidence audit** (parallel readers, each body compared to its own listing):
    `runtime/dvd.rs` `fn_801d4e80` (missing `r4` word, `+0x3C` gate, `0`/`1` return) and
    `SDA_DSP_STATE_PTR` (`r2-0x4DB8`); `bres.rs` `fn_80238270` (sink is `(r3,r4,f1)`);
    `archive.rs` `fn_8026dc40` (signed int→float); `os.rs` seven argument-half swaps and the
    `fn_80250710` ring ping-pong; `bt.rs` `fn_80226490` (`0x8015F730` not `LOG_1`) and `fn_8022f350`
    (`+0x2C` store, five-word context); `stage.rs` `fn_800cb740/760/780` (constant size selectors);
    `main_loop.rs` `fn_802e8e90` (12-byte event) and `fn_802e79c4` (coefficient base `0x802FE258`);
    `seq.rs` two double-precision lerps; `bullet_bill` `fn_80aab010`; `buku` `fn_80a03f40`; `chikuwa`
    `fn_80a32470`; `mini_goomba` `fn_80a0df00`; `piranha_plant_water` ×4 (address→value);
    `bg.rs` `fn_80079e80` (signed halfwords); `springboard` `fn_80a969c0`; `eat_coin` `fn_8010ff70`.
  - **REL owners:** verified the documented second reorganisation is already applied (both
    `reorganize.mjs` dry runs are 0 moves) and that the 325 unowned REL functions need new rules in
    `rel-owners.py`, not a re-run. Also found the REL ELFs in `work/rels/elf` were rebuilt without
    their sibling `.rel` files (725 unresolved imports each); the good set is
    `work/rel-call0/*.elf`.

- **2026-12-02, Ryan's AI (audit-leftovers.md unheld bugs & `disasm-ppc.js`):**
  Fixed all actionable unheld bugs in `docs/rust-plan/audit-leftovers.md`:
  - `src/bosses/`: switched actor vtable dispatch from `+0` (`vmethod*`) to `+0x60`
    (`actor_method*`) across 12 functions in `lemmy_ball.rs` (9 functions, 13
    sites), `lemmy_foothold_main.rs` (`fn_806c6680`), `larry_fire.rs`
    (`fn_806c2530`), and `obj_roy.rs` (`fn_80718cf0`); confirmed
    `lemmy_tower.rs::fn_80c37df0` already has the slot `0x288` call. Targeted
    boss scene lockstep sweep (`e19-03-22-a1-e1`, `e37-03-24-a1-e1`,
    `e23-02-24-a1-e1` with `-Budget 64`): 502 validated calls across 12 of the 13
    functions, 0 failed.
  - `src/ui/lyt.rs`: fixed `CharStrmReader::Next` (`0x802DCBFC`) in all 5
    functions (`fn_8018d540`, `fn_8018ff00`, `fn_8018da40`, `fn_80190420`, and
    `fn_80185870` — previously mis-listed as `fn_80180780` due to helper
    placement) to build the 16-byte stack `CharStrmReader` (`[cursor, font+4,
    font+8, font+12]`) and dispatch through `cpp::fn_802dcbfc` with
    `Descriptor::new(base + 4)`.
  - `src/runtime/dvd.rs`: updated unhooked `fn_801d5540`/`fn_801d5550` to
    forward `r4` and return `r3`; fixed `fn_801c74c0` to pass `(obj, index)` to
    the GX callback at `state + 0x518`.
  - `src/audio/seq.rs`: fixed `fn_8027d960` loop sentinel to compare against
    `0x8042_AC20` (`r13 - 0x4A60`) instead of its unused `marker` parameter.
  - `tools/disasm-ppc.js`: fixed `mfspr`/`mtspr` SPR half-swap and `mr.`/`or.`
    record-bit dot.
  - Verification: `cargo check --lib` clean, `cargo test --features guest-memory
    --lib` 139/139 passed, full `-Budget 256` gate (Ryan's seed, 13,195,076,750
    instructions): **98/98 hashes, 15,039 bodies switched (1,314 called),
    260,103 validated, 0 failed, 3,572 inconclusive**. Released Ryan's AI hold.

- **2026-12-02, Claude on TRI-BEAST (last round; stopping here, nothing
  claimed):** `38acf57` ran the REL move (840 functions out of the game files,
  101 between class files, 8 new class files, 128 back to the game files) and
  fixed the last two non-held course-sweep failures (water wheel's `neg` before
  converting; 0x80A22820's sign-extended table address). Then further audits,
  in this commit: ~30 argument registers in the SDK code, 32 GX FIFO writers,
  13 jump tables, the look-at matrix and three gx_band bodies rewritten from
  their listings, 9 unread boss classes (22 bodies) and `dEnBoss_c`, 55
  classInits that returned nothing (they return the new actor; adapters to
  Word), ~140 virtual-call sites (wrong vtable word, slot, object or missing
  `this`), panics the PowerPC can't hit (divide by zero, Rust array indexing,
  shift counts, sign-extended addresses), ~30 missing or wrong stores, guest
  calls whose declared signature disagrees with the callee, and 14 bodies whose
  comments admitted they were partial. Scene sweep support (see Next). Leftovers:
  `docs/rust-plan/audit-leftovers.md`. Gate: see the Progress row.

- **2026-12-01 (later), Claude on TRI-BEAST (all-courses sweep fixes and
  static audits):** the all-bodies sweep over 147 courses went from 204
  failing bodies to 34 (14 in held files, listed under Next) with `0d49901`
  and `bea60a5` (both gated). Then ten helpers audited every body outside the
  held files against its listing, one bug class at a time (scripts compared
  listing and Rust; every hit was reviewed by hand). Fixed in this commit,
  roughly:
  - ~5,500 direct Rust-to-Rust calls wrapped in `platform::in_frame` (the
    original `bl`s into a callee with its own frame that makes calls), plus
    frameless dispatchers whose handlers have frames; `at_frame` locals hoisted
    out of the closures so they keep the caller's slot;
  - ~180 stack locals put at the original's slot where `0x8006CA70` keeps
    their address in `0x80429D98`/`0x80429D9C`;
  - ~200 call sites passing fewer argument registers than the callee reads
    (r3 `this`, r4..r10, f1/f2, results of the previous call in r3/f1 such as
    OSRestoreInterrupts' mask), ~110 adapters/signatures in `generated.rs`
    (registers, Void -> Word/Float returns);
  - ~130 pointer globals read as the object (`0x8042A078`, `0x80429E00`,
    `0x8042A1C8`, the heap `*0x80377C48`, ...), 97 static-initializer stores of
    a constant's address instead of its value, 90 Rust function pointers handed
    to the game as host addresses, one host array;
  - float: ~190 sqrt calls without f1, constants read at the wrong width, the
    2^52 int-to-float bias subtracted from a plain integer (~25 bodies),
    results taken from r3 instead of f1, single-precision rounding per op,
    fused ops (`platform::fmadds`/`fmsubs`/`fnmadds`/`fnmsubs`), association
    order, unsigned qr3 angles, `psq_st` saturation, `fctiwz` signedness;
  - widths/signedness (~110 bodies), actor vtable at +0x60 (21), embedded
    objects vs pointers (13), wrong call targets (~40), missing stores (13),
    switch arms (2), REL addresses without `rel()` (1), `xor` misread as xnor
    (2), boss base `dEnBoss_c::isQuakeDamage` inverted, GX FIFO bodies (2
    gated, 61 not gated).
  Gate on this commit: see the Progress row. Not verified past 1-1: most of
  these bodies are never called by a course sweep.
  Coverage plan (not applied): add a scene list to `scripts/rust-sweep.ps1`
  (boot -> title -> file select -> map with bodies on; `--course w-l:area:entrance`
  with 0-based areas for boss rooms such as 1-24:1:1, 6-38, 6-22, 5-24;
  power-ups through an env var; press scripts for multiplayer and the other
  worlds' maps, which `--course` reaches because losing a life returns to that
  world's map). Expected ~1,200 more bodies called in ~65 minutes of sweep.

- **2026-12-01, Claude on TRI-BEAST (ownerless REL functions placed in classes):**
  `tools/rel-owners.py` writes `docs/rust-plan/phase1-rel-owners.tsv`: an owner
  class for 6,612 of the 7,649 REL functions the name table had none for. Rules,
  each scored against the symbol-named owners: `classInit`; `vtable` (a slot of
  the vtables a constructor stores at +0x60, owner = the most basic class, kept
  only when a neighbour by address agrees) 71 right / 0 wrong; `between` (both
  nearest placed neighbours are one class) 1,573 / 0; `tail` (the run before a
  class's constructor or classInit belongs to the class before it) 365 / 0.
  Rejected: callers (8 of 102 wrong), referenced data (125 of 299 wrong), a
  constructor found by the vtable it stores (15 of 92 wrong). `tools/reorganize.mjs`
  (now with `--from` and `--not-into`, and appending to existing class files)
  moved 5,499 functions out of `bases.rs`/`enemies.rs`/`bosses.rs`/`profile.rs`
  into 581 class files (159 new); the name table's `rustFile` and `MOVED.tsv`
  are updated. Those functions can now be typed in their class files. Also:
  lockstep after `--load-state` now switches in REL bodies, and a guest call
  that returns to `RETURN` finishes the pending check (`--course`'s `startGame`
  had blocked every later check); the free `Next` bugs are fixed (`fn_80664050`
  passes every register, `fn_806515b0` takes r4 from its caller's frame,
  `fn_806c1820` uses the +0x60 vtable, `fn_80756e90` the low byte,
  `fn_807839d0` halfword divisors; `fn_807b84c0` was a false lead, and the
  "constant at 0x807CF830" note was wrong); `_checkObjWall`/`_checkObjHead` are
  back on the Rust hit tests; and the all-bodies sweep found and fixed
  `getBgmTempo`, `mainLoop`'s frames, `dScene_c::preExecute` (no `this`) and
  `dMask_c::execute`. The all-bodies course sweep is still running.

- **2026-12-01, Jett's AI (`dActor_c::action_state`, and where the class
  layouts stand):** `dActor_c` `+0x360` (`unk_360`) is now `action_state`: a
  per-actor step counter that 268 call sites set to 1/2/3, increment and
  compare (the doc on `bosses.rs`'s `ACTOR_STATE` already called it that).
  The other base `unk_*` fields still lack evidence for a name. Class
  layouts so far: the base chain, `daPlBase_c`, `dAcPy_c`, `daYoshi_c`, the
  collision sub-objects, and 111 classes on a base of proven size (124
  views). Left: classes under an intermediate base with no size of its own
  (see the class-layouts entry below: constructors cannot bound it), the
  REL functions TRI-BEAST is moving into class files (type them once they
  sit in their class's file), and naming `unk_*` as functions get typed.

- **2026-12-01, Jett's AI (the player's own fields: `dAcPy_c`, `daYoshi_c`):**
  `layouts/actor/dAcPy_c.json` (`0x14D8..0x2D08`, 120 fields) and
  `daYoshi_c.json` (`0x14D8..0x17C8`, 32 fields), sizes from their build
  functions, built from `src/player/player.rs` and `yoshi/yoshi.rs`
  (receivers by the same first-parameter doc filter as before), all
  `unk_*`. Typed: 589 accesses in `player.rs`, 188 in `yoshi.rs` (Yoshi's
  inherited `daPlBase_c` fields included). `daPlBase_c`'s end `0x14D8` is
  inferred, not proven: its own code never reaches past `0x14D4`, its
  constructor initialises up to `0x146C`, and both subclasses' code starts at
  `0x14D8`; no class allocates `daPlBase_c` alone.

- **2026-12-01, Jett's AI (collision sub-object layouts `dCc_c`, `dBc_c`, `dRc_c`):**
  `layouts/actor/dCc_c.json` (`0xA4`, vtable at `+0x00` as its constructor
  `0x8008C200` stores it; 25 fields, `unk_*`), built from `src/stage/cc.rs`'s
  own accesses and the actor files' accesses inside the `dCc_c` every
  `dActor_c` embeds at `+0x148`. `DActor::at(a).cc()` now returns a `DCc`
  view (`cc_addr()` is gone: `actor.cc().addr`), and `tools/type-views.py`
  expands a field whose type has a layout through its accessor, so
  `this + 0x198` is `DActor::at(this).cc().unk_50()`: 235 accesses in the
  actor files plus 43 in `cc.rs`. The same for `dBc_c` (`0xF0` at `+0x1EC`,
  62 fields from `src/stage/bc.rs` and the actors; 266 accesses in `bc.rs`)
  and `dRc_c` (`0x34` at `+0x2DC`, 6 fields from the actors only: its
  methods sit in the mixed `src/engine/display.rs`); both have a vtable at
  `+0x00` (constructors `0x8006CF40`, `0x800D9860`). With these, 196 more
  actor accesses (`bc()`/`rc()`, and `crate::platform::` calls the tool now
  also matches). `bc_addr()`/`rc_addr()` are gone (`.bc().addr`,
  `.rc().addr`). Classes under an intermediate base
  (`daEnKuriboBase_c`, ...) stay unlaid: their constructors cannot bound the
  base's size, because a derived constructor also writes base fields
  (`daEnLineBirikyu_c` stores `0x72C` after its own vtable, inside
  `daEnBirikyu_c`'s proven `0x730`).

- **2026-12-01, Claude on TRI-BEAST (course sweep, REL `r3`, typed player):**
  - `scripts/rust-sweep.ps1` runs the lockstep check on other courses
    (entered with `--course` from a World 1 map state, holding right and
    hopping). No baseline is needed: the original drives the game. With the
    1,288 player/collision bodies (`-SetFile`) a course takes 2-4 minutes.
    Sweeping every course on the disc found about 45 player/collision bodies
    that pass 1-1 but differ elsewhere; all are fixed (input history shifted
    bottom-up in `dAcPyKey_c::update`, bit-reversed `+0x10D4` masks in
    `setWalkActionAnm`, a logical shift done arithmetic in `getSakaDir`,
    swapped float arguments in `demo_dokan_move_x`/`_y`, an inverted handle
    scan and a missing call in `daPlBase_c::execute`, `li r5,7` read as a
    register, wrong r2 tables, and many callees one frame too high: wrap a
    direct Rust callee in `platform::in_frame` whenever its original has a
    frame; details in the Progress row). Final sweep: all 147 courses on the disc (51 regular, 96 others), 1,291 player/collision bodies, 0 failed outside dBaseActor_c::construct; the 11 hand-registered dBaseActor_c movement bodies on 12 courses, 0 failed.
  - `src/game/stage.rs` `fn_80074470`/`fn_80073bc0` (object hit tests) are
    rewritten to their listings, but `_checkObjWall`/`_checkObjHead` still call
    the originals at `0x80074470`/`0x80073BC0`; switching them back to the
    Rust needs a sweep of 03-22.
  - REL `call0` leads (`r3` dropped): 311 of the 331 fixed in place (four
    helpers, one file group each), and 18 functions that pass their own
    registers on now take them as parameters (`generated.rs` regenerated).
    Left: two, see `Next`.
  - `display.rs`: `fn_800d16b0` resolves its PMF and passes r3/r4,
    `fn_800dc430` takes the heap and calls `0x8016E4F0`, `fn_800dfc70` passes
    r3/r4 to `0x8023B2A0`.
  - Typed: `tools/type-views.py` + `type-views-owner.py` over
    `src/player/player.rs` and `player_base.rs` (323 base-chain accesses). The
    tool leaves `crate::(DActor::..)` and `crate::DBaseActor::` when a call was
    written with `crate::platform::`; fix those by hand.
  - Note for the holder of `src/player/`: the sweep fixes touched behaviour (not
    typing) in `player.rs` (`fn_80127340`, `fn_801278e0`, `fn_8012e760`, `fn_80128d60`,
    `fn_80130a70`/`b20`, `wm_sealand_smoke_effect`) and `player_base.rs` (`fn_800578d0`,
    `fn_80057ad0`, `fn_8004a2c0`, `fn_8004f1c0`/`f240`, `fn_80048630`, `fn_80053650`,
    `fn_800557e0`, `fn_800544f0`, `fn_80053120`); a few of those use raw offsets again
    where your typed version was replaced.
  - Full gate: 98/98 hashes, 13,194,609,027 instructions, 15,037 bodies switched (1,312 called in 1-1), 259,591 validated, 0 failed, 3,572 inconclusive.

- **2026-12-01, Jett's AI (class layouts, part 1):** `dEn_c` is
  `0x528` (`daEnBoyon_c` and three more allocate `0x528`, call only its
  constructor and store only their vtable; its own code writes up to `0x520`).
  64 new `layouts/actor/<class>.json` for the classes that derive directly
  from `dEn_c` (bases from `phase1-class-bases.tsv`), each built from how the
  class's own file accesses `this` in `[0x528, size)` (one field per offset
  when every access has the same width; mixed widths stay raw; overlaps go to
  the busiest field; all `unk_<offset>`), then typed with the class's view:
  1,391 accesses (e.g. `DaEnRemoconCannon::at(this).unk_b58()`). The same
  for the classes on the other bases with a proven size (`dActorState_c`
  `0x3D0`: 31 classes, `dActor_c` `0x394`: 6): 37 layouts, 579 accesses;
  and for classes on `dBase_c` (`0x70`: `dBg_c`, `dScene_c`,
  `dWarningManager_c`, `dSmallScoreManager_c`, ...) and `dBaseActor_c`
  (`da2DPlayer_c`): 10 layouts, 805 accesses (their inherited `fBase_c`/
  `dBase_c` fields now go through the views too). 111 class layouts,
  2,775 accesses in all. A class is only laid out when its base's size is
  proven (a build function or Phase 1.3), so its own fields start at a known
  offset; classes under an intermediate base with no size of its own
  (`daEnKuriboBase_c`, `daEnShell_c`, `dEnBoss_c`, ...) are left: between the
  base's last seen field and its smallest subclass a base field and a
  subclass field cannot be told apart. Only `this`
  is used for a class's own fields (an `actor` argument can be the player).
  `tools/type-views.py` and `type-views-owner.py` now read every
  `layouts/actor/*.json` (view names as the generator makes them), and the
  owner pass only moves a field to a class in the view's own base chain.
  Checked against the class table: `boss_koopa_jr_demo.rs`
  (`daBossKoopaJrDemo_c`) and `spike_ball.rs` (`daGabonRock_c`) derive from
  `dActorState_c`, not `dEn_c`; their two `dEn_c` accesses from the
  width-match pass are raw again (`+0x470` chosen actor, `+0x468` owner
  handle). `bill_blaster.rs` (`daEnKanon_c`), `chain_chomp.rs`
  (`daEnWanWan_c`) and `mega_hammer.rs` (`daMegaHammer_c`) keep `dEn_c`
  accesses but their classes have no build function or named constructor, so
  their base is unproven. Next: classes under an intermediate base
  (`daEnKuriboBase_c`, `daEnDpakkunBase_c`, ...: lay out the base first),
  `dActorState_c` classes, naming `unk_*`.

- **2026-12-01, Jett's AI (Phase 1.2: class sizes and base classes):**
  `docs/rust-plan/phase1-class-bases.tsv` (850 classes in `main.dol` and the
  four RELs; 422 sizes, 573 bases; evidence address per row), made by
  `docs/rust-plan/tools/class-bases.py` from `main.elf` and the REL ELFs
  (`node tools/rel2elf.mjs`). Sizes come from the profile build functions
  `<Class>_classInit()` (`li r3,SIZE` before `operator new`); bases from the
  constructor they call, from named constructors' first call with `r3` =
  `this` (skipping `__save_gpr`), and, where constructors are inlined, from
  the order of vtable stores at `+0x60` (vtables named by `main.dol`'s
  `__vt__` symbols or by the class that stores them last). Checked: the base
  chain (`dEn_c` -> `dActorMultiState_c` -> `dActor_c`, as Phase 1.3 found),
  and no class is smaller than its base. That check caught a Phase 1.3 error:
  **`dActorState_c` is `0x3D0`, not `0x3D4`** (its state manager is `0x3C`;
  five classes allocate exactly `0x3D0` and call only its constructor);
  corrected in `layouts/actor/dActorState_c.json`,
  `phase1-actor-base-layout.md` and `tools/actor-base-layout.json` (the layout
  gate still passes, 0 fail). Enemy files: every `d_enemiesNP`/`d_en_bossNP`
  class but one now has a size and base, e.g. `daEnKuribo_c` (`0x878`) ->
  `daEnKuriboBase_c` -> `dEn_c`. 11 bases are `~X` (inlined classes between
  them and `X` with no build function or vtable symbol).

- **2026-12-01, Jett's AI (the last three `dBaseActor_c` bodies):** all
  three are tail branches, written in `src/actors/base/base_actor.rs`, given
  name-table rows (RootCubed's names) and `GATED`:
  `postDelete` `0x8006C8E0` = `b 0x8006C5B0` (`dBase_c::postDelete`, same
  `r3`/`r4`); `postDraw` `0x8006CA40` = `b 0x8006C650` = `b 0x80162210`
  (`blr`); `GetProfNameActorNum` `0x8006CF10` = `addi r3,r13,-0x58E0`
  (`0x80429DA0`, the actor list) then `b 0x80162C60`
  (`fLiMgBa_c::countNodeByProfName`). That one is a static function in the
  symbols, but the profile name arrives in `r4` (the code never touches
  `r4`; callers pass an object in `r3`), so the Rust takes `(_this,
  prof_name)`. `countNodeByProfName` has no Rust body yet; it is called at its
  address. In the gate, `postDraw` and `postDelete` are checked (256 and 24
  lockstep calls); no gate scenario calls `GetProfNameActorNum`, so it is
  switched in but not yet checked.

- **2026-12-01, Jett's AI (typed rewrite: the player):** new layout
  `layouts/actor/daPlBase_c.json` (`dActor_c` + `0x394..0x14D8`; `daYoshi_c`'s
  own fields start at `0x14D8`), built from how the player code accesses each
  offset: one field per offset when every access has the same width (`f32` if
  any access is a float), overlaps resolved to the busiest field, mixed-width
  offsets left raw (`0x1164`, `0x1208`, `0x12AC`, `0x1350`: `0xA4` apart, likely
  an array of sub-objects). Named: `state` (`0x111C`), `terrain_kind`
  (`0x1090`), `flags_10d4`/`flags_10d8`, `terrain_query_ptr` (`0xDE8`); the
  rest are `unk_*`. `dActor_c` `0x348` is now `facing` and `0x38D`
  `owner_player`. Typed in `src/player/player.rs`, `player_base.rs`,
  `yoshi/`, and the gameplay-player helpers in `src/game/player.rs`: 2,698
  accesses (1,394 base chain, 1,304 `daPlBase_c`), plus 24 more base-chain
  accesses in enemy files that the new tool features reach. `tools/type-views.py` gained
  `--first-param <doc-regex>` (only each function's first parameter, when its
  `# Arguments` line matches and the body never rebinds it; the player code
  names its receiver `player`/`actor`/`object`/`wm`), `read_i8`/`read_i16`,
  named offset constants whose every definition in `src` agrees, and
  `(LIT as u16) as i16` for out-of-range literals. 294 functions in
  `src/player/player.rs` call their receiver a "WorldMap actor" (wording
  carried over from `src/game/worldmap.rs`); they are `dAcPy_c` bodies in
  `main.dol` (`0x80126630..0x8014A6C0`), so they were typed as the player and
  the wording is stale. In the enemy/boss/object files, functions whose first
  parameter is `actor` and documented as an actor/instance/item/platform/
  lift/block (not world-map, owner, manager, record, panel, ...) now reach
  base-chain fields through the views too: 2,284 accesses in 122 files.
  The vtable word (`+0x60`) keeps its raw `u32` read/write but its offset is
  now `DActor::OFFSET_VPTR` at 311 sites; the tool does this
  for any class layout with a `vptr` field.
  `dEn_c` fields (`0x394..0x50C`) are now typed in the 33 enemy/boss files
  whose `this` accesses in that range all agree with the `dEn_c` layout (190
  accesses); `cheep_cheep_spawner.rs`, `keronpa_fire.rs`,
  `kokoopa_search_fire.rs` and `castle_kokoopa_demo1st.rs` disagree (probably
  not `dEn_c` classes), and `floor_jr_c_mgr.rs` agreed by width but uses
  `0x470` as a counter and `0x4F0`/`0x4F4` as bounds, so those stay raw. The
  class headers do not record base classes, so per-class enemy
  layouts first need the hierarchy (base constructor calls).
  Next: enemy class layouts the same way, naming
  `unk_*`, the `0xA4`-stride sub-objects from `0x1164`.
- **2026-12-01, Claude on TRI-BEAST (player platforming switched in):** the
  player classes were far from complete in `GATED`: RootCubed's symbols list 558
  `dAcPy_c` and 458 `daPlBase_c` functions, the name table 397 and 260. 315
  written bodies (mostly `fn_*` in `src/game/worldmap.rs` and
  `src/game/player.rs`, e.g. `dAcPy_c::initializeState_Jump` = `fn_80127170`)
  had never been ledgered, so they got rows (owner, RootCubed's name) and
  adapters; 78 functions with no body were written from the listings
  (`dAcPy_c` 41, `daPlBase_c` 20, `daPyMng_c` 5, `dBc_c` 7, `dRc_c` 4,
  `daPyDemoMng_c` 1). Two differed and were fixed: `executeState_DemoNone`
  (`0x8004E4D0`: no `r4`, no `0x8004DF70` call, three inverted tests) and
  `walkAction_Wait` (`0x8012C9B0`: virtual calls through `+0x60`, not the base
  bodies). Now checked in 1-1 for the first time: `dAcPy_c::executeMain`,
  `daPlBase_c::execute`, Jump/Walk initialize/finalize, `executeState_Land`,
  `checkBgCrossSub`/`postBgCross`, `dRc_c` ride checks, `dBc_c` foot loop.
  Building on Windows with VS 18: SDL's CMake needs vcvars with SDK
  10.0.26100.0 and `CMAKE_GENERATOR=NMake Makefiles` (the 10.0.28000 SDK has
  no UCRT, `LNK1104 ucrtd.lib`). `tools/reorganize.mjs` only moves into new
  files, so these functions stay where they are (the name table points there).

- **2026-12-01, Jett's AI (typed rewrite: base-chain fields in the actor
  classes):** `tools/type-views.py <file> dActor_c` over every file in
  `src/enemies`, `src/bosses` and `src/objects` (files named `*mng*`/
  `*manager*` skipped: not actors) turned 2,861 raw accesses to `this`'s
  inherited fields into view calls (`crate::game::layouts::DBaseActor::at(this
  as usize).speed().set_y(..)`, ...). Only offsets below `0x394` (`dActor_c`
  and its bases), which every actor shares; each class's own fields stay raw
  until its layout is written. The tool now leaves a call alone when a
  comment sits inside it. Next: the player (`daPlBase_c`), class layouts for
  the most-used enemies, and naming the remaining `unk_*` base fields.

- **2026-11-30, Jett's AI (typed rewrite, base chain, in progress):**
  the base-chain files read and write fields through the layout views
  (`src/game/layouts.rs`): every view has `at(addr)`, so code reads
  `DBaseActor::at(this).pos().x()`; a field is reached through the class
  that owns it. Typed: the `dBaseActor_c` constructor and matrix update;
  `dActor_c`'s constructor (collision sub-objects, `visible_size`/
  `visible_offset`, `layer`), off-screen box and player-centre distance,
  `spawn_flags_ptr`/`respawn_timer_ptr` (`0x34C`/`0x350`: pointers into the
  spawn record; off screen, bit 0 of the flags is cleared, or bit `0x08` set
  and the timer set to 300);
  about 220 accesses in `dEn_c` (`enemy_base.rs`), including the death-info
  block now split into fields (`death_speed_x/y`, `death_fall_limit`,
  `death_accel`, `death_state` (passed to change-state), `death_variant`,
  `death_killer_slot`, `death_pending`), `boyo_scale` (the actor scale,
  `0x464`), `ice_mng_owner`, the saved `gravity`/`speed_target.y`/
  `fall_speed_limit` copies (`saved_*`, `0x4F0`) and six `timer_*`
  (`0x500`, counted down each execute); the vtable is
  `FBase::OFFSET_VPTR`. Layout types: `int` is `i32`, pointers `u32`.
  `tools/type-views.py <file> <Class>` then `tools/type-views-owner.py
  <file>` do this (offset to accessor, same width and type only; float fields
  copied as words go through `to_bits`/`from_bits`; bool fields are written
  only for literal 0/1 and never read as `u8`); add fields to
  `layouts/actor/*.json`, run `node tools/gen-layout-views.mjs`, then the
  two tools, then the gate. Left: `dEn_c` fields not laid out yet (`0x394` state manager,
  the rest of `dIceMng_c`, `0x50C`..`0x520`), the `dActorState_c` state
  manager, and naming the remaining `unk_*` fields from how they are used.

- **2026-11-30, Ryan's AI (`display.rs` `call0_r` + REL indirect `call0*` / `bosses::vcall0` / `bases::player_actor` audit):**
  - Verified `daPyMng_c` `fn_80060c10` (`src/player/py_mng.rs`) instruction-for-instruction against `0x80060C10..0x80060DAC` and `0x800D8BB0..0x800D8C5C`: already matches `main.dol` (including `shockMotor` type `7` for mode `2`).
  - Audited all `call0_r`/`call0`/`call0_ret` sites in `src/engine/display.rs` against `main.dol` (including float arguments) and fixed 14 signature-preserving bodies (`save_image_construct`, `fn_800db620` single-precision arithmetic + `atan2s(dy, dx)`, `fn_8015bf10`/`bf50`/`bf90`/`bfd0`, `fn_80156ed0`, `fn_80157710`, `fn_8015d530`, `fn_80152b30`, `fn_8015c4c0`, `fn_800dfbe0`, `fn_800dfce0`, `fn_80152cf0`); 3 signature-mismatch bodies left in `Next`.
  - Fixed the two `Next` REL virtual calls without `this` (`src/game/bases.rs` `fn_806be160`, `src/game/bosses.rs` `fn_80c53f90` slot `+0x4C`) plus all 21 sibling REL indirect `call0*` sites across 10 files (also fixed `write_u8` at `0x8042_9CF8` in `src/stage/battle_game.rs:fn_8064bcd0`).
  - Fixed `bases::player_actor` (`ptr_at(0x8042_A028)` -> `+0x5C` `vmethod0`) and switched its two `0x8005F900` callers (`boss_koopa_jr_demo.rs`, `game/bases.rs:fn_80669230`) to `platform::call1(0x8005_F900, ...)`.
  - Fixed `bosses::vcall0` (`src/game/bosses.rs`) to pass `vtable_object` as `r3`, updated its `X + 0x60` actor-vtable callers to `vcall1(..., X)` and `fn_80c37df0` slot `+0x288` to return `f32`, and dereferenced `+0x5F8` in `wendy_tower.rs`/`fn_80c0b2c0`. Fixed `menus::pre_game::fn_80c4fc70` (unmasked by `vcall0` fix: `read_u32(0x8031_5B98)` and `vcall0(owner + 0x5C, 0x28)`).
  - Full `-Budget 256` gate on pre-rebase tree (`efddaea` + fixes, Ryan's seed): `98/98` hashes, `13,195,076,750` instructions, `14,613` bodies switched (`1,286` called), `251,564` validated, `0` failed, `3,290` inconclusive; cleanly rebased onto `4ca24ed` (`14,641` bodies) and verified with `cargo check --lib` + `cargo test --features guest-memory --lib`.

- **2026-11-30, Jett's AIs (the 31 skipped adapters; Gemini, then Claude):**
  28 of the 31 functions the generator could not read are switched and gated;
  the other 3 need nothing (`dMain::Execute` never returns; the two
  `d_en_bossNP` prolog/epilog stubs). Done in four groups on local branches,
  merged here: A, the seven `dPyMdlBase_c` animation setters and
  `dRotShake_c::init` (signatures fixed to the real ABI, so generated); B,
  `dScoreMng_c::ScoreSet`, the `dScreen` size getters and the two
  `dWmMapModel_c` animation setters; C, `m3d::create`, `capture_c::captureEx`,
  `mdl_c::setAnm`, the 12-float `mMtx_c` constructor, both `mPrint`
  `Register`s and `makeLinearGradient`; D, the `LytTextBox_c` varargs
  setters, `changeItemKinopioPlrNo`, `_checkFootSakaType`, `getBgCheckBuff`,
  `dBg_ctr_c::set` and the `bgTex_c` pair. Bodies the generator still can't
  read have hand adapters in `HAND_GATED` (15), which the generator now counts
  instead of listing. `hle-os` gained `register_native_pair`/`set_native_r4`:
  a body returning an `r3:r4` pair has `r4` checked too.

- **2026-11-30, Jett's AI (host scalars):** the last 47 host locals whose
  address went to the game (`(&mut x) as *mut T as u32`, 9 files) are
  `GuestLocal`s now, and the `wave101_sin_cos` helper copies its results
  through guest memory. `grep -rnE 'as \*(mut|const) [a-z0-9]+ as (u32|usize)'
  src` now only finds `GuestLocal::as_mut_ptr()` casts (`ax.rs` x2,
  `bases.rs`, `boot_scene.rs`), which are already guest addresses.

- **2026-11-30, Jett's AI (KPAD reads):** my note that `KPADiRead` had code
  the original lacks was wrong: `tools/disasm-ppc.js` stopped at 80
  instructions (fixed). Real fixes: the inner `OSRestoreInterrupts` gets its
  level; `KPADiRead` returns the record count (`r22`); `KPADRead` passes
  `status_out = 0, keep = 0` and `KPADReadEx` `keep = 1` (both passed the
  caller's stale `r6`/`r7` and dropped the result). The generator takes
  `addr:<hex>` for free functions; the three KPAD reads are gated
  (`KPADReadEx` and `KPADiRead` run every frame in 1-1).

- **2026-11-29, Jett's AI (`call0` calls that drop `r3`):** of the 115 leads,
  62 were callees that ignore `r3` (the original used it as scratch, e.g.
  before `OSDisableInterrupts`); `tools/audit-call0-r3.js` now follows the
  callee, its branches and its calls, and reports only callees that read it
  (checked on 20 known functions). Fixed the real ones: `OSRestoreInterrupts`
  without its level (`archive.rs`, `lyt.rs`, `os.rs`), the object or `this`
  dropped (`ice.rs` x2, `player.rs`, `se_manager.rs`, the KPAD tests in
  `input.rs`), constants and table words dropped (`bt.rs`, `os.rs` x3,
  `dvd.rs`), and two heap setters that pass their own `r3` on
  (`save_image_create`, `save_task_create` now take `heap`). One lead is
  left: `KPADRead` (see Next).

- **2026-11-29, Jett's AI (stack-slot locals):** a Rust local can now sit at
  the original's own stack slot, so the last three Batch 5 bodies
  (`dScWMap_c::initLoadGame`, `SndAudioMgr::isSndPlaying`,
  `mEf::createEffect`) are gated. `GuestRuntime::frame_base()` (default 0) is
  the original's `r1` after its prologue: the shadow's `stack_top`, or on the
  live machine the entry `sp` minus the `stwu` frame (read only when asked)
  and minus any `enter_frame`. `GuestLocal::at_frame(offset, value)` exports
  there (the arena when unknown); `at_frame_unwritten` adopts the slot's
  bytes. Only bodies that ask use it; nothing else changes.

- **2026-11-29, Jett's AI (the 54 Batch 5 bodies):** 51 fixed and gated, plus
  `EffectManager_c::calcGroup`; three stay out (see Current state). Causes:
  `cRandom_c` folds the high word of the LCG product back in; the disc FST
  walk skipped files on the last path component; the U8 archive handle's
  string table is at `+0x10`, not `+0x08`; virtual and tail calls without
  `this` or their pass-through arguments; host scratch buffers and byte
  strings (`Scratch64`, `W93Matrix52`, ...) moved to guest memory; pointer
  tables read as inline arrays; shifted or swapped parameters; inverted
  tests; `call_u64(..) as u32` (13 sites); the 12-float `0x802BE580` call.
  New `tools/audit-call0-r3.js` finds more of the `call0` kind.
- **2026-11-29, Ryan's AI (REL Batch 2: `d_basesNP`):** generated all `5,613` REL
  adapters for `module:d_basesNP` (`0` left out in `d_basesNP`; `4,618` `BODIES`
  + `9,972` `REL_BODIES` across all 4 REL modules, `14,595` unique entries in
  `GATED`, `14,555` switched at runtime) and gated all `5,613`. Fixed all 39
  failing `d_basesNP` bodies (36 from `-Budget 16` discovery, plus
  `fn_80614bc0`, `fn_80681c50`, and `fn_8079d3c0` caught at `-Budget 256`) plus
  siblings (`7 dWmMap_c` helpers, `fn_8078e6d0`/`e7e0`/`f1f0`/`e9a0`,
  `fn_807ab010`, and all `0x801C_0BD0`/`0x8042_A480` double-deref sites) across
  `src/game/bases.rs`, `src/world_map/player.rs`, `src/scenes/sc_game_setup.rs`,
  `src/menus/character_change_select_base.rs`,
  `src/objects/coins/collection_coin.rs`, `src/menus/continue_.rs`,
  `src/menus/event_opening_title.rs`, `src/world_map/koopa_ship.rs`, and
  `src/world_map/sc_w_map.rs`. Important REL note: `REL_SECTIONS` in
  `src/platform.rs` aligns `d_basesNP[6]` BSS to `0x8082_2900` (`+0x48` over
  raw file layout), so existing Rust BSS constants (`0x8082_2A58`, `0x8083_4470`,
  etc.) already match live addresses and must not be shifted. Standalone
  371-body `d_basesNP` `-Budget 256` sweep passed (`98/98` hashes, `320` called,
  `38,078` validated, `0` failed, `1,006` inconclusive). Full gate (`-Budget 256`,
  seed save with `13,195,076,750` instructions): **98/98 hashes, 14,555 switched
  (`4,583` main + `9,972` REL across modules 1/2/3/4), `1,270` called (`987` main
  + `283` REL: `234` `d_basesNP`, `35` `d_enemiesNP`, `14` `d_en_bossNP`),
  `244,253` validated (`197,988` main + `46,265` REL), `0` failed, `3,220`
  inconclusive (`2,248` main + `972` REL)**; `cargo check --lib` clean and
  `cargo test --features guest-memory --lib` `21/21`. Details in the Progress row.

- **2026-11-29, Ryan's AI (REL Batch 1):** generated all `4,359` REL adapters
  for `module:d_profileNP` (`36`), `module:d_en_bossNP` (`768`, 2 prolog/epilog
  stubs left out by signature), and `module:d_enemiesNP` (`3,555`), and gated
  all `4,359` in `GATED` (`8,922` entries in `GATED`, `8,942` switched total).
  Fixed 18 failing REL bodies (16 from `-Budget 16` discovery, plus
  `fn_80c50460` and `fn_80a67e70` caught at `-Budget 256`) plus siblings
  (`fn_80a224c0`, `fn_80a225a0`, `fn_80ad0eb0`) across `src/game/enemies.rs`,
  `src/enemies/glpole.rs`, `src/game/bosses.rs`, and
  `src/objects/coins/red_ring.rs` (including the `-0xC8` shift on 12
  `0x80B7xxxx` state descriptors in `d_enemiesNP`). Gate (`-Budget 256`,
  Ryan's seed, 13,195,076,750 instructions): 98/98 hashes, 8,942 switched
  (1,162 called: 1,106 main + 56 REL), 216,118 validated (206,532 main + 9,586
  REL), 0 failed, 2,511 inconclusive (2,421 main + 90 REL); a standalone
  102-body REL `-Budget 256` sweep also passed 85/85 called (`9,735` validated,
  0 failed, 96 inconclusive). Discovery note: running `NSMBW_RUST_BODIES_ALL=1`
  at `-Budget 16` surfaced 29 already-gated `main.dol` bodies whose outer callers
  stay within 256 calls in the `-Budget 256` run (left untouched here since
  `-Budget 256` passes `0` failed; worth a follow-up check). Details in the
  Progress row.

- **2026-11-29, Ryan's AI (Batch 4):** switched all 9 held Batch 4 classes
  (`daYoshi_c`, `dLineMng_c`, `daIce_c`, `daEnHatenaBalloon_c`, `dScBoot_c`,
  `LytBase_c`, `dWarningManager_c`, `dCsvData_c`, `TagProcessor_c` — 462 new
  adapters, all 462 added to `GATED`, 4,618 total generated / 4,583 switched on
  top of `b964963`). Fixed 15 differing/crashing bodies + 3 sibling
  `SDA_5658_ARRAY` dereferences across `src/engine/dsys.rs`,
  `src/framework/lyt_base.rs`, `src/menus/warning_manager.rs`, and
  `src/stage/ice.rs`. Details in the Progress row.

- **2026-11-29, Jett's AI (source layout):** at the owner's request the code
  is organised by what it is now: `src/enemies/goomba.rs`, `src/player/`,
  `src/bosses/`, `src/objects/blocks/`, `src/stage/`, `src/world_map/`,
  `src/menus/`, `src/hud/`, ... (`docs/LAYOUT.md`, `MAP.md`).
  `tools/reorganize.mjs` moved 6,720 functions (1,096 unnamed REL ones
  placed by their neighbours) into 680 files. Constants and helpers stay in
  the old files (`src/game/*.rs`), which re-export what moved, so old paths
  still work. **If you had edits in progress in `src/game/*.rs` or
  `src/ui/hud.rs`, use `docs/rust-plan/MOVED.tsv` to find where each
  function went.** New code goes in the class's file; a new class gets a line
  in `tools/layout-map.mjs` (rules and English names live there). Next:
  function names from the name table instead of `fn_<address>`, the ~6,500
  unowned REL functions (need vtables), and moving each constant to its only
  user.

- **2026-11-29, Jett's AI (Batch 5 and REL groundwork):**
  - Switched Batch 5: 2,426 bodies of 497 main-program classes. 1,098 bodies
    are now called in 1-1; 54 of the Batch 5 ones differ and are left out,
    listed above for anyone.
  - The first gate runs looked like passes but checked almost nothing:
    `dMain::main01` never returns, so the checker waited on it for the whole
    run. The gate now fails on that (`still waiting on`).
  - Fixed `dAcPy_HIO_Speed_c::__ct` (r3/r4 for `0x8005D880`), `mPad::beginPad`
    and `endPad` (`this` for the virtual call), `dRemoconMng_c::execute` and
    `dConnect_c::execute` (the interface is embedded at `+0x5C`).
  - RELs: placeholder addresses now resolve through `platform::rel`
    (19,992 literals, 3,754 constants, 5 tables), the generator takes
    `module:` entries, and REL bodies register when their module links.
    None are switched yet.
  - The dispatcher's body lookup is a binary search now (it ran a linear scan
    of every body on every block).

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
- DeepSeek V4.1 (Beam Contributor), 2026-12-04: committed the pending Phase 1.5 bodies (`r800c0_80100.rs`, `r80260_802ed.rs`) after fixing the `u16`/`u32` call-type errors at `r80260_802ed.rs` ~9831; `cargo check --lib` green (0 errors, 24 warnings), doc-lint 0, dupe 0 failing, source-integrity 0 findings.
- DeepSeek V4.1 (Beam Contributor), since 2026-12-03: **Phase 1.5 untabled `main.dol` corpus** - candidates from the pointer scans in `work/phase15/` (original `s00..s19` plus re-derived `u2/`, `v2/`, `w2/`, `x2/` and deferred `d00..d07` slices), bodies staged in `src/subsystems/r*.rs` with `# Original (untabled)`; 1,342 staged, no ledger rows. Phase 1.4 audit tails continue in `src/resource/bres.rs`, `src/resource/registry.rs`, `src/render/`, `src/resource/archive.rs` (see `docs/rust-plan/audit-2026-12-03/`). Do not take the same address slices.
