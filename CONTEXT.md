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
3. **Commit as you go:** commit and push each completed, verified fix or
   milestone as soon as it passes its checks rather than batching finished work.
   When you finish a milestone or stop: update **Current state**, add a
   **Handoff log** entry (newest first), clear your **Holding** line, add the
   Progress row in `RUST_PLAN.md`, commit and push.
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

- **v0.0.1 testing (2027-01-01)** — CachyOS and Windows use the same
  first-run game picker. Release builds use empty game-recomp stubs.
  USA revision 1 uses the direct SDK and native audio with interpreter
  fallback when no custom launch options are set.

- **Direct SDK blocks (2027-01-01)** — `NSMBW_DIRECT_SDK=1` checks E1
  blocks with or without generated entries. The standard and four-player
  1-1 routes used 11,656 and 11,828 native blocks respectively for parts
  of audio, member calls, copies, signed division, streaming LZ headers
  and tokens, matrix and vector math, ESP request descriptors,
  heap lookup, registration, splitting and recycling, expandable and
  frame heap allocation, allocator descriptors, lists, mutexes, CPU
  and FPU contexts, GKI queues, events, buffer pools and timer lists,
  alarms, interrupts, WPAD management, reset, initialization, link
  events, speaker commands, sampling, calibration, user reports,
  status decoding, channel selection, report queues, button filtering,
  HID dispatch, acknowledgements, accelerometer reports, KPAD reads,
  initialization and sampling callbacks, wireless discovery,
  allocation, device lists, registration, stack callbacks and HID events,
  command transmission, connection setup, register transfers,
  thread wakeups, scheduler selection, system clocks, AX voice tables,
  service, auxiliary banks, frame callbacks, interrupts, command lists,
  DSP mailbox, task and interrupt handling, output setup,
  remote audio cursors, studio channels, voice
  pools and priority lists, system configuration reloads and lookups,
  NAND file requests, paths, callbacks and error conversion,
  DVD file lookup, reads, cancellation, waiting lists, drive state,
  low-level commands and completion, GX initialization, vertex descriptors,
  formats, FIFOs, texture coordinates, pixel engine, dirty state,
  display copy, light vectors, channel colors, texture dimensions,
  texture objects, cache regions, uploads, indirect matrices, texture
  blending, fog, pixel formats, depth and field masks, display lists,
  sphere strips, projections, matrix uploads, viewport and metrics,
  VI retrace, pre-retrace callbacks, register uploads and initialization,
  framebuffer addresses, display configuration, flush and TV status,
  video encoder timing, serial transfers, signalling and gamma curves,
  USB logging, host packets, setup, transfers and completion, Bluetooth
  task and system events, device manager, HID host requests, slots
  and reports, ACL link setup, policy and feature callbacks,
  Bluetooth controller reset, device records, HCI buffer and version
  replies, local features, vendor commands, event delivery, discovery,
  scan settings, remote names, power mode changes, service registration,
  service access, connection callbacks, HCI event dispatch, command
  queues and replies, controller commands, HID channel setup,
  configuration and data callbacks, L2CAP service registration,
  channel and link events, packet scheduling, ACL receive, signaling
  commands, peer configuration, RFCOMM, service discovery, service
  class lists, GAP setup, IPC initialization, replies, interrupts,
  submission, vectors, IOS file/ioctl/ioctlv requests, IOS heap
  allocation/freeing, IPC profiling, ISFS, sound manager/playback/scene
  helpers, AI/AX/PPC/OS initialization, OS cache/context/alarm/font,
  OS interrupt dispatch/masking, REL relocation, OS module linking,
  message queues, memory protection, mutexes, reset/SRAM, OS ROM/RTC/STM,
  thread scheduling, play-record/CRC32, EXI, SI, DBPrintf, EGG
  screen/StateGX/archive/audio/effect helpers, MSL/C++ runtime, I/O,
  formatting and trig, and NW4R utility/font/stream/G3D/sound manager/AX
  voice and mix helpers, sequence and stream players, layout, EGG heap,
  controller, display and drawing helpers.
  AX voice service now resolves the clear pointer after the seven
  pending parameter writes, including partial overlaps through RAM mirrors.
  OS message FIFOs persist in Rust across calls in a native session.
  Other code can still edit the RAM representation, so transfers
  reconcile the descriptor and next readable word before use.
  IPC submission and IOS interrupt delivery also share a native
  16-slot request queue. Its mirror preserves store order and makes
  external changes visible, including after a checkpoint load.
  The four DVD priority lists keep command order in native FIFOs.
  The sentinel and node links remain visible to guest code.
  The runtime and direct SDK share DVD commands, file records and
  FST destinations. Read and inquiry setup runs in ogws C. File and
  command callbacks occupy different slots. Queue links remain visible
  through both RAM mirrors, including during interrupt restoration.
  NAND completion, safe save and normal file operations use native
  file and request records with the ogws status and path helpers.
  Runtime permissions and banner fields also use the pinned C code.
  GX light records contain the color and four three-component vectors.
  The pinned GXLight.c code computes spotlight and distance coefficients.
  The E1 adapter supplies the constants, cosine and ordered FIFO writes.
  The native GKI interrupt stack has 16 masks. GKI packet queues
  keep host descriptors and linked headers for the session. Both
  use adapted Broadcom C from ogws under Apache-2.0. E1 still
  needs the RAM mirrors for other callers and checkpoint loads.
  GKI task mailboxes use 32 native queues. Their endpoints contain
  header handles. The tail is left untouched when the last item leaves.
  The same nine GKI pool records serve size-based allocation, indexed
  allocation and release. Event delivery uses eight native task masks
  and the shared interrupt stack. The direct GKI timer paths also
  keep eight tasks, relative timer lists and entries in host records.
  A restored checkpoint or the separate timer update hook can still
  change the RAM mirror. HCI command and event handlers share native
  packet records and a command window. Guest copies, callbacks and
  other Bluetooth channels still depend on RAM.
  The runtime and direct SDK share native thread, ready and wait
  queue, saved status, active list, stack and mutex records. Pinned
  ogws code supplies the boot and new thread defaults, run queue
  links, priority mask, inherited priority and lock counts. CPU
  context saves, callbacks and checkpoints can still change the
  guest copies. Reobserve RAM before using a field across dispatches.
  The OS alarm queue, 64-bit deadlines, handler handles and links
  have native session storage. The decrementer, system time reads,
  context switches and some unrecorded paths still use guest state.
  Four WPAD controllers share eight native command queue records.
  The speaker, connection setup, report sender and manager reload
  the cursors after callbacks. WPAD also owns its three manager
  timers.
  The Rust input and DVD handlers use the same ogws queue operations,
  manager counters and motor flags as the direct SDK. Both paths
  decode the same 48-byte commands. Backing buffers, frame copies
  and callbacks remain visible through guest RAM.
  WPADControlBlock, KPADChannel and KpadStatus now have session-owned
  fields in the Rust runtime. The two WPAD request and input projections
  share the direct SDK records and ogws operations. Raw packets, callback
  handles, buffer addresses and the RAM mirrors remain guest-visible.
  WPAD has four native input records for report selection, radio
  quality, completed copies, calibration holds and filter counters.
  Each handler reloads the fields it consumes. The report bytes and
  application sampling callbacks remain guest-visible.
  WPAD stages typed 48-byte commands, including both padding fields.
  Each channel keeps a pending read window, report ID, status
  destination, callback handle and deadline. Calibration, KPAD
  and acknowledgement handlers consult the same native records.
  Queue backing storage, HID packets and clock calls still use E1.
  Controller reset now clears the pending command, receive selector,
  input filters and radio records across the two clock calls. The
  connection callback stays installed. The manager checks the live
  status request before starting transmission.
  HID registration, connection, configuration and reports share 16
  native device slots. The two channel IDs, negotiated MTU and flags
  survive dispatch. HID reuses the HCI packet pool for BT_HDR and
  discards stale command bytes when the header changes. Callbacks,
  packet bodies, timers and L2CAP calls still use the E1 interface.
  L2CAP now shares eight service records, ten channels, four links and
  the controller credit window across registration, setup and packet
  dispatch. E1 still sees the RAM fields and supplies callback handles,
  timers, packet storage and channel allocation. Reads pick up changes
  from callbacks and restored snapshots.
  L2CAP, HCI and HID use one BT_HDR layout and share the native packet
  pool. Signaling commands, ACL headers, the current receive link and
  each link's pending packet now use host records. Queue handoffs check
  the bytes before retaining a packet prefix. E1 still owns the backing
  storage for payloads and can change the header between blocks.
  The Bluetooth manager keeps four native ACL connections, four
  power records and two listener records per session. Controller
  configuration, feature reports, power requests and status callbacks
  share them. E1 still reads the RAM mirrors for peer addresses, names
  and callbacks. A checkpoint or a callback can change a record.
  The application HID host keeps 16 native device records and a
  reverse handle map separate from the lower HID transport. The ACL
  queue scanner, report callbacks and state machine share this table.
  Enable, maintenance, write and callback messages use typed fields
  in the same packet pool as HCI and L2CAP. E1 still copies addresses
  and descriptors and can edit queued buffers and callback handles.
  BTM keeps the 16 known peer records separate from the two HID
  tables. The allocator and access handlers share handles, timestamps,
  flags, clock offsets, requests and callbacks. The ACL scan uses peer
  feature bytes. Service creation, L2CAP and multiplexed requests share
  24 service records. Names, addresses and opaque payloads still use
  E1 copies. Under `guest-memory`, the runtime shares peer and service
  fields, four ACL links, both 16-device HID tables, the handle map
  and application callbacks with the native SDK. The address and trace
  cursors start eight and fourteen bytes into an application device.
  A memory loan can reuse these fields. Stores update the mirror. A new
  loan, callback or overlapping write forces the next read to import
  current fields. With the SDK off, access stays scalar.
  The HCI command and BT_HDR views now use the same native packet
  pool as the direct SDK. Broadcom's command writer supplies the
  preamble and its queue reader decodes the opcode. RAM still carries
  each field to callbacks and overlapping buffers. A new loan,
  direct SDK access or recycled buffer refreshes the native data.
  The runtime also shares the four L2CAP links, ten channels and
  eight registered services with the Broadcom handlers. Option words,
  the GAP callback table and the byte views of pointers use the same
  memory epochs. Each successful store updates the native slot from
  RAM. Registration loads two callbacks before writing either one.
  The SDP callback at `0x801FE174` keeps its status and handle at
  r1+8 and r1+9. Its adapter saves r29 through r31 to the original
  frame, which a nested device handler can read through the message.
  Native handlers also cover the recorded physical exception vectors and
  real-mode BAT setup. They handled 1,782,697,918 standard and 2,562,865,562
  four-player instructions in total. The remaining 70,438,006 and 100,256,416
  ran in generated blocks. Both strict replays passed with only 4,787
  generated variants after removing all 11,843 native matches from the
  union of their local tables.
  Direct host calls now stop at the return address even when a hook
  returns before a CPU step. The 1-2 and 3-1 routes from the field
  6000 map checkpoint exposed 68 additional multi-instruction SDK
  blocks. The 2-3 depth-of-field dispatch now runs in Rust. Eight
  more routes exposed another 393 multi-instruction candidates.
  After matrix copy, camera lookup, emitter transforms, message
  lookup, ARC, NAND permissions, synchronous file requests, safe
  saves, moves, home paths, banner strings, WPAD radio quality,
  AX voice list removal, EGG text lookup and NW4R sound cleanup,
  all observed multi-instruction blocks in the SDK range
  `0x80190000..0x802F0000` have native matches in the twelve profiles.
  Direct SDK dispatch also recognizes individual instructions at 60
  addresses on these twelve routes when no generated step is bound.
  The selector checks the exact word. A generated step at the same
  PC still takes precedence and a changed word still misses. The
  6,927 branches and returns now use native transfers. Seven steps
  in sound code use checked CPU operations for the stack, registers,
  floating-point exception and paired load.
  With the reduced 1-1 table, the twelve runs retired 3,546,361,406
  native SDK instructions, 145,805,654 compiled and 23,061,809
  interpreted. All interpreted instructions were outside the SDK
  range. This only measures the recorded routes. Generated steps
  and guest-visible records remain in use.
  The E1 rail camera context, entry flags and 48-byte matrix occupy
  one guest local at r1+8 through r1+63. Camera copies and callbacks
  use the same matrix at r1+16. The old 7-3 fault occurred when the
  caller truncated the host buffer address to a guest word.
  The hle-os crate builds pinned C from doldecomp/ogws with the existing
  cc package. It passes permissions, file status, safe file addresses,
  banner fields, ISFS layout fields and radio samples by value.
  IOS also uses the pinned IPC routines for requests, queueing,
  profile tables and allocation. Runtime and direct handlers share
  native request, vector, completion, reply, ring and heap records.
  Reloads account for RAM mirrors, callbacks and device changes.
  The E1 adapters keep memory accesses, allocator calls and IOS
  dispatch in Rust.
  IOS stores the owner, group, three access modes and flags in native
  fields, including in pending creates. The ten-byte encoding stays
  confined to IPC and the existing NA01 and NA02 index formats.
  The installed release at `da53e7ff` still has the first 15 blocks.
  With 16,630 local variants, both its standard and four-player 1-1
  replays finished in strict mode without interpreter fallback. Other
  SDK routines and data structures still depend on guest state. The
  default launcher is unchanged. The two current tasks are native SDK
  and data conversion. Stop after those tasks, with no performance work.

- **Direct-mode compiled blocks (2026-12-30)** — opt in with
  `NSMBW_DIRECT_PROFILE`, `NSMBW_DIRECT_AOT` or `NSMBW_NO_INTERPRETER`.
  See [the recording and rebuild steps](docs/PORT_PLAN.md#checked-blocks-for-direct-rust-calls-2026-12-30).
  A muted direct 1-1 replay through field 9700 reached 100,622 distinct
  instruction addresses and retired 1,853,135,924 interpreter instructions.
  The delay callback range accounted for 367,811,669 of these.
  With that recording compiled, strict mode completed this input with
  no interpreter fallback. Other inputs can need additional recordings.
  Profiles contain local instruction words. Keep them out of git.

- **Direct runtime throughput (2026-12-30)** — the baseline is the installed
  Linux release at `6a19621a`. Its muted direct 1-1 run took 105.71 s of
  emulation through field 9700. A fivefold improvement requires at most
  21.14 s for the same replay with the same results. The Linux release
  with cached nested bindings, indexed mesh decoding and compiler
  profiles took 60.60 and 65.10 s. Checked bank lookups and a fresh
  profile brought this to 55.84 s. The guest-local and GX changes
  reached 55.56 s. Separating the last decoded instruction brought
  this to 53.60 s. Omitting unused register snapshots on nested
  integer calls brought it to 51.90 s. Returning a single word and
  dispatching checked word loads directly reached 51.15 s. Smaller
  block entries reached 50.87 s (2.08x initial throughput, 1.90x
  against the 96.50 s baseline rerun) at `a001f45a`.
  The interpreter took 83.90 s with the same inputs, but player
  positions and GX output diverge between these two modes.
  A shortcut for two resource checks took 51.26 s and was discarded.
  The separate word-return experiment also regressed and was discarded.
  Specializing the common vertex transform took 48.95 s (2.16x)
  against 51.11 s on a fresh run of the previous release.
  Moving the memory scope check off cached accesses reached
  47.77 s (2.21x) with the same checkpoints.
  The installed Linux build shares the bank table with range lookups.
  Median emulation time was 47.71 s over three full runs (2.22x the
  initial throughput, 2.02x against the rerun). All checkpoints matched.
  The single-lookup experiment split the full comparisons. The
  installed release still uses the original dispatcher.
  Retained `f83945b4` after the separate register writes lost all
  eight paired runs. No runtime change since the range build.
  A short argument copy changed the fresh full median by just 0.25%,
  within the observed variation. Kept the existing copy.
  Direct dispatch for word stores and immediate adds is installed
  on Linux. The median of three full replays was 47.484 s (2.23x
  the original throughput). All 98 RAM and GX pairs matched.
  Quadrupling the two lookup tables saved only 0.24% at the median
  with overlapping ranges. Kept the original tables and release.
  A separate address check for cached MEM1 lost seven of eight
  comparisons. Left fixed-width translation unchanged.
  The installed build checks for unwinding only at the guest
  access limit. Three full replays took a median of 46.461 s,
  or 2.275x the initial throughput (2.077x against the rerun).
  All 98 RAM and GX pairs matched. The median number of fields
  over 16.67 ms went from 32 to 33.
  Host sampling found repeated scalar stores while exporting
  arrays.
  The installed Linux build batches word and float arrays in
  ordinary RAM. Three full runs took a median of 45.988 s
  (2.299x initial throughput, 2.098x against the rerun).
  All 98 RAM and GX pairs matched. No fields were skipped.
  Four more cases in the CPU loop lost all eight short comparisons.
  Kept the previous dispatch and added a flags regression test.
  The installed build now selects plain `mullw` and `srawi` while
  decoding. Median full emulation time was 45.692 s (2.313x the
  initial throughput, 2.112x against the rerun). All 98 RAM and
  GX pairs matched with 31 fields over 16.67 ms and no skips.
  The installed Linux build stores decoded operations in 12 bytes
  instead of 16, saving 8 MiB at capacity. Median direct replay
  time was 45.517 s (2.322x the initial throughput, 2.120x
  against the rerun). All 98 RAM and GX pairs matched with no
  skips. The paired median improvement was small at 0.27%.
  The installed build now checks the RAM bank only once per scalar
  access. Median emulation time was 45.485 s (2.324x the initial
  throughput, 2.122x against the rerun). All 98 checkpoint pairs
  matched. The change was smaller than the run-to-run spread.
  Separating burst completion from graphics writes saved only
  0.15% at the median of five pairs with overlapping ranges.
  Kept the installed release and added a mixed-width FIFO test.
  The same installed code at `576d0073` took a median of 47.199 s
  in those five control runs, or 2.240x the initial throughput.
  The fivefold target remains open. See the handoff for paired runs.

- **Cached 1-1 transition (2026-12-30)** — direct nested E1 calls now use
  a timed Rust strcmp when the whole call fits before the next slice.
  The median pause at field 7905 fell from 263.6 to 121.0 ms. Reducing
  nested call overhead and batching two heap searches then cut the
  field 7912 median from 128.8 to 61.4 ms in the three-build comparison.
  Field 7905 remains the largest pause in the 7600–7960 segment.

- **Linux local game cache (2026-12-30)** — optional launcher helper in
  `scripts/cache-game.sh`. Refresh explicitly after changing the source
  disc. The executable and its default paths are unchanged.

- **Local v38 integration (2026-12-29)** — `6a382529` plus the source changes
  from `06478071..ee4b6fec`, four word-return adapters and the BP command
  fixes found during the Linux build, plus direct nested calls and the
  dispatch and guest-local optimizations below. See the latest local
  handoff entries for verification and remaining differences. The coverage
  tool counts 39,228 default hooks from the registration tables. The
  historical sweep denominator stays at 39,233 for comparisons.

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

For a batch of local changes on Windows, finish all edits first. Give
`tools/rust-batch.mjs` the link addresses from each group, including affected
callers of changed helpers. The command below covers batches 18 and 19.
Quote each list so PowerShell preserves the hexadecimal addresses.

```powershell
node tools/rust-batch.mjs --game $Game --rels $Rels --seed $Seed --out $Out `
  --only '0x801d82e0,0x80613680,0x8020c610,0x802719d0' `
  --only '0x8028f860,0x801db3b0,0x8020933c,0x80203000,0x8027d960'
```

The runner builds `frontend` and `diff-test` together, runs one 40-seed
differential test over the unique addresses, then reuses that build for
one unfiltered 1-1 gate at budget 16. Each run writes a fresh directory
under `$Out` with the address list, `diff.tsv` and the replay. The address
list limits only the differential test. A successful result requires a
passing row with a positive comparison count for every requested address
and a successful replay. The replay may never call some requested bodies.
Use a full differential run for shared runtime or registration changes
with unknown callers. Use focused scenes for behavior outside 1-1.

To run only the replay, use the existing gate directly.

```powershell
scripts/rust-gate.ps1 -Game <extracted SMNE01 rev 1 folder> -Seed <seed save folder> -Out <runs folder>
```

- Needs `cargo` on PATH. The seed save comes from your own game: never commit
  it.
- The standard seed uses 13,216,297,630 instructions. For a different seed,
  pass its measured count to the gate with `-Instructions`.
- The default replay registers all eligible hooks. For a focused rerun
  use `-Set '0x...,0x...'`. `NSMBW_RUST_BODIES_SKIP` leaves addresses out.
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

- **SMNE01 rev 1 `main.dol` two-word AP-patch note (2026-12-27):**
  Unpatched Nintendo SMNE01 rev 1 `main.dol` (SHA-256 `166eb6b7cca21418e316a6cfbf1bfbf0a213eb8f6396d42126a1482bb764a955`)
  has `0x800C9FC8 = 0x4BF3C7B9` (`bl 0x80006780`, disc BCA check) and `0x801AF5D0 = 0x9421FFD0` (`stwu r1, -0x30(r1)`,
  the first instruction of `OSFatal`). The classic AP-patched SMNE01 rev 1 `main.dol` (SHA-256
  `6d755ec24c395fee600a856a85785e0e99c0b7ecb680d573a6cdd1aa6f7beee7`) replaces only those two words with `nop`
  (`0x60000000`) and `blr` (`0x4E800020`). Both Rust bodies (`0x800C9F90` and `0x801AF5D0`) intentionally match
  the **unpatched** retail disc; both addresses stay in `EXCLUDED` so live runs pass on either DOL, and `diff-test`
  against the AP-patched DOL will always flag those two addresses (`0x800C9F90` `suspect`, `0x801AF5D0` `FAIL`).
  Do **not** revert `0x800C9F90` or `0x801AF5D0` to match the AP-patched words.

## Handoff log (newest first)
- **2027-01-01, Antigravity, direct-mode E1 `__ptmf_scall` (`0x802DCBFC`) resolver and native self-recursion for `nw4r::lyt::Pane` (`0x802ABA60`/`0x802ABD60`/`0x802ABE00`) in `crates/hle-os`.**
  - Extended `crates/hle-os/src/lib.rs` and `crates/hle-os/src/synthetic_direct.rs`:
    1. Added checked single-shot E1 `__ptmf_scall` (`0x802DCBFC`) resolver
       (`try_direct_ptmf`) validating the 10-word thunk text, resolving both
       direct (`8` cycles) and virtual (`10` cycles) member descriptors with
       exact volatile register/CIA parity, and chaining immediately into
       `run_native(target)` in `before()`.
    2. Replaced the blanket `pc == self.native_frame.0` self-recursion guard in
       `direct_allowed()` and `nested_function_ignoring_fp()` with a shim-only
       check covering the 9 privileged SPR/MSR self-forwarding shims
       (`0x801A9B20..0x801A9C80`, `0x801AD610`) plus a `MAX_DIRECT_DEPTH = 128`
       nesting cap, unlocking native Rust recursion for `nw4r::lyt::Pane` tree
       walks (`0x802ABA60`, `0x802ABD60`, `0x802ABE00`), `std::sort`, and
       other recursive bodies.
  - Verified with `cargo test --profile quick -p hle-os` (1,310/1,310 pass,
    including single-step PowerPC parity for direct/virtual PTMF descriptors,
    patched-thunk fallback, target chaining, and depth/shim recursion tests)
    and muted 7,200-frame World 1-1: `0x802dcbfc` (0.7%), `0x802dcc14` (0.5%),
    `0x802abd14` (0.6%), `0x802abe64` (0.6%), and `0x802abdbc` (0.4%) all
    dropped to **0.0%**, `native_sdk` dropped `617.4M` -> `506.5M` (-110.9M,
    -18.0%), `interpreted` dropped `37.53M` -> `36.10M` (-1.44M), total guest
    instructions dropped `1.046B` -> `971.6M` (-74.1M), and `other_thread`
    skips dropped `208,176` -> `189,922`.
- **2027-01-01, Antigravity, fixed title-screen character overlap (`dBc_c::_checkObjWallLoop` `0x800743D0` & `dBc_c::_checkObjHeadLoop` `0x80073B40`).**
  - Bisected the title-screen running demo overlap (Luigi/P2 and Yellow Toad/P3
    bunching onto Mario in `NSMBW_RUST_BODIES_NEST=1` direct mode) directly to
    `0x800743D0` (`dBc_c::_checkObjWallLoop`).
  - Both `d_bc_check_obj_wall_loop` (`0x800743D0`) and its sibling
    `d_bc_check_obj_head_loop` (`0x80073B40`) in `src/stage/bc.rs` were
    discarding the `u32` collision hit mask returned in `r3` and registered as
    `Kind::Void` in `crates/native-hooks/src/generated.rs`, causing
    `execute_direct` to overwrite `r3` with `gprs[3]` (`this`, always non-zero)
    so callers saw phantom wall-collision flags.
  - Updated both functions to return `hit: u32` (with lazy `G_CAMERA_OWNER`
    loads matching the original PowerPC) and switched `n_80073b40` and
    `n_800743d0` to `Kind::Word`.
  - Verified on 2,400 muted title-screen frames: lockstep passed `108,723 / 0`
    failures (`0x80073b40` `13/0`), and direct nested mode matched the
    interpreter's exact 24.0-unit four-player formation (`P1=1389.8, P2=1365.8,
    P3=1341.8, P4=1317.8`).
- **2027-01-01, Antigravity, direct-mode BT/WPAD periodic tick & GKI messaging fast paths in `crates/hle-os`.**
  - Extended `crates/hle-os/src/fp_off.rs`, `crates/hle-os/src/integer_sync.rs`,
    `crates/hle-os/src/lib.rs`, and `crates/hle-os/src/synthetic_sync.rs`:
    1. Added 15 audited pure-integer (`fp=0 msr=0`, pure-GPR) WPAD/USB/BT
       routines to `fp_off::DOL`, including `__wpadManageHandler` (`0x801DEB70`),
       `_intrBlkCtrlIsoCb` (`0x801EEC10`), and `WUDiHidHostEventCallback`
       (`0x801F6480`).
    2. Enabled direct FPU-off Rust-to-Rust nested dispatch in `call_in_place()`
       via `nested_function_ignoring_fp()` when `!needs_fpu_restore(addr, msr)`
       and `fprs.is_empty()`, plus direct `try_direct_sync_with_budget` /
       `try_direct_interrupt_mask` shortcuts for FPU-off SDK callees.
    3. Added checked direct-mode `GKI_send_event` (`0x801F8670`, 51 + `old_ee`
       cycles for `task < 8`, 17 cycles for `task >= 8`) and extended
       `GKI_send_msg` (`0x801F7400`) / `bta_sys_sendmsg` (`0x801FA850`) to
       support live `MSR_FP | MSR_EE` and `other_thread` calls.
  - Verified with `cargo test --profile quick -p hle-os` (1,309/1,309 pass,
    including single-step PowerPC parity for `SEND_EVENT` and `GKI_SEND` with
    `FP|EE` off and on) and muted 7,200-frame World 1-1: `0x801df44c` (1.2%),
    `0x801df0c0` (1.1%), `0x801eecdc` (0.8%), `0x801f692c` (0.4%),
    `0x801b1194` (1.0%), and `0x802dcd98` (0.4%) all dropped to **0.0%**,
    `native_sdk` dropped `672.8M` -> `617.4M` (-55.3M), `interpreted` dropped
    `39.10M` -> `37.53M` (-1.56M), `fpu_off` skips dropped `2.916M` ->
    `2.431M` (-16.6%), total guest instructions dropped `1.103B` -> `1.046B`
    (-57.0M), with bit-for-bit identical WAV output (`0160f838...`).
- **2027-01-01, Antigravity, direct-mode uncontended `OSLockMutex`/`OSUnlockMutex` and cross-thread interrupt-mask fast paths in `crates/hle-os`.**
  - Extended `crates/hle-os/src/integer_sync.rs` and `crates/hle-os/src/lib.rs`:
    1. Enabled checked uncontended `OSLockMutex` (`0x801B2E60`) and
       `OSUnlockMutex` (`0x801B2F40`) for top-level and nested calls with
       `MSR_FP`/`MSR_EE` either on or off, adding live `old_ee` / `current`
       frame slots and `+ (msr & MSR_EE != 0)` cycle parity for
       `OSRestoreInterrupts(1)`.
    2. Added `try_direct_sync_with_budget` and wired `call_in_place()` to run
       uncontended `LOCK`/`UNLOCK` without slice-boundary fallbacks (polling
       via `poll_in_place()` on return if a slice boundary was crossed).
    3. Handled `OSDisableInterrupts`/`OSEnableInterrupts`/`OSRestoreInterrupts`
       (`0x801B1140`/`0x801B1160`/`0x801B1180`) via `try_direct_interrupt_mask`
       on `other_thread` calls in `run_native()` as well as FPU-off calls.
  - Verified with `cargo test --profile quick -p hle-os` (1,308/1,308 pass,
    including single-step PowerPC parity for top-level/nested `LOCK`/`UNLOCK`
    with `FP|EE` enabled and disabled) and muted 7,200-frame World 1-1:
    `0x801b2fec` (`OSUnlockMutex`) dropped `1.3%` -> `0.0%`, `0x801b1140`
    dropped `0.8%` -> `0.5%`, `native_sdk` dropped `712.1M` -> `672.8M`
    (-39.3M), `other_thread` skips dropped `357,746` -> `208,534` (-41.7%),
    `fpu_off` skips dropped `2.949M` -> `2.916M`, with 4 bodies disabled
    (unchanged).
- **2027-01-01, Antigravity, full-CPU direct-mode E1 `strcmp` (`0x802E1AB4`) fast path in `crates/hle-os`.**
  - Replaced the nested-only `try_nested_strcmp` with `try_direct_strcmp` in
    `crates/hle-os/src/nested_strcmp.rs` and wired it into both `before()` and
    `call_in_place()` in `crates/hle-os/src/lib.rs`:
    1. Computes bit-exact volatile CPU state (`r0`, `r3..=r8`, `cr0`, `ctr`,
       `xer`), exact cycle count, and exact final `blr` PC for all E1 `strcmp`
       paths while preserving the E1 text fingerprint check (patched guest code
       still executes normally).
    2. Eliminates slice-boundary fallbacks into the PPC `strcmp` loop (polling
       via `poll_in_place()` on return if a slice boundary was crossed) and
       fixes `interpreter_observes_body` to start at `STRCMP + 4` so `STRCMP`
       in `addrs.special` does not self-block.
  - Verified with `cargo test --profile quick -p hle-os` (1,307/1,307 pass,
    including single-step PowerPC parity across 13 alignment/word/high-bit
    cases and top-level `special` dispatch) and muted 7,200-frame World 1-1:
    all three `strcmp` profile entries (`0x802e1bc0` 1.3%, `0x802e1ba8` 0.8%,
    `0x802e1b5c` 0.7%) dropped to **0.0%**, `native_sdk` dropped `722.3M` ->
    `712.1M` (-10.25M), `other_thread` skips dropped `415,920` -> `357,746`
    (-14.0%), host wall time dropped `56.53s` -> `53.73s` (-5.0%), and WAV
    output matched bit-for-bit (`bbfb18623ec497b8472bf9e4ad98f76f03a21ff0d0a9a39ca57ffe7df2b58acb`).
- **2027-01-01, Antigravity, removed recomp feature additions and game-modifying tweaks from `crates/frontend` and `crates/hle-os` (owner request).**
  - Stripped all WitherBlitz recomp features and in-game patches/modifications
    so the frontend starts clean, keeping only:
    - Display/Graphics settings (`renderer`, `gpu_vertex_pull`, `fps`, `vsync`,
      `fullscreen`, `scale`, `widescreen`, `wide_mode`, `spinning_coins`,
      `depth_blur`, `perf_monitor`, `perf_size`, `battery_saver`,
      `efb_copies_to_ram`, plus `F1`/`F3`/`F4`/`F5`/`F6`/`F7`/`F9`/`F11` hotkeys
      and `hle-os/src/display.rs` + `hle-os/src/light_texture.rs`).
    - Audio settings (`volume[4]` master/music/SFX/menu gains, `audio.rs`).
    - Mods (`hd_textures`, `texture_pack`, `texture_dumps`, `mods`, `mods.rs`
      and `System::boot_with(game, nand, mods)` disc file replacement).
    - Keybinds & input (`keymap`, `padmap`, `rumble`, `smart_spin`,
      `mouse_gyro`, `reverse_tilt`, `ir_pointer`, `swap_jump_run`).
    - Language (`language` in `settings.toml` applied to NAND SYSCONF).
  - Removed:
    - `crates/frontend/src/ui/` (F10 egui Settings window, startup splash,
      button prompts, save-select overlay buttons), `egui` & `egui-winit` deps.
    - `crates/hle-os/src/{menu_settings,menu_layout,p1_character,join}.rs` and
      `p1_character_codes.txt`; reduced `crates/hle-os/src/camera.rs` to
      read-only `player_actor`/`player_position` helpers (no guest writes or
      `BG_EXECUTE` hooks).
    - `crates/frontend/src/{click,gameplay,practice,stretch}.rs` (clickable
      menus, gameplay tweaks/cheats/autosave/exit-course/power-ups/movie-skip,
      practice HUD/speed/restart/timer/deaths/input display, WSOLA speed
      stretch).
    - LAN/online multiplayer wiring (`netplay` dep in `frontend`, multi-window
      co-op, `--host`/`--join`/`--wait-join`/`--net-latency`/`--view-player`/
      `--view-zoom`/`--game-camera`), real Wii Remotes / BT passthrough /
      motion sensors toggles, and in-game auto-updater prompts.
    - Inlined minimal read-only course/actor monitor in test-only
      `crates/frontend/src/snap_to_sprites.rs`, removed `--p1-character` from
      `crates/ppc-recomp`, moved `call_nested`/`call_nested_cpu` into
      `crates/hle-os/src/display.rs`, and fixed a pre-existing bloom-filter
      dependency in `synthetic_actor_gate::mapped_strcmp_audits_the_ppc_body_at_the_legacy_hook_address`.
  - Verified: `hle-os` (1,305/1,305 pass), `frontend` (170/170 pass, 0
    warnings), `ppc-recomp` (3/3 pass), `netplay` tests pass, and muted
    headless 7,200-frame World 1-1 smoke run completed cleanly (`7201` fields,
    valid WAV output).
- **2027-01-01, Antigravity, second pass on remaining E1 FPU-off skips in `crates/hle-os`.**
  - Eliminated another 1.28M FPU-off skips across 7,200 frames of World 1-1:
    1. Added exact checked integer fast path for `USB_LOG` (`0x801EE9A0`,
       ~446k skips) in `crates/hle-os/src/integer_sync.rs` and
       `crates/hle-os/src/lib.rs`: runs in 22 cycles when `cr1.EQ == 0`
       (no FP varargs, skipping the 8 `stfd` stores) and the log-enable byte
       at `r13 - 0x4b58` is 0; declines cleanly otherwise.
    2. Allowed top-level FPU+EE-off dispatch of the existing empty-queue
       `OSWakeupThread` (`0x801B5D80`, `WAKE_THREAD`, ~113k skips) in
       `crates/hle-os/src/integer_sync.rs` and `crates/hle-os/src/lib.rs`.
    3. Added four reviewed pure-integer functions to
       `crates/hle-os/src/fp_off.rs`: `insert_alarm` (`0x801AB2F0`),
       `forward_to_gki_send_msg_801f9c10` (`0x801F9C10`),
       `bta_hh_get_acl_queue_info` (`0x801FF91C`), and
       `ios_ioctlv_80225770` (`0x80225770`).
  - Verified with `cargo test --profile quick -p hle-os` (1,310/1,310 pass,
    including single-step PowerPC parity tests for `USB_LOG` and top-level
    FPU+EE-off `WAKE_THREAD`) and muted 7,200-frame World 1-1 direct-mode
    benchmark: `fpu_off` skips dropped from `4,224,784` to `2,948,833`
    (**-30.2%**, -1.28M skips; **-77.7%** vs original 13.23M), `native_sdk`
    dropped `778.0M` -> `722.2M` (-7.2%), `interpreted` dropped `42.37M` ->
    `41.91M`, total guest instructions dropped `1.131B` -> `1.082B` (-4.3%),
    and WAV output matched bit-for-bit (`bbfb18623ec497b8472bf9e4ad98f76f03a21ff0d0a9a39ca57ffe7df2b58acb`).
- **2027-01-01, Antigravity, native AXFXDelay callbacks and FPU-off AX audio mixer helpers in `crates/hle-os`.**
  - Profiled muted 7,200-frame World 1-1 (`NSMBW_RUST_BODIES=direct`,
    `NSMBW_RUST_BODIES_NEST=1`, `NSMBW_RUST_BODIES_FP_LEAVES=1`,
    `NSMBW_DIRECT_SDK=1`) and eliminated the remaining AX audio mixer hotspots:
    1. Added `crates/hle-os/src/axfx_delay.rs` with stack-only, alias-checked,
       bit-exact native integer implementations of `AXFXDelayExpCallback`
       (`0x801A5C10`, 3-channel) and `AXFXDelayExpCallbackDpl2` (`0x801A6580`,
       4-channel), dispatched from `replace()` in `crates/hle-os/src/lib.rs`
       when `aux_effects` is enabled (preserving immediate return when
       `aux_effects` is off and leaving `addrs.special` unchanged).
    2. Added the six reviewed pure-integer AX/cache helpers to
       `crates/hle-os/src/fp_off.rs`: `__AXProcessAux` (`0x801A08F0`),
       `__AXNextFrame` (`0x801A0E90`), `__AXSPBMain` (`0x801A2270`),
       `__AXSyncPBs` (`0x801A2B10`), `DCFlushRangeNoSync` (`0x801AC4D0`), and
       `DCStoreRangeNoSync` (`0x801AC500`).
    3. Short-circuited `DC_LOOPS` (`DCInvalidateRange`/`DCFlushRange`/
       `DCStoreRange`) in `System::call_in_place` when no observers are active
       so native Rust AX bodies avoid full register save/restore and
       `run_in_place` round-trips for cache no-ops.
  - Verified with `cargo test --profile quick -p hle-os` (1,310/1,310 pass,
    including new unit tests for `axfx_delay` 3ch/4ch/aliasing/bounds,
    `replace()` dispatch, and the six `fp_off::DOL` entries) and muted
    7,200-frame World 1-1 benchmark: `AXFXDelayExpCallback` (`8.6%`),
    `__AXSyncPBs` (`1.8%`), and `DCFlushRangeNoSync` (`0.6%`) disappeared from
    the guest profile; `native_sdk` instructions dropped **-31.1%**
    (`1.130B` -> `778.0M`), `interpreted` dropped **-7.8%** (`45.96M` ->
    `42.37M`), total guest instructions dropped **-23.9%** (`1.486B` ->
    `1.131B`), `fpu_off` skips dropped **-6.3%** (`4.508M` -> `4.225M`), host
    time dropped `59.80s` -> `57.76s`, and the full 7,200-frame `--wav`
    capture matched the baseline **bit-for-bit** (`cmp` exit 0, SHA-256
    `bbfb18623ec497b8472bf9e4ad98f76f03a21ff0d0a9a39ca57ffe7df2b58acb`).
- **2027-01-01, Antigravity, expand E1 FPU-off integer-leaf fast path in `crates/hle-os`.**
  - Profiled live World 1-1 `fpu_off` skips (`13,234,190` baseline across 7,200
    frames with `NSMBW_RUST_BODIES_FP_LEAVES=1`) and eliminated four major
    buckets:
    1. Added `try_direct_msr` and allowed `nested_msr` with FP+EE clear for
       `PPCMfmsr` (`0x801A9B20`) and `PPCMtmsr` (`0x801A9B30`) in
       `crates/hle-os/src/lib.rs` (~3.88M skips).
    2. Allowed FPU+EE-off checked integer sync paths in
       `crates/hle-os/src/integer_sync.rs` (`GKI_disable`, `GKI_enable`,
       `OSSetCurrentContext`, `GKI_read_mbox`, `GKI_freebuf`, `GKI_send_msg`,
       `GKI_getbuf`, `GKI_getpoolbuf`, `__AXServiceVPB`, `WUD_UPDATE_SC`, etc.)
       to run top-level (`!in_native`) once modules have linked, while keeping
       `LOCK`/`UNLOCK` and `checked_nested_sync` ops nested-only (~4.2M skips).
    3. Added an exact checked integer fast path for `OSGetTime` (`0x801B5FB0`)
       in `crates/hle-os/src/integer_sync.rs` (~671k skips).
    4. Added the six pure-integer 64-bit runtime `HandKind::Pair` leaves
       (`0x802DCDD8` `__div2u`, `0x802DCEC4` `__div2i`, `0x802DCFFC` `__mod2u`,
       `0x802DD0E0` `__mod2i`, `0x802DD1EC` `__shl2i`, `0x802DD210` `__shr2i`)
       to `crates/hle-os/src/fp_off.rs` and `tools/check-fpu-leaves.py` (~280k skips).
  - Verified with `cargo test --profile quick -p hle-os` (1,305/1,305 pass,
    including new PowerPC parity tests for `OSGetTime`, top-level `GKI_DISABLE`/
    `INSTALL_CONTEXT`, direct & nested FPU-off MSR helpers, and the 64-bit
    runtime leaves), `cargo test --profile quick -p native-hooks` (114/114 pass),
    and 7,200-frame World 1-1 direct-mode comparison: `fpu_off` skips dropped
    from `13,234,190` to `4,461,438` (**-66.3%**, -8.77M skips), direct-CPU
    interpreted instructions dropped from `51.4M` to `46.7M` (-9.1%), fields
    over 16.7 ms dropped from 97 to 34, and player positions matched `FP_LEAVES=0`
    identically (`field 6400..6600`).
- **2027-01-01, Antigravity, fix slope traversal in `dBg_c` 64-bit `BGCheckData` returns (`0x800774A0`, `0x80077650`, `0x800776F0`).**
  - `d_bg_cvt_bg_check_from_unit_no` (`0x800774A0`), `d_bg_get_bg_check_data`
    (`0x80077650`), and `d_bg_get_unit_type_info` (`0x800776F0`) in
    `src/stage/bg.rs` previously truncated the 64-bit `BGCheckData` (`r3:r4`)
    return value to `u32` (and `0x800774A0` called `0x80081960` through
    `platform::call3`), and `crates/native-hooks/src/generated.rs` registered
    all three as `Kind::Word`. In direct nested mode (`NSMBW_RUST_BODIES_NEST=1`),
    `0x80077650` wrote only `r3`, leaving `r4` holding the `x` coordinate
    argument; `dBg_c::GetUnitKindInfo` (`0x80077700`) read `r4` as the tile
    kind, breaking slope detection and stopping or snapping the player on both
    uphill and downhill slopes.
  - Updated all three functions to return `u64` (preserving `r3:r4` from
    `0x80081960` with `flags &= !(0x400u64 << 32)` on the deep-tile branch) and
    moved their adapters from `generated.rs` (`Kind::Word`) to `HAND_GATED`
    (`HandKind::Pair`) in `crates/native-hooks/src/lib.rs`.
  - Verified with `cargo test --profile quick -p native-hooks` (114/114 pass),
    `diff-test --seeds 512` across `0x80077470`, `0x800774A0` (512/512, 6/6
    branches), `0x80077650`, `0x800776F0`, `0x80077700`, and `0x80081960`
    (all pass, 0 failures), full direct-mode headless runs on World 1-2 steep
    slopes (downhill and back uphill, 15.6M bodies, 0 disabled) and World
    1-1:0:5 hills (downhill and uphill in both directions, 27.1M bodies, 0
    disabled) matching the pure interpreter, plus lockstep validation on 1-2
    (132,530 validated, 0 failed) and 1-1:0:5 (132,408 validated, 0 failed).
- **2027-01-01, Antigravity, fix flagpole crash in `dAcPy_c::setDemoGoal` (`0x8013FCE0`).**
  - `d_ac_py_set_demo_goal` in `src/game/worldmap.rs` previously discarded the
    `r3` return value from `partner->vslot(0x130)` / `daPlBase_c::setDemoGoal`
    (`0x80050E60`), and `n_8013fce0` in `crates/native-hooks/src/generated.rs`
    was registered as `Kind::Void`. In direct mode that left `r3` holding the
    player pointer (`this`), so `daEnGlpole_c` (`0x80A68170`) treated it as a
    carried player slot index (`!= 0xFFFFFFFF`) and passed it to
    `daPyMng_c::getPlayer` (`0x8005FB90`), immediately faulting on guest RAM.
  - Updated `d_ac_py_set_demo_goal` and its `e236_*_f32_u32_u32` helpers to
    preserve `f1` as `f64` and return the forwarded `u32` result, and switched
    `n_8013fce0` to `Kind::Word`.
  - Verified with `diff-test --seeds 512` (`0x8013fce0`: 512/512 pass, 2/2
    branches; `0x80050e60`, `0x80152cf0`, `0x80a68170`, `0x80a684f0` all pass),
    direct-mode + Vulkan EFB + autosave replay through 1-1's flagpole to the
    World 1 map (`EXIT=0`, 0 bodies left to original), and lockstep validation
    through the flagpole sequence (133,378 validated, 0 failed).
- **2027-01-01, Codex, v0.0.1 BYOG launcher.**
  - The two import choices follow NSMB-Wii-Recompilation. The Rust launcher
    verifies local images or extracted folders and remembers the selection.
    Linux uses GTK 3 and the executable name without a Windows suffix.
  - Renamed the AX auxiliary bus module to avoid the reserved Windows
    filename AUX. The module contents are identical.
  - Tested the CachyOS archive with SMNE01 revision 1. All 98 RAM and GX
    checkpoint pairs, 423 player samples and six saves matched the E1 replay.
- **2027-01-01, Codex, E1 OS threads and mutexes.**
  - Shared scheduler, active list, wait, join and held-lock records
    across the runtime and direct blocks. The status and context
    fields use their original widths. This includes the E1 thread
    blocks under `sdk_os_rtc`. Retain the staged write overlay for
    overlapping queue links and the scalar path for partial mappings.
  - OSLockMutex and OSTryLockMutex now use the SDK's current-thread
    result. Read the count before publishing the owner. Reload the
    owner after writing the waiting handle and retry after sleep.
    The frame 1,100 lock case at seed 2 previously faulted. It now
    matches. At 2,048 seeds both lock routines passed with no flagged
    cases, down from 3,547 flagged cases before the change.
    At 8,192 seeds the two locks matched 10,434 valid cases with zero
    flagged cases, down from 13,370. The checker excluded 41,191
    inputs and exercised 11 of 12 branch outcomes.
  - At 512 seeds, 31 of 32 routines passed with 27,485 matches,
    14,192 invalid cases including 101 flagged and no mismatches.
    OSExitThread faulted in the original with random input. At both
    frame 1,100 and 2,450 it matched 266 valid cases, with 246 invalid
    and two of eight branch outcomes exercised per snapshot. The two
    snapshot runs also matched 197 and 215 valid OSLockMutex cases.
  - Linux passed 9,884 guest-memory tests, both 906-test SDK profiles,
    1,686 core tests, 107 IOS tests, 37 CPU integration tests, 21
    checker tests, 186 frontend tests including three GPU checks and
    49 script tests. The 14 routes matched 413 RAM/GX pairs, 3,440
    player samples and saves. Neither strict replay used the interpreter.
    On the 12 other routes all interpreted steps were outside the SDK.
    The default build retains 26 missing call_registers errors. The
    source-wide documentation lint still reports 12,833 findings.
    The separate ignored CPU speed test still stops at PC 0x800.
  - The unfiltered Budget 16 replays before and after f044b89e
    matched all 98 RAM hashes, 13,216,297,630 instructions, saves and
    body results. Both had 52,966 validated checks, zero failures and
    26,185 inconclusive checks. Host times were 542.38 s and 515.47 s
    with concurrent tests, so treat those as individual timings.
  - Next compare the runtime message queues and alarms with the
    direct SDK records and pinned ogws OSMessage.c and OSAlarm.c.
    EXIBios.c also has the EXI transfer and lock functions. Validate
    each caller and the hardware access order before adopting them.

- **2027-01-01, Codex, E1 GX lights.**
  - Native light records cover color, spot and distance coefficients,
    position and direction. The original reads the whole direction before
    any output store. Position still interleaves loads and stores.
    GXInitLightSpot now groups the two products in sharp mode and rounds
    the final multiply before subtraction in the second ring mode.
    The pinned ogws GXLight.c provides both attenuation calculations.
  - At 2,048 seeds the original runtime had ten spotlight failures and
    one direction failure. All 16 light routines passed at 40, 160,
    512 and 2,048 seeds. The last run had 38,912 valid matches, 714
    invalid cases, no suspects and 59 of 60 branch outcomes. At 8,192
    seeds the two repaired routines had 16,384 matches, no failures,
    no suspects and all 16 branch outcomes covered.
  - The final 512-seed checks across IOS, DVD, NAND and light routines
    covered 164 addresses with 174,196 valid matches and no failures.
    The checker excluded 39,017 invalid cases, including 17,239 flagged
    cases. Linux passed 9,879 guest-memory tests, both 903-test SDK
    profiles, 1,683 core tests, 107 IOS tests, CPU integration tests,
    21 checker tests and 186 frontend tests including the GPU checks.
    All 49 script tests passed. The 14 recorded routes matched 413
    RAM/GX pairs, 3,440 player samples and saves. Neither strict route
    used the interpreter. All 23,061,809 interpreted instructions on the
    other routes were outside the SDK range.
  - The four unfiltered Budget 16 replays for IOS, DVD, NAND and GX
    matched the same 98 hashes and all save files. Each retired
    13,216,297,630 instructions and recorded 52,966 validations, zero
    failures and 26,185 inconclusive comparisons.
  - For the next OS pass, the pinned ogws OS/OSThread.c has 23 names
    also present in the E1 hook table. OSExitThread could not be checked
    with random RAM alone. With 128 seeds and a MEM1 plus MEM2 dump at
    either field 1100 or 2450 of the standard run, each check yielded
    266 matches and 246 flagged invalid cases, covering two of eight
    branch outcomes. The same snapshots passed the two light routines.
- **2027-01-01, Codex, E1 NAND files and callbacks.**
  - Native NAND file and request records are shared across the direct SDK
    and runtime. Command offset 0x88 holds a type output pointer. In a
    file, the same offset holds a one-byte access mode. The C bridge now
    uses the pinned ogws nandComposePerm and shares the existing split,
    status, safe path and banner operations with runtime callers.
  - E1 reads the destination again after writing the file descriptor or
    stage. The open callback is resolved after publishing the result.
    Three new tests failed before these fixes. All six NAND regressions
    passed, including an overlapping status write, all 256 permission
    inputs, short buffers and RAM mirrors.
  - All 58 routines passed with 40, 160 and 512 seeds. At 512 there
    were 49,746 valid matches, no failures, and 318 of 382 branch
    outcomes covered. The invalid total was 14,847, including 12,799
    flagged cases. The type query gained 60 valid matches.
  - On Linux all 9,874 guest-memory tests and 49 script tests passed.
    Both SDK profiles, core, IOS, CPU integration, checker and frontend
    suites passed with the same totals as the DVD build.
  - The full Budget 16 gate for each of the IOS, DVD and NAND builds
    matched the pre-IOS baseline, including 98 RAM hashes, saves,
    13,216,297,630 instructions, 52,966 validated comparisons and
    26,185 inconclusive comparisons. None failed. The DVD and NAND
    builds also matched 413 RAM/GX pairs, 3,440 player samples and
    saves on the fourteen recorded routes. The two strict runs used
    no interpreter. The twelve others had 23,061,809 interpreted
    instructions, all outside the SDK.
- **2027-01-01, Codex, E1 DVD command and file records.**
  - Both execution paths use the same native commands, file descriptors,
    queue links and FST destinations. The NW4R stream constructor captures
    all 15 words before copying. The pinned ogws C helpers set up reads and
    inquiries. A new inquiry preserves the existing offset and links.
  - The runtime now rereads the priority-list links at the original
    interrupt boundaries. DVDFastOpen uses six bits of the shift count
    and reloads the file table after the offset store. Five regressions
    passed. The file-open comparison went from three failures to 2,048
    valid matches with all six branch outcomes covered.
  - All 41 routines passed at 40, 160 and 512 seeds. At 512 seeds there
    were 38,960 matches, no failures and 668 of 818 branch outcomes
    covered. The 17,616 invalid cases included 4,440 flagged by the
    checker, unchanged from baseline in the flagged count.
  - Linux passed 9,868 guest-memory tests, both 903-test SDK profiles,
    1,683 core tests, 107 IOS tests, CPU integration tests, 21 checker
    tests and 186 frontend tests including the GPU checks.
- **2027-01-01, Codex, E1 IOS and ISFS records.**
  - Direct SDK blocks and runtime callers share request headers, vectors,
    the request ring, profiling tables, heap descriptors, chunk headers,
    filesystem completions and replies. The pinned ogws C sources supply
    request setup, nullable address conversion, queue updates, profile
    matching, heap initialization and alignment. Only host records and
    32-bit handles cross the C interface.
  - Completion reloads each destination after the preceding store. Heap
    release now compares wrapping 32-bit bounds. The callback at
    0x802265C0 went from ten failures to zero and passed 2,048 valid
    comparisons covering all 26 branch outcomes. All 49 procedures passed
    at 40, 160 and 512 seeds. The 512 run had 75,762 valid matches, no
    suspects and 378 of 634 branch outcomes covered. Invalid inputs are
    excluded.
  - Linux passed all 9,863 guest-memory tests, both 902-test SDK profiles,
    1,682 core tests, 107 IOS tests, CPU integration tests, 37 replay-tool
    tests, 21 checker tests and 186 frontend tests including the three
    GPU checks. The optional CPU benchmark still stops at 0x800. The
    default build still reports the same 26 call_registers errors and
    the wider source tree has 12,833 documentation findings.
  - Strict E1 1-1 passed for one and four players with no interpreted
    instructions. All 209 RAM and GX hash pairs, 2,495 player samples,
    native counters, draw counts and saves matched.
- **2027-01-01, Codex, E1 report and filter discrepancies.**
  - The split report rereads its input after overlapping stores. DPD
    uses signed bounds, omits calls for empty points and evaluates
    sin, cos, cos and sin per valid point. The X and Y results are
    published on opposite sides of the last two calls.
  - Acceleration and pointing use ordered comparisons, two squares
    for the gain and the existing Broadway floating-point helpers.
    Pointing reads both coordinates and their deltas before storing
    the magnitude. The coordinate is the first operand for addition
    when both inputs are NaNs. Initialization divides in double
    precision before rounding to single.
  - The six routines went from 39 failures to zero at 2,048 seeds.
    There were 15,355 valid matches, no suspects and 143 of 158
    branch outcomes covered. All 85 routines passed at 40, 160 and
    512 seeds. At 512 there were 56,046 valid matches, with 167
    suspect cases still reported separately and 1,327 of 2,012
    branch outcomes covered. Invalid inputs are excluded.
  - Linux passed all 11 controller record tests and all 9,856
    guest-memory tests, 21 checker tests, 37 replay-tool tests and
    186 frontend tests including three GPU checks. SDK profiles,
    core, CPU integration and IOS tests also passed. The default
    build and documentation diagnostics below remain unchanged.
  - Single-player and four-player 1-1 used no interpreter. Across
    those runs and 12 more maps, all 413 RAM and GX checkpoint pairs,
    3,440 player samples, draw counts and save files matched. The
    other maps used zero interpreted instructions in the SDK range
    and 23,061,809 outside it.
- **2027-01-01, Codex, E1 WPAD and KPAD controller records.**
  - Routed 1,260 runtime view constructions through native records.
    Six tests check the 269 fields and array projections, mirrored and
    partial RAM, overlapping fields, nested loans, MMIO access widths,
    and ogws arithmetic. The SDK supplies report selection, copy
    counts, held-button accumulation, comparison and radio averaging.
  - The same 85 routines produced identical comparison reports at
    40, 160 and 512 seeds before and after the conversion. The last
    run had 55,965 successful comparisons and 22 failures across six
    routines. The original failures involve two report decoders,
    acceleration filtering, sample handling, pointing and initialization.
  - Linux passed 9,851 guest-memory tests, both 898-test SDK profiles,
    1,678 core tests, 107 IOS tests, 37 CPU integration tests, 37
    replay-tool tests, 21 checker tests and 186 frontend tests including
    three GPU checks. The optional CPU benchmark still stops at 0x800.
    The default build still has 26 missing call_registers diagnostics
    and the wider source tree has 12,833 documentation findings.
  - Single-player and four-player 1-1 used no interpreter. Across
    those and 12 other maps, 413 RAM and GX checkpoint pairs, 3,440
    player samples, draw counts and save files matched. The maps
    still interpreted 23,061,809 instructions outside the SDK range
    and zero inside it.
- **2027-01-01, Codex, E1 WPAD command queues.**
  - Shared the native descriptors, slot decoder and ogws operations
    with runtime producers, the manager, disconnect and report output.
    Sample signed cursors anew after guest calls. Preserve padding,
    frame copies and partial records at bank boundaries.
  - Corrected the manager's equality checks, connection LED shift
    and two signed queue checks. The short producers count under
    their existing interrupt lock. Dispatching another pair of guest
    calls there moved timestamps by one tick on 8-24.
    The second temporary copy stays in the local arena for these
    producers. Placing it in the caller's frame changed 36 bytes at
    field 1100 on 1-1 and 16 bytes at field 6300 on 3-20.
  - All 21 affected routines passed at 40, 160 and 512 seeds. At
    512 the failure count fell from 21 to zero, with 8,252 valid
    comparisons covering 430 of 580 branch outcomes. Five routines
    at 2,048 seeds went from 36 failures to zero with 10,914 valid
    comparisons. These runs exclude invalid inputs.
  - Linux passed 9,845 guest-memory tests, both 898-test SDK profiles,
    1,678 core tests, 107 IOS tests, 37 CPU integration tests,
    21 checker tests and 186 frontend tests including three GPU checks.
    The optional CPU benchmark still faults at 0x800. The default
    build still has 26 missing call_registers diagnostics. SDK docs
    passed and the wider source tree still reports 12,833 findings.
  - Single-player and four-player 1-1 ran without interpreter fallback.
    Across those runs and twelve other maps, all 413 RAM and GX
    checkpoint pairs, 3,440 player samples, draw counts and save
    files matched. The maps still used 23,061,809 interpreted
    instructions outside the SDK and zero in its range.
- **2027-01-01, Codex, E1 SDK single steps.**
  - The E1 frontend opts into a separate selector for unbound steps.
    Existing block-only callers still skip single instructions.
    Generated code, strict misses and code invalidation keep their
    prior rules. The seven sound steps use checked accesses so a
    disabled FPU can trap and a fault can retry at the original PC.
  - To rerun the recorded checks, set `NSMBW_TEST_SDK_STEPS` to a
    private E1 profile with one row per SDK address from the union
    of the twelve previous map runs' single-step misses. The test
    compared 720 CPU and memory states and rejected 1,920 single-bit
    changes. The built-in examples also run without that profile.
  - Both Linux 1-1 routes kept the same counts with no interpreter
    use. The twelve maps went from 6,934 SDK steps in the interpreter
    to zero. Each map retained the same non-SDK fallback addresses,
    instructions and visit counts. All 413 RAM and GX checkpoint pairs,
    3,440 player samples, draw counts and save files matched.
  - Linux passed both 898-test SDK profiles, 1,678 core tests,
    9,836 guest-memory tests, 107 IOS tests, 37 CPU integration
    tests, 21 checker tests, 186 frontend checks including GPU and
    32 replay tool tests. The separate ignored CPU benchmark still
    faults at 0x800 with floating point disabled. The SDK documentation
    check passed. The source tree still has 12,833 documentation
    findings. The frontend formatting differences predate this change.
- **2027-01-01, Codex, E1 L2CAP records and signaling.**
  - Replaced 275 layout accesses in the Bluetooth runtime. The C
    records retain their original layout. E1 keeps extra queue and
    option data alongside them. Incomplete records and caller-owned
    tables outside the pools still use individual RAM accesses.
    The runtime now calls Broadcom's PSM check, service allocator
    and signaling header writer. The platform still publishes the
    two halfwords and twelve wire bytes in E1 order.
  - At `0x80212674`, the registration copy loads two words before
    each pair of stores. A source just four bytes before the
    destination exposed the former one-word loop. The new regression
    failed with the old routine and passed after the change.
    At 512 seeds the same routine went from seven mismatches to
    2,047 passing comparisons and one invalid input in each mode.
  - All 83 entry points passed at 40 seeds with 6,866 comparisons.
    At 160 seeds both modes matched 26,489 comparisons with zero
    failures. The two inconclusive rows are unchanged. Seed 74 at
    `0x80213240` exceeded the call limit on both sides and seed 634
    at `0x80215CEC` faulted in E1.
  - Linux passed 9,836 guest-memory tests, both 893-test SDK
    profiles, 1,673 core tests, 107 IOS tests, 37 CPU integration
    tests, 21 checker tests, 186 frontend checks including the GPU
    tests, and 32 replay tool tests. The separate ignored CPU speed
    benchmark enters the uninitialized FP exception vector at 0x800.
    A standalone four-instruction check reproduced this with the
    default MSR and ran with MSR_FP set. CPU sources are unchanged.
    The 26 missing `call_registers` errors without guest memory
    and 12,833 source documentation findings are unchanged.
  - Both strict 1-1 replays used zero interpreter fallback. Together
    with 12 maps, all 413 RAM and GX checkpoint pairs, 3,440 player
    samples and save files matched. Of 6,934 remaining SDK single
    steps at 60 addresses in the maps, 6,927 were branches or returns.
- **2027-01-01, Codex, E1 HCI packets and overlapping sources.**
  - Replaced 682 generated packet view sites in 117 routines. The
    runtime uses 71 typed fields and the existing Broadcom C routines
    for 59 command builders and four opcode reads. Event filters,
    stored keys and periodic inquiry have distinct store orders.
    Keep the offset relative to the original buffer when reading a
    command. Headroom and short headers still allow scalar access.
  - The initial conversion reproduced four earlier failures at 160
    seeds. At `0x8020CD34`, E1 samples the three LAP bytes between
    stores. At `0x80216FF0`, E1 reloads each option before writing
    its next byte. At `0x8021D8B4`, the RFCOMM address and control
    can change after a frame store. All three inputs can alias the
    output even through a different virtual address.
  - The three new overlap tests failed against the former routines
    and passed with the new read order. At 512 seeds the three
    routines went from 20 failures to zero, with 2,764 matches in
    each mode. One more generated input was invalid. The 40-seed
    comparison passed all 192 routines and 16,558 cases per mode.
    At 160 seeds the same set produced 65,787 matches, no failures
    and two inconclusive routines. Both sides hit the 600-call limit
    at `0x80213240` seed 74. E1 faulted at `0x80215CEC` seed 634.
  - Linux passed 9,832 guest-memory tests, both 890-test direct SDK
    profiles, 1,670 core library tests, 107 IOS tests, 37 CPU
    integration tests, 21 checker tests, 186 frontend tests including
    three GPU checks, and 32 replay tool tests. The build without
    guest memory has the same 26 missing `call_registers` errors.
    The source documentation scan still reports 12,833 findings.
  - Both strict 1-1 replays ran without interpreter fallback.
    Across these and 12 map runs, 413 memory and GX checkpoint
    pairs, 3,440 player samples and all save files matched. The
    maps still used 6,934 single steps at 60 SDK addresses.
- **2027-01-01, Codex, HID SDP callback frame.**
  - At `0x801FE174`, E1 writes the initial status at r1+8. A successful
    handle lookup can write r1+9. The adapter preserves r29 through r31
    from r1+20 onward. The handler at `0x801FEEC0` reads the high half
    of saved r30 at message+16. It previously saw zero in both failing
    cases. A separate slot-only experiment left both failures in place.
  - The adapter regression checks both outcomes with the SDK on and
    off. In the two failing inputs, notification 0x5a1e now agrees
    with E1. The 40-seed runs still passed 8,913 comparisons across
    92 callers in each mode. At 160 seeds, both modes produced 32,902
    passing comparisons and zero failures. The checker left 89 passes
    and three inconclusive rows. Replaying the reported seeds, the
    original faulted on `0x801FE174` seed 276 and `0x80215CEC` seed 634.
    Both sides exceeded 600 calls on `0x80213240` seed 74.
  - Linux passed 9,826 guest-memory tests, 114 native-hook tests, the
    new integration test, 21 differential tool tests and 186 frontend
    checks including three GPU tests. The 26 errors without guest-memory
    and 12,833 source documentation findings are unchanged.
  - Standard and four-player 1-1 required zero interpreter fallback.
    Across those and the 12 map runs, all 413 RAM/GX pairs, 3,440
    player samples and save files matched. The maps still used 6,934
    single steps at 60 SDK addresses.
- **2027-01-01, Codex, HID and ACL runtime records.**
  - The Bluetooth and input runtimes now share both HID tables, the
    application controls and all four ACL links with the existing
    Broadcom adapters. This covers 379 generated view sites. The C
    layouts are unchanged. The executable contains all 17 C routines
    used by these three modules. Payloads, partial words, short records
    and out-of-range handles still follow E1 memory access order.
  - Five new tests cover the two RAM aliases, every slot, partial
    writes, release callbacks, SDK handoffs and invalid pointers.
    All 92 callers passed 8,913 comparisons in each mode at 40 seeds.
    Linux passed 9,826 guest-memory tests, 315 focused checks, 886
    SDK tests per input profile, 1,773 library tests, 37 CPU integration
    tests, 21 differential tool tests, 32 script tests and 186 frontend
    checks including the GPU tests. Both revisions without guest-memory
    reported the same 26 missing `call_registers` errors. Source
    documentation findings held at 12,833.
  - Both strict 1-1 runs used zero interpreted instructions. With the
    twelve other maps, 413 RAM/GX pairs, 3,440 player samples and all
    saves matched. The maps still used 6,934 SDK single steps.
  - At 160 seeds the prior and current builds gave identical verdicts.
    Of the 92 rows, 91 agreed in every column. SDP startup gained six
    passing cases after 32-bit address wrapping replaced a host-width
    overflow. Both revisions failed two callback cases at `0x801FE174`.
    L2CAP at `0x80213240` and `0x80215CEC` remained inconclusive.
- **2027-01-01, Codex, rail camera matrix.**
  - Fixed the intermittent 7-3 write fault in `PSMTXCopy`. The caller
    at `0x8000F570` passed the low 32 bits of a host address to the
    camera. It now uses one 56-byte guest local in the original frame.
    The callback flags are written back after each entry. The camera
    output keeps its incoming bytes until the camera writes to it.
  - Two tests reproduced the error before the change and passed after
    it. A separate check used the original PowerPC routine with stubbed
    callbacks for 4,096 inputs. All 87,631 calls matched in arguments
    and local bytes, including 1,650 matrix requests. The 40-seed
    differential run passed 208 cases for the caller, camera and copy.
    Linux passed 9,823 guest-memory tests, 21 differential tool tests
    and 186 frontend tests including the three GPU checks.
  - Four 7-3 runs with the direct SDK on and off matched each other
    without faults or dropped bodies. Two independent runs with the
    original PowerPC rail routine agreed on GX, geometry, player samples
    and saves. Whole RAM differed from that reference at fields 6400,
    6500 and 6600. Dumps confined the differences to the main stack
    and the five DVD history timestamps. All bytes matched at 6700.
  - The other eleven map routes matched the previous revision. Both
    strict 1-1 replays ran without interpreter fallback. Including
    the SDK on/off comparison on 7-3, all 413 RAM/GX pairs, 3,440
    player samples and saves matched. The launcher is unchanged.
- **2027-01-01, Codex, Bluetooth runtime records.**
  - The runtime and the Broadcom adapters now use the same 16 peer
    and 24 service slots in the native SDK. This covers 220 device and
    36 service view sites. All 24 scalar fields were compared against
    the generated layouts in both directions. Short, unaligned and
    non-SDK records still use scalar access. Tests cover loan changes,
    callback stores, aliases and nested scopes.
  - All 38 registered callers passed 4,627 comparisons per mode at
    40 seeds, including a run with native records and the reference
    CPU left independent. Linux passed 9,821 guest-memory tests,
    313 focused checks, 884 SDK tests per input profile, 1,771 library
    tests, 37 CPU integration tests, 21 differential tool tests, 32
    script tests and 186 frontend checks including the GPU tests.
    Both revisions without guest-memory reported the same 26 missing
    `call_registers` errors. Source documentation findings held at 12,833.
  - Both strict 1-1 runs used zero interpreted instructions. Eleven
    other maps matched immediately. On 7-3 the first reference avoided
    the old matrix copy fault and differed at 13 RAM hashes from field
    6400. Its GX, player samples and saves matched. Four fresh runs of
    7-3 across both builds and both SDK settings agreed and logged
    the fault at different addresses. Including the repeat, 413 RAM/GX
    pairs, 3,440 player samples and saves matched. The maps still used
    6,940 SDK single steps at 62 addresses. The launcher is unchanged.
- **2027-01-01, Codex, E1 Bluetooth peers and services.**
  - Reused Broadcom's Apache-2.0 [device manager](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/stack/btm/btm_dev.c)
    and [service and access code](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/stack/btm/btm_sec.c)
    from ogws. BTM has 16 peers, 24 services, six registered callbacks
    and two name listeners. E1 reloads the second mask word after the
    first store, and the service flags after binding a peer. Both can
    overlap their inputs. Raw callback stores can change a record
    without changing the RAM write generation.
  - Each input profile passed 1,069 CPU comparisons over 63 blocks in
    a shared session. Checked C layouts for Linux and Windows x64 and
    Apple arm64. ASan and UBSan passed 65,536 sequences. Linux passed
    312 focused tests, 883 SDK tests per profile, 1,770 library tests,
    37 CPU integration tests and 32 replay script tests.
    All 186 frontend tests passed, including three GPU checks.
    All 14 replays matched 413 RAM/GX pairs, 3,440 player samples and
    save trees. Both strict 1-1 runs used zero interpreter instructions.
    Map runs still used 6,940 single steps at 62 SDK addresses. Both 7-3
    runs still logged the write fault in 0x801c0500 with differing
    destinations. The installed launcher is unchanged.
- **2027-01-01, Codex, E1 application HID host.**
  - Adapted Broadcom's Apache-2.0 [HID API](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/bta/hh/bta_hh_api.c),
    [actions](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/bta/hh/bta_hh_act.c),
    [state handling](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/bta/hh/bta_hh_main.c)
    and [device registration](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/bta/hh/bta_hh_utils.c)
    from ogws. The enable loop splits across four blocks. A state
    store can replace the action byte. A callback message reloads
    its payload pointer after the first three stores. The HID host
    reconciles changed device and packet fields through RAM mirrors.
  - Each profile passed 616 comparisons against the CPU covering all
    16 devices in one session. C layouts passed checks targeting Linux
    and Windows x64 and Apple arm64. ASan and UBSan passed 65,536
    sequences. Linux passed 301 focused tests, 879 SDK tests per profile,
    1,766 library tests, 37 CPU integration tests and 32 script tests.
    All 186 frontend tests passed, including three GPU checks.
    All 14 replays matched 413 RAM/GX pairs, 3,440 player samples
    and saves. The two strict 1-1 runs used zero interpreter instructions.
    Map runs still used 6,940 single steps in the SDK range. Both 7-3
    logs still show a write fault in 0x801c0500 at differing addresses.
    The installed launcher is unchanged.
- **2027-01-01, Codex, E1 Bluetooth manager.**
  - Reused Broadcom's Apache-2.0 [connection](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/stack/btm/btm_acl.c),
    [controller](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/stack/btm/btm_devctl.c)
    and [power](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/stack/btm/btm_pm.c)
    routines from ogws. E1 copies each request as two pairs of
    halfwords and a final halfword containing the mode and padding.
    Completion releases the pending link after the callback and leaves
    the caller ID intact. The two listener masks clear independently
    of their callback handles.
  - Standard and four-player profiles exercised 95 and 100 affected
    blocks respectively. Each passed 188 comparisons against the CPU
    in one session spanning all four links. The C layout checks passed
    on Linux and Windows x64 and Apple arm64 targets. ASan and UBSan
    passed 65,536 sequences. Linux passed 298 focused tests, 876 SDK
    tests per profile, 1,763 library tests, 37 CPU integration tests,
    186 frontend tests and 32 replay-tool tests. The separate ignored
    guest-cpu speed benchmark fails in its floating-point loop at
    0x800. It does not link hle-os.
  - All 14 replays matched 413 RAM/GX pairs, 3,440 player samples
    and their save files. Both strict 1-1 runs used zero interpreter
    instructions. The maps still used 6,940 single steps in the SDK
    range. Both 7-3 logs show a write fault in 0x801c0500 at differing
    addresses. The installed launcher is unchanged.
- **2027-01-01, Codex, E1 Bluetooth packet framing.**
  - Adapted Broadcom's Apache-2.0 [l2cu_build_header](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/stack/l2cap/l2c_utils.c)
    and [l2c_rcv_acl_data](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/stack/l2cap/l2c_main.c)
    with the peer data, response and configuration paths. E1 reads the
    HCI length before updating the offset. The length and CID that follow
    can overlap that store. Keep bytewise reloads for overlapping sends.
  - The two profiles contained 199,095 and 783,721 visits to 24 affected
    blocks. Verified 338 CPU comparisons per profile in a session with
    ten channels, mirrored packet handles and overlapping buffers.
    ASan and UBSan passed 65,536 sequences. Linux passed 263 focused
    checks, 873 SDK tests per profile, 1,760 library tests, 37 CPU
    integration tests, 186 frontend tests and 32 replay-tool tests.
    PowerShell needed a wide terminal and isolation from stalled mounts.
    All 14 replays matched 413 RAM/GX pairs, 3,440 player samples and
    their saves. Both strict 1-1 runs used zero interpreter instructions.
    Maps still used 6,940 SDK single steps. Both 7-3 logs show a write
    fault in 0x801c0500 at different addresses. Launcher unchanged.
- **2027-01-01, Codex, E1 Bluetooth L2CAP registration and link credits.**
  - Adapted Broadcom's Apache-2.0 [l2c_utils.c](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/stack/l2cap/l2c_utils.c)
    and its API, command, link and channel code. E1 copies ten callback
    handles in pairs and starts signaling IDs at zero. Keep the link
    and controller credit updates separate. Completion can return a link
    credit before the controller window changes.
  - Compared 286 operations with E1 in one session per profile, including
    every service, channel and link. Checked 81 overlapping callback
    tables, snapshot changes and 65,536 ASan and UBSan sequences.
    Linux passed 259 focused checks, 869 SDK tests per profile, 1,756
    library tests, 37 CPU integration tests, 186 frontend tests and 32
    replay-tool tests. All 14 runs matched 413 RAM/GX pairs, 3,440 player
    samples and the save files. Both strict 1-1 runs used zero interpreter
    instructions. The map runs still used 6,940 SDK single steps.
    Both 7-3 logs show a fault in 0x801c0500 at different write addresses.
    The installed launcher is unchanged.
- **2027-01-01, Codex, E1 Bluetooth HID connections and reports.**
  - Adapted Broadcom's Apache-2.0 [hidh_conn.c](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/stack/hid/hidh_conn.c)
    and HID definitions from ogws. The saved control channel is read
    after the reason clears and before the state changes. Reload the
    handler after publication and the congestion bit after setting the
    packet length. A callback or a RAM alias can change either.
  - Stepped 20 recorded blocks for each of 16 devices in one session.
    ASan and UBSan passed 65,536 connection and packet sequences.
    Linux passed 237 focused checks, 866 SDK tests per profile,
    1,753 library tests and 37 CPU integration tests.
    The 186 frontend and 32 replay-tool tests passed. PowerShell
    needed a wider terminal to keep error strings on a single line.
    All 14 runs matched 413 RAM/GX pairs, 3,440 player samples and 14
    save trees. Both strict 1-1 runs used zero interpreter instructions.
    The map runs still used 6,940 SDK single steps. Both 7-3 logs
    show a fault in 0x801c0500 at different write addresses.
    The installed launcher is unchanged.
- **2027-01-01, Codex, E1 WPAD reset and reconnect.**
  - Adapted [the ogws reset routine](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/WPAD/WPAD.c#L713).
    Keep the connection callback across reset. A command can change
    during the clock calls. Reload before clearing the read parameters.
    The radio sample starts at 100 on connection. Both manager paths
    check the native status request.
  - Linux on duobeast passed 216 focused checks, 864 SDK tests per
    profile, 1,751 library, 37 CPU integration and 186 frontend tests.
    ASan and UBSan passed 65,536 reset sequences. Both strict 1-1
    routes used zero interpreter instructions. With the 12 map routes
    they matched 413 RAM/GX pairs, 3,440 player samples and 14 save
    trees. Map routes still used the interpreter for 6,940 single
    instructions in the SDK range. The 7-3 fault still appears in the
    reference and test logs. The installed launcher is unchanged.
- **2027-01-01, Codex, E1 WPAD command transfer and completion.**
  - Reused [ogws __SendData](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/WPAD/WPAD.c#L2184)
    and the [WPADCommand layout](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/include/revolution/WPAD/WPADInternal.h).
    Preserve interleaved stores if the response aliases the command.
    A callback can replace the active read before its next fragment.
  - Matched 22 blocks across 704 CPU comparisons and verified 65,536
    requests under ASan and UBSan. Passed 214 focused checks, 862 SDK
    tests per profile, 1,749 library tests, 37 CPU integration tests
    and 186 frontend tests. All 14 replays matched 413 RAM/GX pairs,
    3,440 player samples and save trees. Zero interpreter use on both
    strict routes. Map single steps and the 7-3 issue remain.
- **2027-01-01, Codex, E1 WPAD input and radio.**
  - Adapted [WPAD.c from ogws](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/WPAD/WPAD.c#L185)
    for four controller records. The receive buffer can change between
    reports. Reload the copy count after the callback, and the filter
    period after storing the remainder because these fields can alias.
  - Verified nine input blocks against CPU stepping in a native session.
    Used the local E1 executable to test all 17 radio and list blocks
    separately, including radio paths absent from both 1-1 profiles.
    ASan and UBSan passed 16,777,216 averages and 1,310,720 filter updates.
    The 195 focused, 858 SDK checks per profile, 1,745 library, 37 CPU
    integration and 186 frontend tests passed. All 413 RAM/GX pairs,
    3,440 player samples and 14 save trees matched. Both strict routes
    used zero interpreter instructions. The 7-3 issue remains.
- **2027-01-01, Codex, E1 WPAD command queues and manager timers.**
  - Adapted the CC0 [WPAD queue routines](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/WPAD/WPAD.c#L2511)
    and [management timers](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/WPAD/WPAD.c#L697).
    Keep the signed cursor, raw subtraction and full increment live
    across branches. Reconcile the queues by physical RAM address.
    Memset, memcpy and the two lock boundaries still dispatch separately.
  - Matched 21 recorded blocks against CPU steps in one session.
    ASan and UBSan passed 524,288 queue and 65,536 timer cases. All
    191 focused checks, 854 SDK tests per profile, 1,741 library,
    37 CPU integration and 186 frontend tests passed. Both strict
    replays used zero interpreter instructions. Together with 12 map
    replays they matched 413 RAM/GX pairs, 3,440 player samples and
    all 14 save trees. The 7-3 issue and map single steps remain.
- **2027-01-01, Codex, E1 OS alarm queue.**
  - Adapted [OSAlarm.c from ogws](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/OS/OSAlarm.c#L38)
    using host records and 32-bit handles. The periodic deadline
    uses the operands already sampled by E1. Preserve the carry,
    partial product, link writes and callback order across dispatches.
    The CPU still handles clock reads and context switches.
  - Compared insertion and expiry to CPU stepping, including a
    restored queue, overlapping links and tick wrap. ASan and UBSan
    passed 65,536 cases. The 103 focused, 851 SDK checks per profile,
    1,738 library, 37 CPU integration and 186 frontend checks passed.
    The strict 1-1 replays used no interpreter. Together with the
    12 map runs they matched 413 RAM/GX pairs, 3,440 player samples
    and 14 save trees. Map single steps and the existing 7-3 fault
    remain. Documentation lint passed for direct_sdk. The unchanged
    root src tree has 12,833 pre-existing doc findings.
- **2027-01-01, Codex, E1 mutexes.**
  - Reused the [ogws OS mutex routines](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/OS/OSMutex.c#L9).
    A thread can resume from sleep with a different owner or queue
    tail. Reload the affected records and use the live linkage from
    the registers. Keep notification order on partial overlaps.
  - Tested 30 recorded blocks, nested and recursive locks, contention,
    wake and retry, checkpoint changes and partial descriptors.
    Checked 65,536 sequences under ASan and UBSan. All 95 focused
    tests, 849 direct SDK checks per profile, 1,736 library and
    186 frontend tests passed. All 14 replay comparisons matched
    413 RAM/GX pairs, 3,440 player samples and every save tree.
    Both strict 1-1 runs finished without using the interpreter.
- **2027-01-01, Codex, E1 HCI packets and command credits.**
  - Reused Broadcom's [command builders](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/stack/hcic/hcicmds.c#L1110),
    [event and credit handling](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/stack/btu/btu_hcif.c#L217)
    and [stream macros](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/include/revolution/BTE/stack/include/bt_types.h).
    Preserved the big-endian buffer lengths, little-endian opcodes and
    byte writes. Saved commands can have new offsets after a copy.
    A short mapping can still dispatch two bytes.
  - Verified command construction, copy, credit wrap, send, event,
    completion and vendor lengths against CPU steps. ASan and UBSan
    covered all 65,536 opcode and credit values. All 74 focused tests,
    847 SDK tests per profile, 1,734 library tests and 186 frontend
    checks passed. Matched 413 RAM/GX pairs, 3,440 player samples and
    all saves across 14 replays, with zero interpreted instructions
    in both strict 1-1 runs.
- **2027-01-01, Codex, E1 GKI timers.**
  - Adapted the [Broadcom timer routines](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/gki/common/gki_time.c#L838)
    for the recorded direct blocks. Bluetooth tasks and system events
    share the same host lists. Entries keep relative ticks, event code,
    links and the active byte. Split insertions and removals preserve
    intermediate stores. Aliased or short descriptors retain the ordered
    field accesses. Other callers still need the mirror.
  - All 56 focused tests and 844 SDK checks on each profile passed.
    Compared timer lifecycles to CPU stepping at every block. Checked
    all 256 task IDs and 65,536 sequences under ASan and UBSan.
    The 14 replays matched all 413 RAM/GX pairs, 3,440 player samples
    and save trees. Strict standard and four-player 1-1 used no
    interpreter. The map runs still used 6,940 single steps at 62 SDK
    addresses. The known 7-3 fault also appears with the SDK off.
- **2027-01-01, Codex, E1 GKI buffer pools and event delivery.**
  - Reused the [Broadcom pool operations](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/gki/common/gki_buffer.c#L390)
    and [event update](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/rvl/gki_ppc.c#L255).
    The allocation count and high-water mark become visible in
    separate blocks. Freeing uses the count already in the register
    even if the guest rewrote it. Delivery restores the outer mask.
  - Tested all nine pools through RAM mirrors and all eight task
    slots. A C harness checked all 65,536 count values and masks
    under ASan and UBSan. All 44 focused tests and 841 SDK tests per
    profile passed. The 14 comparisons matched 413 RAM/GX pairs,
    3,440 player samples and all saves. The two strict 1-1 runs used
    no interpreter. The SDK-off 7-3 log also shows the caught matrix
    copy fault at 0x801C0500 and its callers 0x802540B0 and 0x8000F570.
- **2027-01-01, Codex, E1 GKI task mailboxes.**
  - Adapted the [Broadcom send and receive routines](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/gki/common/gki_buffer.c#L658)
    for the eight tasks and four mailboxes per task. Verified the
    ordering of guest writes and the stale tail on drain and refill.
    A guest link change invalidates just the affected queue.
  - The 33 focused tests and 838 SDK tests per profile passed.
    A standalone C check ran 65,536 packet and mailbox round trips
    under ASan and UBSan. The 14 replays matched 413 RAM/GX pairs,
    3,440 player samples and all saves. The two strict 1-1 runs
    used no interpreter. The existing 7-3 fallbacks were unchanged.
- **2027-01-01, Codex, E1 GKI interrupt masks and packet queues.**
  - Built the [interrupt stack](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/rvl/gki_ppc.c#L299)
    and [queue operations](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/BTE/gki/common/gki_buffer.c#L761)
    with the existing C build. The pinned BTE NOTICE accompanies
    the sources. Host records use 32-bit handles for guest addresses.
  - The 16 slots exclude the padding after the mask array. Invalid
    depths keep the byte wrap and ordered E1 stores. A restored queue
    with unknown links uses the existing RAM path until empty.
  - All 19 focused tests passed, including every depth and a full
    three-packet sequence checked against single steps. Both strict
    replays ran without interpretation. The 14 runs matched 413 RAM/GX
    pairs, 3,440 player samples and all save trees. The three caught
    panics on 7-3 also occurred on its SDK-off reference run.
- **2027-01-01, Codex, E1 sound channel and track cleanup.**
  - Used the existing lock, dispatch, list, saved-float and mixing
    routines. A mid-call entry keeps the already computed mix offset.
    Checked the [thread callbacks](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/nw4r/snd/snd_SoundThread.cpp#L83),
    [channel cleanup](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/nw4r/snd/snd_Channel.cpp#L283)
    and [track release](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/nw4r/snd/snd_SeqPlayer.cpp#L234)
    against ogws. The E1 mutex and callback list offsets agree. The
    player track array starts at 0x100 in E1 and 0xB8 in ogws. The
    E1 envelope has an extra hold phase. Keep those layouts separate.
  - `recorded_sound_cleanup` covered 101 distinct blocks in 12,928
    CPU comparisons. To reproduce, use the pre-change residual profiles
    from 5-2 (2), 6-4 (3), 7-3 (90) and 8-24 (9). The three envelope
    blocks occur on both 6-4 and 7-3.
  - Compared the stereo sample streams against the SDK-off baseline
    for those four courses. Each matched 854,784 frames at 32 kHz
    and the SHA-256 of the sample bytes. The check streamed the data
    through a pipe. The final seek to rewrite the header fails on
    pipes, so the check counted the frames directly and excluded the
    header. All four runs also matched RAM, GX, player and save data.
  - The full 14-route check matched 413 RAM/GX pairs, 3,440 player
    samples and all save directories. The two strict 1-1 runs used
    no interpreter. The other twelve matched without strict mode.
- **2027-01-01, Codex, E1 WPAD radio quality, AX and EGG.**
  - Compiled the [ogws sensitivity calculation](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/WPAD/WPAD.c#L185)
    in C. The average matched all 16,777,216 input pairs. The clamp
    and the two dwell times stay separate at E1 branch boundaries.
    Checked [AX priority removal](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/AX/AXAlloc.c#L76)
    and [EGG message lookup](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/egg/util/eggMsgRes.cpp#L123)
    with mirrored and overlapping pointers.
  - `recorded_radio_and_lists` covered seven blocks on the earlier 7-3
    profile and 17 with ten additional E1 cases, for 4,352 comparisons.
    All 14 replays matched the reference, including 413 RAM/GX pairs,
    3,440 player samples and all 14 save directories. This covered
    another 155 instructions across the twelve course profiles.
- **2027-01-01, Codex, safe NAND saves, move, home and banner.**
  - Reused the ogws [NANDFileInfo and NANDBanner layouts](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/include/revolution/NAND/nand.h#L90).
    The Wii strings remain 16-bit on all hosts. Followed the
    [safe open and close sequence](https://github.com/ACreTeam/cf-decomp/blob/ecef279ab1d55d74c40b0ad86c0964951495a9ca/lib/RVL_SDK/src/nand/NANDOpenClose.c#L178),
    [move checks](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/NAND/nand.c#L249)
    and [banner initialization](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/NAND/NANDCore.c#L439).
    Each ISFS request can fail independently. Only successful closes
    reach the rename. Each MSL copy step commits one byte or code unit.
  - Run `recorded_safe_writes` with the 7-3 profile from before this
    batch for the 94 recorded blocks. Added 25 cases from the local E1
    for 119 blocks total and 15,232 exact CPU comparisons.
  - All 413 memory and graphics checks, 3,440 player samples and 14
    save directories matched. Both strict 1-1 runs used no interpreter.
    Each of 6-4, 7-3, 8-24 and 9-1 moved 1,127 instructions to native code.
- **2027-01-01, Codex, synchronous E1 NAND and IOS file requests.**
  - Wired NAND create, open, write and close through the existing path,
    permission, error and IOS routines. Reused the ogws C
    [permission check](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/NAND/nand.c#L498),
    [file status stores](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/NAND/NANDOpenClose.c#L60)
    and [ISFS layouts](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/FS/fs.c#L55).
    GetAttr reads through preceding output writes, including mirrors.
    IOS write and seek share the existing request allocator and submission.
  - Run `recorded_file_requests` with the pre-change 7-3 profile for the
    90 recorded blocks. The local E1 test also included 24 more paths
    and matched 14,592 single-step cases across all 114 blocks.
  - Both strict 1-1 runs and twelve other courses matched all 413
    RAM/GX pairs, 3,440 player samples and 14 save directories. On
    6-4, 7-3, 8-24 and 9-1 each the file helpers handled 748 more
    instructions. Both 1-1 routes ran with no interpreter fallback.
- **2027-01-01, Codex, native NAND attributes.**
  - `crates/hle-ios/src/nand_metadata.rs` keeps typed records in the
    host table and recovery log. The guest record still has a 64-byte
    path between the IDs and the four trailing bytes. No index migration.
  - The same tests passed before and after conversion for packed and
    padded IPC records, NA01 and NA02 with a pending create, truncated
    inputs, and all 64 sets of read/write permissions. Comparing against
    `007ba78d` over every group ID matched 262,144 records and 4,718,592
    access checks.
  - All 14 isolated save directories matched byte for byte, including
    the private attribute index. Both strict 1-1 routes and 12 more
    courses matched 413 RAM/GX pairs and 3,440 player samples.
- **2027-01-01, Codex, E1 NAND permissions and ISFS creation.**
  - Compiled the original [nandSplitPerm](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/NAND/nand.c#L387)
    and reused the [ISFS record and field assignments](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/FS/fs.c#L271)
    in `crates/hle-os/upstream/ogws` with the upstream CC0 license.
    Both create requests still issue the IOS call. The descriptor load
    observes all four byte stores, even through a RAM mirror.
  - Run `recorded_creation` alone with `NSMBW_TEST_DIRECT_PROFILE` set to
    the SDK-off 7-3 profile for 32 recorded blocks. Local E1 checks also
    covered 12 additional branches, including failed allocations. All
    11,264 CPU comparisons passed, along with all 256 permission bytes.
  - Both strict 1-1 runs matched all 209 RAM/GX pairs with zero
    interpreted instructions. Twelve more courses matched all 204
    SDK-off pairs and 945 player samples. Creation and permissions
    handled 280 more instructions each on 6-4, 7-3, 8-24 and 9-1.
- **2027-01-01, Codex, E1 ARC and EGG archive lookup.**
  - The current U8 directory lives in the native session. Reconcile
    fields on demand so raw edits, aliases and restored saves remain
    visible. Preserve output order if file info overlaps the entry.
    Checked the [ARC](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/revolution/ARC/arc.c#L64)
    and [EGG](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/egg/core/eggArchive.cpp#L95)
    behavior against E1. Error reporting and directory enumeration
    still use separate dispatch paths.
  - Compared 82 blocks with 5,248 single-step cases using local E1
    inputs, including 37 blocks beyond the recordings. Run
    `recorded_archive_paths` alone against the residual 7-3 profile
    for the 45 recorded blocks. Verified 14 complete path walks.
  - Strict 1-1 matched 209 RAM/GX pairs and 2,495 player samples
    without fallback. Twelve other courses matched all 204 pairs
    and 945 player samples against SDK-off from field 6000 to 7600.
    On 6-4, 7-3, 8-24 and 9-1 each, 1,494 more instructions used ARC.
- **2027-01-01, Codex, E1 emitter transforms and message lookup.**
  - Checked [NW4R emitter updates](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/nw4r/ef/ef_emitter.cpp#L1000)
    and [EGG message lookup](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/egg/util/eggMsgRes.cpp#L190)
    against E1. Read all three angles before updating registers.
    Own the decoded ID format in Rust and recheck the table pointer
    each iteration so changes across calls stay visible.
  - Run `recorded_emitter_and_message_tables` alone with the 8-24
    SDK-off profile. All 1,152 CPU comparisons passed. Twelve course
    runs matched 204 RAM/GX pairs and 945 player samples. The 18 blocks
    handled another 115,176 instructions across five courses. On 8-24
    interpreter use fell from 67,514 to 7,241 with the reduced table.
    Standard and four-player 1-1 matched all 209 strict pairs and
    2,495 player samples without fallback.
  - Of 369 remaining multi-instruction candidates in the eight extra
    profiles, 20 start at a C identifier in the E1 symbol list. Of
    those, 17 have matching source file leads in the Wii Sports
    NAND, IPC and FS libraries. Verify offsets and behavior on E1.
- **2027-01-01, Codex, E1 matrix copy and camera lookup.**
  - Checked the behavior of [PSMTXCopy](https://github.com/koopthekoopa/wii-ipl/blob/43469364f615e064c955a94bb6f642f844060017/libs/RVL_SDK/src/mtx/mtx.c#L65)
    and [GetCameraMtx](https://github.com/doldecomp/ogws/blob/e56d61f9d2ba2396af004d260735d7b736f21399/src/nw4r/g3d/g3d_camera.cpp#L313)
    against the E1 profiles. The Rust handlers preserve pair order
    under overlap and return to dispatch for stale camera updates.
  - Matched 768 CPU comparisons on 7-3. With the same reduced 1-1
    table, interpreter use there fell from 12,626,202 to 480,803
    instructions. Matched 204 RAM/GX pairs and 945 player samples
    across the twelve courses below. Both strict 1-1 runs matched
    all 209 pairs and 2,495 player samples with no interpreter use.
- **2027-01-01, Codex, E1 depth-of-field draw dispatch.**
  - Added 12 blocks in `0x802C3CB0..0x802C3D7C`. Reload flags and
    the pane after callbacks. Clear the pane before restoring registers
    even when the destinations overlap through mirrors.
  - On 2-3, 768 comparisons matched CPU steps. Live interpreter use
    fell from 123,793 to 8,951 instructions with the reduced 1-1 table.
    Both 1-1 routes retained all 209 strict checkpoint pairs.
  - Compared 1-2, 1-22, 2-3, 3-1, 3-20, 4-1, 5-2, 6-4, 7-3, 8-4,
    8-24 and 9-1 from fields 6000 to 7600. SDK-off and SDK-on matched
    all 204 RAM/GX pairs, 945 player samples, native counters, steps,
    draws and vertices. These runs allowed fallback. Of the 393 new
    multi-instruction SDK candidates, six matrix and camera blocks
    accounted for 12,145,399 of 12,275,928 instructions.
- **2027-01-01, Codex, E1 DVD waiting lists.**
  - Kept per-priority FIFO order across direct calls. Recheck the
    sentinel and successor after interrupts. Unknown chains, overlapping
    links and queues over 256 commands use the ordered RAM path.
    Unlink and clearing are separated by interrupt restoration.
  - Both profiles passed 19 disc tests with 448 CPU comparisons each
    on the queue path. All 1,578 affected library tests and 186 frontend
    tests passed including the Vulkan checks. Strict 1-1 retained all
    209 RAM/GX pairs and 2,495 player samples with zero interpreted
    instructions. 1-2, 2-3, 3-1 and 8-4 matched 68 SDK-off checkpoint
    pairs and 472 player samples with fallback enabled.
- **2027-01-01, Codex, E1 additional course SDK paths.**
  - Added 64 NW4R sequence command blocks, two mix frame variants
    after an FP exception, a scene flag and the nonempty run-queue
    case. Cursor updates precede byte reads even when mirrored.
    Interrupts and callbacks still return to dispatch.
  - Run the `course_command_blocks_match_cpu_steps` test alone with
    `NSMBW_TEST_DIRECT_PROFILE` pointing at each SDK-off course profile.
    Compared 64 cases per block on 1-2 and 3-1, 8,448 cases total.
    Both 1-1 profiles passed 795 SDK tests. All 1,575 library and
    186 frontend tests passed, including three opt-in Vulkan tests.
  - The new blocks handled 354 and 423 instructions respectively.
    Both routes matched all 34 RAM/GX pairs, 218 player samples and
    all native counters, steps and geometry against SDK-off runs.
    Strict standard and four-player 1-1 retained the same 209 pairs,
    2,495 player samples and zero interpreted instructions.
- **2027-01-01, Codex, E1 IPC request ring.**
  - Submission and interrupt delivery now share Rust counters, cursors
    and request slots for the lifetime of the direct session. Reconcile
    the header and head slot before use. Publish each store separately
    so aliased requests and credit fields keep their original order.
  - Tests cover wraparound, raw mirror writes and 512 comparisons with
    CPU steps per profile. Both profiles passed 792 direct SDK tests.
    The five affected library suites passed 1,572 tests including
    opt-in fixtures. Frontend passed 183 with three opt-in tests ignored.
    Both strict 1-1 routes matched all 209 RAM/GX checkpoint pairs
    and 2,495 player samples with zero interpreted instructions.
- **2027-01-01, Codex, direct host call returns.**
  - The host course switch at `0x800BB780` returned directly into
    `0x80001800`. The slice then tried to execute the argument record.
    The host-call loop now stops at that address after either a hook
    or a step. The public slice still calls its observer after each step.
  - The new regression reproduced the stop before the fix. All 89
    synthetic direct tests passed afterwards. In 1-2 and 3-1, SDK-on
    and SDK-off runs matched 34 RAM/GX checkpoint pairs, 218 player
    samples, retired instructions, native calls, draws and vertices.
    These checks allowed interpreter fallback, 363 and 21,114
    instructions respectively with the 4,787-entry 1-1 table.
- **2027-01-01, Codex, E1 physical OS handlers.**
  - Converted 25 physical blocks covering external interrupts, FP
    unavailable, decrementer, system calls and real-mode BAT setup.
    Stage all ten context writes before publishing the saved frame.
    Resolve the pointer at `0xD4` after those stores, including mirrors.
  - Both profiles passed 1,600 single-step comparisons each. Tests also
    cover partial frames, device addresses and the MSR override.
    Strict quick builds with only 4,787 generated variants matched the
    original 209 checkpoint pairs, 2,495 player samples and all per-field
    draw and vertex counts with zero interpreted instructions.
- **2027-01-01, Codex, E1 OS message queues.**
  - Session-local Rust FIFOs share the cooperative message queue's
    push and pop operations. Wakeups still occur in the next block.
    Aliases and register changes retain the ordered scalar path.
  - A private instrumented release counted 60,240 pushes and 107,772
    pops on standard 1-1 and 67,535 pushes and 122,242 pops on four-player.
    These cover every recorded transfer. There were 47,540 and 54,715
    imports respectively, including creation and guest changes.
  - All 209 RAM/GX pairs, 2,495 player samples and per-field draws and
    vertices matched in strict mode with all 16,630 entries present.
    Another build with zero direct entries matched the same routes,
    recording exactly 4,728 and 4,754 remaining variants with identical
    words and visit counts. 468 synthetic transfers matched CPU steps.
- **2027-01-01, Codex, native E1 SDK dispatch without generated entries.**
  - The decoder can bind live multi-instruction blocks directly. A
    same-length compiled variant still requires an exact word match.
    A native decline without a compiled match is a strict miss. In
    normal mode only the interpreted instructions enter the recording.
  - A private release with the 11,818 native matches removed from the
    tables passed standard and four-player 1-1 in strict mode. All 209
    RAM/GX checkpoint pairs, 2,495 player samples, per-field draws and
    vertices, and instruction counts matched. Zero instructions ran in
    the interpreter. The remaining 4,812 entries include single steps.
  - Both SDK profiles passed 783 tests each, all 1,561 library tests
    passed across CPU, memory, GX, OS and hardware, and 183 frontend tests
    passed without generated direct tables. The ignored CPU speed test
    reached an empty FP exception vector on both the old and new code.
- **2027-01-01, Codex, E1 AX voice clear (`0x801A26DC`).**
  - Shared the NW4R/EGG pending writes with AX. A valid redirected
    clear now stays native. An invalid range or device address still
    declines before changing registers or RAM.
  - Both profiles passed 783 SDK tests each. All 1,558 tests across
    CPU, memory, OS, hardware and GX passed, including seven opt-in tests.
    A local comparison covered all 17 byte overlaps in both RAM banks
    through physical, cached and uncached addresses. It matched 408 CPU
    cases and verified 204 declines without side effects.
  - Muted strict release replays matched all 98 standard and 111
    four-player checkpoint pairs, 2,495 player samples, per-field draws
    and vertices, and instruction totals. Neither replay interpreted
    instructions. The native block counts did not change. Other inputs
    and persistent records across calls remain open.
- **2027-01-01, Codex, E1 NW4R sound, layout and EGG.**
  - Added 2,619 checked multi-instruction blocks in
    `0x80263768..0x802D0000` (2,560 standard, 2,604 four-player).
    Both profiles now select a native handler for every recorded
    multi-instruction block in `0x80190000..0x802F0000`.
    Single steps are outside the selector. This only measures these
    two input recordings.
  - Rust owns callback dispatch, mix levels, saved scalar and paired
    floats, vertices and pending record edits for the duration of a
    block. Mirrored reads see earlier stores by physical byte offset.
    FIFO writes wait for the final input read. Signed pitch conversion
    uses the shifted fraction and the newly loaded loop count.
  - Both profiles passed 781 SDK tests each, including eight new tests.
    The new handlers matched 81,920 and 83,328 single-step comparisons
    and rejected 438,592 and 445,184 single-bit mutations respectively.
    A separate randomized check matched 138,989 executions and verified
    28,627 clean retries. Passed 25 CPU, 19 memory, 1,179 OS, 149 hardware
    and 184 GX tests, SDK formatting and documentation lint (473 files).
  - With 16,630 local variants, muted strict release replays matched
    98 standard and 111 four-player RAM and GX checkpoint pairs, player
    samples, instruction totals, nested calls and per-field draws and
    vertices. No skips or interpreted instructions. No installation.
  - The selector still needs the local E1 tables and live guest RAM.
    Other routes and persistent ownership of shared records remain open.
    Keep performance work out of scope.
- **2026-12-31, Antigravity, E1 NW4R Wave 4 (ut/font/stream, G3D, sound/AX voice & mix).**
  - Added 655 checked blocks (`654` standard / `655` four-player, including
    `[4P_ONLY]` `0x802627C0`) in 0x802275A0..0x80263768 across four new
    modules (`nw4r_ut`: 163 blocks covering filesystem/NAND work buffers,
    `nw4r::ut::List`/`LinkListImpl`, `IOStream`/`DvdFileStream`, `RomFont`/
    `ResFont`, `DirectPrint` and `Console`; `nw4r_g3d`: 164 blocks covering
    system lists, `FrSqrt`/`SinFIdx`/`CosFIdx`/`MTX34Zero`/`MTX44Identity`,
    TMem fast copy/zero, `G3DState`, `Camera`, `ScnObj`/`ScnGroup`/`ScnRoot`;
    `nw4r_snd_a`: 164 blocks covering player/channel sort, DSP GQR2..GQR7
    setup, FX routing and `AxManager` init/update/master-volume clamp;
    `nw4r_snd_b`: 164 blocks covering `AxManager` aux/mode updates and
    `AxVoice` position/ADPCM/12-channel mix/delta ramp).
  - Standard and four-player routes matched 41,856 / 41,920 CPU comparisons
    and rejected 120,896 / 120,992 single-bit changes under
    `NSMBW_TEST_DIRECT_PROFILE`. Standalone checks cover GQR3 quantization
    modes, GQR0 paired-single guards, FP-unavailable atomicity, IEEE NaN
    operand/FMA parity, `srawi` XER[CA] carry, mirror aliasing and
    retryable late pointer-redirect faults. Passed 773 SDK tests per route
    including 12 new tests, 25 CPU, 19 memory, 1,169 OS, 149 hardware and
    179 GX tests. SDK formatting, documentation lint (437 files) and
    whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 5,152,723 and 8,658,635 additional
    instructions (reaching 1,655,784,539 / 2,388,128,584 native, 89.4% /
    89.7% of executed instructions). Other routes are unverified. No
    installation.
  - Next: NW4R/EGG Waves 5–8 (`0x80263768..0x802D0000`, 2,619 union blocks
    remaining across 4 waves; dumps pre-generated in scratch).
- **2026-12-31, Antigravity, E1 Revolution SDK Wave 3 closure (EGG, MSL, C++ runtime).**
  - Added 657 checked blocks in 0x802D0AE0..0x802F0000 across five new
    modules (`sdk_egg_screen`: 151 blocks covering `EGG::Screen`,
    `EGG::StateGX`, and `EGG::ArcPlayer` setup; `sdk_egg_arc`: 155 blocks
    covering `EGG::ArcPlayer`, `EGG::SimpleAudioMgr`/`AudioFxMgr`,
    `EGG::ExpAudioMgrBase`/`AudioSystem`, and `EGG::Effect`/`ExEffectParam`;
    `sdk_msl_str`: 141 blocks covering `strlen`, `__va_arg`, C++ global/array
    construction, `__cvt_fp2unsigned`, `__shl2i`, buffered file I/O,
    `memchr`/`__memrchr`/`memcmp`, `parse_format`, and `long2str`;
    `sdk_msl_fmt`: 151 blocks covering `__pformatter`, `vsnprintf`/`snprintf`/
    `vsprintf`/`sprintf`/`vprintf`, string helpers, and console write;
    `sdk_msl_math`: 59 blocks covering `__ieee754_rem_pio2`, `__kernel_sin`/
    `__kernel_cos`, `sin`/`cos`/`tan`, and float conversions). Both routes
    use all 657 blocks, closing out 0x802D0000..0x802F0000 completely
    (0 remaining multi-instruction blocks across 0x80190000..0x80227000 and
    0x802D0000..0x802F0000 on both standard and four-player routes).
  - Both routes matched 42,048 CPU comparisons and rejected 113,504
    single-bit changes. Standalone checks cover FP-unavailable atomicity,
    paired-single `GQR0` quantization guards, IEEE single/double rounding
    and `FPSCR`/`CR` flags, `srawi`/`__shl2i` XER[CA] carry, mirror aliasing
    and retryable late faults. Passed 761 SDK tests per route including 18
    new tests, 25 CPU, 19 memory, 1,157 OS, 149 hardware and 179 GX tests.
    SDK formatting, documentation lint (412 files) and whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 17,724,008 and 15,619,749 additional
    instructions (reaching 1,650,631,816 / 2,379,469,949 native, 89.1% /
    89.3% of executed instructions). Other routes are unverified. No
    installation.
  - Remaining generated multi-instruction blocks are outside the closed
    Revolution SDK + IPC/IOS/ISFS + EGG/MSL/C++ bands (25 low/vector blocks,
    3,407 / 3,390 game DOL blocks in 0x8000..0x8019, 3,214 / 3,259 NW4R/EGG
    blocks in 0x80227..0x802D, and 38 / 55 REL blocks).
- **2026-12-31, Antigravity, E1 Revolution SDK Wave 2B closure (OS link/RTC, EXI, SI).**
  - Added 626 checked blocks in 0x801B1C30..0x801F0000 across four new
    modules (`sdk_os_link`: 148 blocks covering `OSLink`/`Link`, message
    queues, `RealMode`, memory protection, mutexes, reset/SRAM;
    `sdk_os_rtc`: 151 blocks covering `__OSReadROM`, SRAM/STM/VI dimming,
    thread init/ops/scheduling; `sdk_exi`: 155 blocks covering play record,
    CRC32, `EXIImm`/`EXIDma`/`EXISync`/`EXIProbe`/`EXISelect`; `sdk_si`:
    172 blocks covering `EXIDeselect`/`EXIInit`, SI interrupts/transfers/polling
    and `DBPrintf`). Both routes use all 626 blocks, closing out
    0x80190000..0x80227000 completely (0 remaining multi-instruction blocks
    across the entire Revolution OS/AI/AX/GX/VI/DVD/EXI/SI/PAD/WPAD/KPAD/BT/IPC/IOS/ISFS range).
  - Both routes matched 40,064 CPU comparisons and rejected 105,440
    single-bit changes. Standalone checks cover `RealMode` `rfi` masking,
    `divw`/`divwu` edge cases, EXI/SI/VI MMIO range validation and ordering,
    CR1/XER[CA] arithmetic, mirror aliasing and retryable late faults.
    Passed 743 SDK tests per route including 12 new tests, 25 CPU, 19
    memory, 1,139 OS, 149 hardware and 179 GX tests. SDK formatting,
    documentation lint (382 files) and whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 18,800,341 and 22,162,942 instructions.
    Other routes are unverified. No installation.
  - Next: Wave 3 (`0x802D0AE0..0x802F0000`, 657 blocks across EGG, MSL
    strings/printf/math and C++ runtime).
- **2026-12-31, Antigravity, E1 Revolution SDK Wave 2A (sound, AI/OS init, OS core, OS IRQ/REL).**
  - Added 604 checked blocks in 0x80190F00..0x801B1C30 across four new
    modules (`sdk_snd`: 153 blocks; `sdk_ai_os`: 155 blocks; `sdk_os_core`:
    154 blocks; `sdk_os_irq`: 142 blocks including `__OSDispatchInterrupt`,
    `ExternalInterruptHandler`, `Relocate`, `LCLoadBlocks`/`LCStoreBlocks`,
    audio PLL/DSP reset MMIO, and PPC SPR/MSR helpers). Both routes use all
    604 blocks.
  - Both routes matched 38,656 CPU comparisons and rejected 95,104
    single-bit changes. Standalone checks cover FP availability, `mtdec`
    cycle sampling, `MSR_FP_FORCE` masking, locked-cache DMA bounds,
    MMIO validation/ordering, CR1/XER preservation, mirror aliasing and
    retryable late faults. Passed 731 SDK tests per route including 13 new
    tests, 25 CPU, 19 memory, 1,127 OS, 149 hardware and 179 GX tests.
    SDK formatting, documentation lint (357 files) and whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 78,797,436 and 109,771,352 instructions.
    Other routes are unverified. No installation.
  - Next: Wave 2B (`0x801B1C30..0x801F0000`, 626 blocks across OS link/reset,
    RTC/SRAM, EXI and SI) and Wave 3 (`0x802D0000..0x802F0000`, 657 blocks).
- **2026-12-31, Antigravity, E1 IOS ioctl/heap/ISFS closure.**
  - Added 186 checked blocks in 0x80225010..0x80227000 across three new
    modules (`ios_ioctl`: 63 blocks covering `IOS_Read`, `IOS_Ioctl*`,
    `IOS_Ioctlv*`; `ios_heap`: 66 blocks covering `iosCreateHeap`,
    `__iosAlloc`, `iosFree`; `ios_isfs`: 57 blocks covering `IPCiProf*`,
    `ISFS_OpenLib`, `_isfsFuncCb`, `ISFS_ReadDir`). Both routes use all
    186 blocks, closing out 0x801F0000..0x80227000 completely (0 remaining
    multi-instruction blocks across WPAD, KPAD, BT, BTE, IPC, IOS and ISFS).
  - Both routes matched 11,904 CPU comparisons and rejected 30,752
    single-bit changes. Standalone checks cover mirror-aliased pointer
    reloads, interleaved heap tag/head/list stores, CR1 + XER[SO]
    preservation and retryable late faults. Passed 718 SDK tests per
    route including ten new tests, 25 CPU, 19 memory, 1,114 OS, 149
    hardware and 179 GX tests. SDK formatting, documentation lint
    (330 files) and whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 5,135,326 and 12,440,228 instructions.
    Other routes are unverified. No installation.
  - Next: remaining Revolution SDK blocks in 0x80190000..0x801F0000
    (1,230 blocks) and MetroTRK/MSL/C++/EGG blocks in
    0x802D0000..0x802F0000 (657 blocks).
- **2026-12-31, Codex + Antigravity, E1 IOS requests.**
  - Added 148 checked blocks in 0x802202D0..0x80225010 (20 SDP service
    class list and registration blocks, 128 IPC initialization, reply,
    interrupt and IOS open/close/read request blocks). Both standard
    and four-player routes use all 148 and retain ten generated single
    steps. Rust records hold IPC arena bounds and ring state while
    shared request rings, callback pointers and hardware registers
    remain on guest RAM and the existing MMIO bus.
  - Both routes matched 9,472 CPU comparisons and rejected 23,136
    single-bit changes. Standalone checks cover MMIO register index
    bounds, interrupt credit validation before acknowledgement,
    overlapping request pointers after callback stores, ring credit
    sampling order and retryable late faults. Passed 708 SDK tests per
    route including eight new tests, 25 CPU, 19 memory, 1,104 OS, two
    optional OS, 149 hardware, 179 GX and five optional GX tests
    (2,907 test executions). SDK formatting, documentation lint
    (319 files) and whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 11,575,471 and 27,525,931 instructions.
    Other routes are unverified. No installation.
  - Next check 144 recorded multi-instruction blocks in
    0x80225010..0x80226490 (IOS reads, ioctl/ioctlv requests, IOS heap
    management and IPC profiling). Each route has 308 remaining
    multi-instruction addresses mapped to src/runtime/bt.rs and 966 to
    src/runtime/os.rs (8,757 standard and 8,802 four-player total across
    all remaining files).
- **2026-12-31, Codex, E1 Bluetooth services.**
  - Added 159 checked blocks in 0x80216AAC..0x802202D0. The standard
    route uses 149 and four-player uses all 159. Both retain two
    generated single steps. Rust records hold signaling headers,
    discovery space and attributes. Shared service tables, packets and
    callback addresses stay in guest RAM.
  - Standard and four-player matched 9,536 and 10,176 CPU comparisons
    and rejected 27,520 and 28,384 single-bit changes. Standalone checks
    cover stack saves, overlapping attributes, UUID pairs and late faults.
    Passed 700 SDK tests per route including seven new tests, 25 CPU,
    19 memory, 1,096 OS, two optional OS, 149 hardware, 179 GX and
    five optional GX tests. SDK formatting, documentation lint (313 files)
    and whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 5,400 and 33,850 instructions.
    Other routes are unverified. No installation.
  - Next check 20 SDP and 128 IPC and IOS blocks in
    0x802202D0..0x80225010. The routes share all 148. Each has
    456 remaining multi-instruction addresses mapped to src/runtime/bt.rs
    (including IOS, filesystem and utility routines) and 966 to src/runtime/os.rs.
- **2026-12-31, Codex, E1 L2CAP packets.**
  - Added 141 checked blocks in 0x80214F04..0x80216AAC. The standard
    route uses 132 and four-player uses all 141. Both retain seven
    generated single steps. Rust records hold window thresholds,
    completions, ACL and channel headers, commands and configuration.
    Shared queues and link tables stay in guest RAM.
  - Standard and four-player matched 8,448 and 9,024 CPU comparisons
    and rejected 22,272 and 23,296 single-bit changes. Standalone checks
    cover aliases, window carry, free links and late faults. Passed
    693 SDK tests including seven new tests, 25 CPU, 19 memory,
    1,089 OS, two optional OS, 149 hardware, 179 GX and five optional
    GX tests. SDK formatting, documentation lint (307 files) and
    whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 4,127,323 and 16,225,848 instructions.
    Other routes are unverified. No installation.
  - Next check 159 L2CAP, RFCOMM and service discovery blocks in
    0x80216AAC..0x802202D0. The routes share 149. Remaining recorded
    multi-instruction addresses include 605 standard and 615 four-player
    in src/runtime/bt.rs and 966 in src/runtime/os.rs on each route.
- **2026-12-31, Codex, E1 L2CAP channels and links.**
  - Added 158 checked blocks in 0x80212674..0x80214F04. The standard
    and four-player routes both use all 158 and retain 21 generated
    single steps. Rust records hold pairs of callbacks, channel events
    and frame updates. Shared service tables and queues stay in guest RAM.
  - Each route matched 10,112 CPU comparisons and rejected 25,312
    single-bit changes. Standalone checks cover overlapping callbacks,
    a redirected handle read, an invalid second handle and late faults.
    Passed 686 SDK tests including seven new tests, 25 CPU, 19 memory,
    1,082 OS, two optional OS, 149 hardware, 179 GX and five optional
    GX tests. SDK formatting, documentation lint (302 files) and
    whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 1,602,391 and 6,297,742 instructions.
    Other routes are unverified. No installation.
  - Next check 141 L2CAP packet scheduling, receive and command blocks
    in 0x80214F04..0x80216AAC. The routes share 132. Remaining recorded
    multi-instruction addresses include 737 standard and 756 four-player
    in src/runtime/bt.rs and 966 in src/runtime/os.rs on each route.
    The file map alone does not identify every SDK dependency.
- **2026-12-31, Codex, E1 HID configuration and reports.**
  - Added 101 checked blocks in 0x80211000..0x80212674. The standard
    route uses 65 and four-player uses all 101. Both retain one generated
    single step. Rust records hold configuration responses and report
    headers. Shared device slots, packets and callback tables stay in RAM.
  - Standard and four-player matched 4,160 and 6,464 CPU comparisons
    and rejected 10,976 and 15,584 single-bit changes. Standalone checks
    cover callback aliases, halfword offset wraparound and late faults.
    Passed 679 SDK tests including five new tests, 25 CPU, 19 memory,
    1,075 OS, two optional OS, 149 hardware, 179 GX and five optional
    GX tests. SDK formatting, documentation lint (296 files) and
    whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 2,548,660 and 12,938,614 instructions.
    Other routes are unverified. No installation.
  - Next check 158 L2CAP blocks in 0x80212674..0x80214F04.
    Both routes use all 158. Remaining recorded multi-instruction
    addresses include 842 standard and 861 four-player in src/runtime/bt.rs
    and 966 in src/runtime/os.rs on each route.
- **2026-12-31, Codex, E1 controller commands and HID channels.**
  - Added 165 checked blocks in 0x8020CFE8..0x80211000. The standard
    route uses 151 and four-player uses all 165. Both retain four
    generated single steps. Rust records hold command headers, device
    defaults, slot publication and connection parameters. Shared buffers
    and callbacks stay in guest RAM.
  - Standard and four-player matched 9,664 and 10,560 CPU comparisons
    and rejected 36,128 and 39,136 single-bit changes. Standalone
    checks cover mirrored addresses, publication order and late faults.
    Passed 674 SDK tests including seven new tests, 25 CPU, 19 memory,
    1,070 OS, two optional OS, 149 hardware, 179 GX and five optional
    GX tests. SDK formatting, documentation lint (292 files) and
    whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 251,000 and 332,103 instructions.
    Other routes are unverified. No installation.
  - Next check 101 HID configuration and data blocks in
    0x80211000..0x80212674. The routes share 65. Remaining recorded
    multi-instruction addresses include 907 standard and 962 four-player
    in src/runtime/bt.rs and 966 in src/runtime/os.rs on each route.
- **2026-12-31, Codex, E1 controller event and command queues.**
  - Added 144 checked blocks for HCI events, command queues, status
    and completion replies, controller initialization and GAP callbacks.
    Both recordings retain 49 generated single steps in
    0x8020A6C0..0x8020CFE8. Rust records hold packet header fields,
    mode changes and command copy offsets. Shared packets and callback
    tables remain in guest RAM.
  - Each route matched 9,216 CPU comparisons and rejected 21,952
    single-bit changes. Four standalone tests check saved packet offsets,
    credit ordering, overlapping addresses and late faults. Passed 667
    SDK tests including eight new tests, 25 CPU, 19 memory, 1,063 OS,
    two optional OS, 149 hardware, 179 GX and five optional GX tests.
    SDK formatting, documentation lint (286 files) and whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 4,386,524 and 5,016,035 instructions.
    Other routes are unverified. No installation.
  - Next check 165 controller command builder and HID blocks in
    0x8020CFE8..0x80211000. The routes share 151. Remaining recorded
    multi-instruction addresses include 1,058 standard and 1,127
    four-player in src/runtime/bt.rs and 966 in src/runtime/os.rs
    on each route. These counts do not cover unrecorded paths.
- **2026-12-31, Codex, E1 Bluetooth access and connection events.**
  - Added 164 checked blocks for service searches, access requests,
    device procedures, connection results, remote names and clock offsets.
    Standard uses 160 and four-player uses 164. Both retain five
    generated single steps in 0x80208000..0x8020A6C0. Rust records hold
    callback arguments, service flags and device field addresses.
    The service and device tables remain shared in guest RAM.
  - Matched 10,240 and 10,496 CPU comparisons and rejected 20,736
    and 21,184 single-bit changes. Four standalone tests check CR1,
    service aliases, callback lifetime and late faults. Passed 659
    SDK tests including seven new tests, 25 CPU, 19 memory, 1,055 OS,
    two optional OS, 149 hardware, 179 GX and five optional GX tests.
    SDK formatting, documentation lint (280 files) and whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 1,025 and 3,815 instructions.
    Other routes are unverified. No installation.
  - Next check 144 controller command, event and initialization
    blocks in 0x8020A6C0..0x8020CFE8 on both routes.
- **2026-12-31, Codex, E1 remote names, power and registration.**
  - Added 143 checked blocks for remote name requests, power ranges,
    mode changes, synchronous links, callbacks and service registration.
    Standard uses 139 and four-player uses 143. Both recordings retain
    six generated single steps in 0x80205088..0x80208000. Rust records
    hold pending names, range pairs, command fields and service identity.
    Shared buffers and service tables remain in guest RAM.
  - Matched 8,896 and 9,152 CPU comparisons and rejected 23,584 and
    24,000 single-bit changes. Four standalone tests check overlapping
    pairs, copy boundaries, callback order and late faults. Passed 652
    SDK tests including seven new tests, 25 CPU, 19 memory, 1,048 OS,
    two optional OS, 149 hardware, 179 GX and five optional GX tests.
    SDK formatting, documentation lint (274 files) and whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 2,831 and 4,184 instructions.
    Other routes are unverified. No installation.
  - Next check 164 connection, service access and completion blocks
    in 0x80208000..0x8020A6C0. The routes share 160. Remaining
    multi-instruction addresses include 1,362 standard and 1,435
    four-player in src/runtime/bt.rs and 966 in src/runtime/os.rs on
    each route. These counts describe only the recorded paths.
- **2026-12-31, Codex, E1 controller configuration and discovery.**
  - Added 107 checked blocks for feature replies, settings, vendor
    commands and events plus 92 for discovery and scan modes. Both
    recordings retain eight generated single steps in
    0x80203000..0x80205088. Rust holds feature results, page timeout,
    command headers, entry cursors, service fields and scan windows.
    The inquiry table and callback payloads stay in guest RAM.
  - Each route matched 12,736 CPU comparisons and rejected 32,256
    single-bit changes. Six standalone tests cover timeout carry,
    overlap, callback ownership, live bytes, padding and late faults.
    Passed 645 SDK tests including ten new tests, 25 CPU, 19 memory,
    1,041 OS, two optional OS, 149 hardware, 179 GX and five optional
    GX tests. SDK formatting, documentation lint (267 files) and
    whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 1,244,620 and 1,391,233 instructions.
    Other routes are unverified. No installation.
  - Next check 143 remote name, power, connection and service blocks
    in 0x80205088..0x80208000. Both routes share 139 of these.
- **2026-12-31, Codex, E1 Bluetooth controller initialization.**
  - Added 84 checked blocks for device allocation, controller reset,
    timers, channel selection, buffer size and version replies. Both
    routes retain 12 generated single steps in 0x80201514..0x80203000.
    Rust records hold device identity, reset phase and reply fields.
    The shared database and callback buffers remain in guest RAM.
  - Each route matched 5,376 CPU comparisons and rejected 14,912
    single-bit changes. Four standalone tests check overlapping records,
    size and count reads, version padding and late faults. Passed 635
    SDK tests including seven new tests, 25 CPU, 19 memory, 1,031 OS,
    two optional OS, 149 hardware, 179 GX and five optional GX tests.
    SDK formatting, documentation lint (258 files) and whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 3,145,940 instructions on each route.
    Other routes are unverified. No installation.
  - Next check 107 local feature, device configuration and controller
    event blocks in 0x80203000..0x80204008 on both routes.
    The residual multi-instruction profiles still map 1,700 standard
    and 1,777 four-player addresses to src/runtime/bt.rs and 966 on
    each route to src/runtime/os.rs. These counts describe the two
    recordings only. They do not measure completion of either task.
- **2026-12-31, Codex, E1 HID requests and ACL links.**
  - Added 159 checked blocks for HID host requests, event routing,
    device lookup, ACL link setup, policy and feature notifications.
    Both routes use 147 and four-player adds 12. Only 13 single
    steps remain generated on each route in 0x801FF5A0..0x80201514.
    Rust records hold request fields, transitions, device settings,
    handles and packet types. Shared slots remain in guest RAM.
  - Matched 9,408 and 10,176 CPU comparisons and rejected 22,912 and
    24,096 single-bit changes. Four standalone tests cover state
    aliasing, overlapping feature bytes, byte order and late faults.
    Passed 628 SDK tests including seven new tests, 25 CPU, 19 memory,
    1,024 OS, two optional OS, 149 hardware, 179 GX and five optional
    GX tests. SDK formatting, documentation lint (253 files) and
    whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 9,515,983 and 13,906,989 instructions.
    Other routes are unverified. No installation.
  - Next check 84 controller database, reset and response blocks in
    0x80201514..0x80203000 on both routes.
- **2026-12-31, Codex, E1 Bluetooth devices and HID host.**
  - Added 134 checked blocks for device manager callbacks, link
    searches, HID slots, device opening, input and output reports.
    The standard route uses 130 and four-player uses all 134. Only
    12 generated single steps remain on each route in
    0x801FAE00..0x801FF5A0. Rust records hold lookup entries, slot
    fields, device state and report arguments for each operation.
    Shared tables and asynchronous buffers remain in guest RAM.
  - Matched 8,320 and 8,576 CPU comparisons and rejected 24,896 and
    25,440 single-bit changes respectively. Four standalone tests cover
    all 16 slots, saved pointers, late faults and overlapping stores.
    Passed 621 SDK tests including eight new tests, 25 CPU, 19 memory,
    1,017 OS, two optional OS, 149 hardware, 179 GX and five optional GX
    tests. SDK formatting, documentation lint (245 files) and
    whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 8,551,396 and 13,926,375 instructions.
    Other routes are unverified. No installation.
  - Next check 159 HID host and ACL blocks in 0x801FF5A0..0x80201514.
    The two routes share 147 and four-player adds 12. Other SDK
    routines and shared records remain outside these checks.
- **2026-12-31, Codex, E1 USB host and Bluetooth events.**
  - Added 131 USB and 110 Bluetooth blocks on both routes. Only 13 and
    23 generated single steps remain respectively in the ranges
    0x801F8BC0..0x801F9E10 and 0x801F9E10..0x801FAE00. Rust records
    hold packet offsets, request arguments, device IDs, event fields,
    ticks and timer settings. Transfer storage and callback tables
    remain in guest RAM across asynchronous calls.
  - Each recording matched 15,424 CPU comparisons and rejected 37,600
    single-bit changes. A callback resume address was four bytes late
    in the first pass. Fixed the handler and reran the same tests.
    Eight standalone tests cover all payload alignments, counters,
    deadlines, mirrored stores, event routing and late faults.
    Passed 613 SDK tests including 18 new tests, 25 CPU, 19 memory,
    1,009 OS, two optional OS, 149 hardware, 179 GX and five optional GX
    tests. SDK formatting, documentation lint (238 files) and
    whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 28,293,849 and 43,989,042 instructions.
    Other routes are unverified. No installation.
  - Next check 134 more device manager and HID host blocks in
    0x801FC398..0x801FF5A0. Four are specific to four-player.
- **2026-12-31, Codex, E1 GKI pools, queues and timers.**
  - Added 116 checked blocks shared by both routes. In
    0x801F6AC0..0x801F8BC0 only 20 generated single steps remain on
    each route. Rust records hold arena ranges, pool descriptors, free
    block headers, queue updates and relative deadlines during each
    operation. Shared storage and list ownership remain in guest RAM.
  - Each recording matched 7,424 CPU comparisons and rejected 29,600
    single-bit changes. Four standalone tests check late faults,
    block ownership, relative deadlines and aligned stride rollover.
    Passed 595 SDK tests including ten new ones, 25 CPU, 19 memory,
    991 OS, two optional OS, 149 hardware, 179 GX and five optional GX
    tests. SDK formatting, documentation lint (227 files) and
    whitespace passed.
  - Muted strict E1 release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 2,841,179 and 3,337,620 instructions.
    Other routes are unverified. No installation.
  - Next check the 131 USB transport and callback blocks common to
    both recordings in 0x801F8BC0..0x801F9E10. The wider inventory
    still includes generated Bluetooth and OS routines. Recording
    coverage alone cannot establish full SDK or memory independence.
- **2026-12-31, Codex, E1 wireless events.**
  - Added 177 WUD blocks for command framing, device registration,
    list moves, stack callbacks and HID events. The standard route
    reaches 172 and four-player reaches all 177. Only 40 generated
    single steps remain on each route in 0x801F4030..0x801F6AC0.
    Rust holds command headers, registration fields, links, addresses,
    completion and queue reports per operation. The shared lists,
    handle tables and callbacks still use guest RAM.
  - Matched 11,008 and 11,328 CPU comparisons and rejected 27,264 and
    28,320 single-bit changes. Four standalone tests cover late faults,
    a middle node promotion, count rollover and overlapping byte copies.
    Passed 585 SDK tests including nine new ones, 25 CPU, 19 memory,
    981 OS, two optional OS, 149 hardware, 179 GX and five optional GX
    tests. SDK formatting, documentation lint (220 files) and
    whitespace passed.
  - Both muted strict E1 release replays with 16,630 local variants
    matched 98 and 111 RAM and GX checkpoint pairs, 423 and 2,072
    player samples, steps, nested calls, disabled bodies, draws and
    vertices per field. No skips or interpreted instructions. Native
    helpers took over 10,770,313 and 18,345,575 instructions.
    No installation. Other routes remain unverified.
  - Next check 116 recorded GKI blocks in 0x801F6AC0..0x801F8BC0
    for pool, queue and timer records. Both routes share these blocks.
- **2026-12-31, Codex, E1 wireless device setup.**
  - Added 170 checked WUD blocks for stack discovery, device import,
    allocation, handle clearing, slot lists, alarms and callbacks.
    Both routes use all 170. Only 40 generated single steps remain in
    0x801EFF00..0x801F4030 on each route. Rust owns device fields,
    table and pool cursors, allocator hooks, request parameters and
    completion counts for each operation. Shared tables and callback
    targets still live in guest RAM.
  - Each recording passed 10,880 comparisons against CPU steps and
    rejected 31,104 single-bit changes. Four standalone tests cover
    fault retries, a mirrored request, partial slot resumption and both
    complete linked lists. Passed 25 CPU, 19 memory, 149 hardware,
    972 OS, two optional OS, 179 GX and five optional GX tests. The
    576 SDK tests include ten new tests. SDK formatting, documentation
    lint (214 files) and whitespace passed.
  - Muted strict release replays with 16,630 local variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native helpers took over 5,128 and 5,133 instructions respectively.
    Other routes are unverified. No installation.
  - Next check 0x801F4030..0x801F6AC0 for registration, device lookup,
    list moves, stack callbacks, handle counts and HID events. Of 177
    multi-instruction blocks, 172 occur in both recordings and five
    only in four-player. Other SDK families and shared records remain.
- **2026-12-31, Codex, E1 WPAD and KPAD reads.**
  - Added 134 checked controller blocks. The standard recording uses
    111 and four-player uses all 134. Only 112 and 113 generated single
    steps remain in 0x801DDF00..0x801EFF00. Rust records hold report
    buffers, command words, queue slots, acknowledgements, acceleration
    axes and read arguments per operation. Shared controller state and
    output buffers remain in guest RAM. Other routes are unverified.
  - Compared 7,104 standard and 8,576 four-player cases with CPU steps,
    rejecting 25,024 and 28,864 single-bit changes. Eighteen standalone
    tests cover mirrored writes, stale command bytes, index rollover,
    sample selection, report checksum and fault retries. Passed 25 CPU,
    19 memory, 149 hardware, 962 OS, two optional OS, 179 GX and five
    optional GX tests. The 566 SDK tests include 26 new tests. SDK
    formatting, documentation lint (208 files) and whitespace passed.
  - Both muted strict E1 release replays with 16,630 local variants
    matched 98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native handlers took over 7,545,679 and 14,470,614 instructions
    respectively. No installation.
  - Next check 170 multi-instruction blocks in 19 routines in
    0x801EFF00..0x801F4030. Both routes share those allocation, wireless
    device setup, status and callback paths. Other SDK families and
    shared memory records still need work.
- **2026-12-31, Codex, E1 math, ESP and CX.**
  - Added 19 matrix and vector blocks, 31 service request blocks and
    23 streaming header, size and return blocks. The original 28 LZ
    token handlers have separate tests. Both profiles retain no generated
    blocks in 0x801C04D0..0x801C19F0 or 0x801D6880..0x801D8200 and only
    one single step in 0x801D6230..0x801D6880. Local Rust records hold
    vectors, rows, projection constants, titles, descriptors and stream
    cursors. Shared buffers, service calls and the stack stay visible to
    guest code. Other inputs and architectures are unverified.
  - Each recording passed 4,672 CPU comparisons and 16,032 single-bit
    mutation checks. Comparisons caught NaN sign differences in projection,
    normalization and matrix multiplication. Keep the first NaN payload
    and negate after the fused subtraction. Sixteen standalone tests
    cover rounding, mirrored overlaps, invalid outputs and state changes.
    Passed 25 CPU, 19 memory, 149 hardware, 936 OS, two optional OS,
    179 GX and five optional GX tests. The 540 SDK tests include 30 new
    tests. SDK formatting, documentation lint (198 files) and whitespace
    passed.
  - Muted strict E1 release with 16,630 local variants matched 98 standard
    and 111 four-player RAM and GX checkpoint pairs, 423 and 2,072 player
    samples, steps, nested calls, disabled bodies, draws and vertices per
    field. No skips or interpreted instructions. Each replay moved 44,284
    instructions from generated code to native handlers. No installation.
  - Next check 0x801DDF00..0x801EFF00. Of 134 remaining controller
    blocks, 111 appear on both routes and 23 only on four-player. All
    four-player additions are before 0x801E4C50. Other SDK families and
    shared memory records still need work.
- **2026-12-31, Codex, E1 VI timing and encoder transfers.**
  - Converted 92 wait and I2C blocks and 58 encoder setup blocks.
    Both recordings now retain only 33 generated single steps in
    0x801BBBD0..0x801C04D0. The dispatcher reserves those for compiled
    execution. Rust owns tick pairs, transfer arguments, request bytes,
    signalling fields and gamma coefficients within each operation.
    Callers still see shared buffers and flags in guest RAM. Other
    inputs and hardware are unverified.
  - Each profile passed 9,600 CPU comparisons and 30,848 single-bit
    mutation checks. Twelve standalone tests cover rollover, signed
    thresholds, GPIO order, aliasing and faults before writes. Passed
    25 CPU, 19 memory, 149 hardware, 906 OS, two optional OS, 179 GX
    and five optional GX tests. The 510 SDK tests include 18 new tests.
    SDK formatting, documentation lint (192 files) and whitespace passed.
  - Both muted strict E1 release replays with 16,630 local variants
    matched 98 standard and 111 four-player RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    The new handlers replaced 509,459 generated instructions per route.
    No installation.
  - Both recordings retain 19 multi-instruction matrix and vector
    blocks in 0x801C04D0..0x801C19F0, 31 ESP and 23 CX blocks in
    0x801D6230..0x801D8200. The controller range 0x801DDF00..0x801EFF00
    has 111 standard and 134 four-player blocks. Other SDK families
    remain open. Keep the existing 28 LZ selectors independently tested.
- **2026-12-31, Codex, E1 VI framebuffer and configuration.**
  - Converted 86 recorded blocks for retrace waits, framebuffer addresses,
    display configuration, flush and status. Both profiles retain only two
    single steps in 0x801BCCF0..0x801BE0B0. Pending and shadow masks
    share a Rust layout with distinct types. Rust owns framebuffer,
    display, burst and timing records during individual operations.
    Shared tables remain visible in guest RAM. Other paths are unverified.
  - Each recording passed 5,504 CPU comparisons and 26,176 single-bit
    patch checks. Ten standalone tests cover aliases, masks, negative
    trim, hardware reads and faults. A comparison caught a sign mask
    left in r10 instead of the full negative line count. Passed 25 CPU,
    19 memory, 149 hardware, 888 OS, two optional OS, 179 GX and five
    optional GX tests. The 492 SDK tests include 17 new tests. SDK
    formatting, documentation lint (187 files) and whitespace passed.
  - Muted strict E1 release with 16,630 local variants matched 98 standard
    and 111 four-player RAM and GX checkpoint pairs, 423 and 2,072 player
    samples, steps, nested calls, disabled bodies, draws and vertices per
    field. No skips or interpreted instructions. The new handlers replaced
    1,879,906 and 2,132,948 generated instructions. No installation.
  - Both profiles retain 150 multi-instruction blocks in nine routines
    in 0x801BE0B0..0x801C04D0. Next check 92 blocks before 0x801BEDA0
    covering the wait helper (5), address transmission (33) and data
    transmission (54). Keep the 48 direct call boundaries, including
    the time samples. The final 58 blocks configure the video encoder.
    Other SDK families remain open.
- **2026-12-31, Codex, E1 VI retrace and initialization.**
  - Converted 86 retrace and callback blocks plus 44 timing and startup
    blocks. Both profiles now retain only 12 single steps in
    0x801BBBD0..0x801BCCF0. Rust owns the pending masks, scan-out values,
    timeout counters, timing fields, filter pairs and signed trim values
    during individual operations. Shared tables, callbacks and the
    interrupted context remain visible in RAM. Other paths are unverified.
  - Each recording passed 8,320 CPU comparisons and 26,656 single-bit
    patch checks. Ten standalone tests cover interrupt order, frame
    rollover, aliasing, mask boundaries, timing waits and late faults.
    Passed 25 CPU, 19 memory, 149 hardware, 871 OS, two optional OS,
    179 GX and five optional GX tests. The 475 SDK tests include 19 new
    tests. SDK formatting, documentation lint (180 files) and whitespace
    passed.
  - Muted strict E1 release with 16,630 local variants matched 98 standard
    and 111 four-player RAM and GX checkpoint pairs, 423 and 2,072 player
    samples, steps, nested calls, disabled bodies, draws and vertices per
    field. No skips or interpreted instructions. The new handlers replaced
    3,439,113 and 3,900,154 generated instructions. No installation.
  - Both profiles retain 236 multi-instruction blocks in 20 routines in
    0x801BCCF0..0x801C04D0. Next check the 86 blocks before 0x801BE0B0
    covering retrace waits, framebuffer registers, configuration, flush
    and status. Other SDK families remain open.
- **2026-12-31, Codex, E1 GX transforms and lists.**
  - Converted the 96 remaining recorded multi-instruction blocks in
    0x801C19F0..0x801CA650 across 21 routines. Both profiles still have
    56 single steps in this range. The dispatcher binds native handlers
    only to multi-instruction blocks. Other routes remain unverified.
    Rust owns the list buffer description, saved lanes, sphere vertices,
    matrix pairs and viewport fields during individual operations.
    Shared state and guest-visible stack slots remain in RAM.
  - Each recording passed 6,144 CPU comparisons and 25,728 single-bit
    patch checks. Nine standalone tests cover aliases, faults, paired
    writes, quantized fallback, viewport continuation, register saves
    and counter reset. Passed 25 CPU, 19 memory, 149 hardware, 852 OS,
    two optional OS, 179 GX and five optional GX tests. The 456 SDK
    tests include 15 new tests. SDK formatting, documentation lint
    (171 files) and whitespace passed.
  - Muted strict E1 release with 16,630 local variants matched 98 standard
    and 111 four-player RAM and GX checkpoint pairs, 423 and 2,072 player
    samples, steps, nested calls, disabled bodies, draws and vertices per
    field. No skips or interpreted instructions. The new handlers replaced
    17,002 generated instructions on each route. No installation.
  - Both profiles have 366 generated multi-instruction blocks across 26
    routines in 0x801BBBD0..0x801C04D0. Next check the 86 retrace and
    pre-retrace callback blocks before 0x801BC430, including the pending
    register masks and the scan-out shadow. Other SDK families remain open.
- **2026-12-31, Codex, E1 GX texture blending, fog and pixels.**
  - Converted 83 blocks in 29 routines. Neither recording has generated
    entries left in 0x801C81F0..0x801C90A0. Rust owns the stage, color
    pair, routing fields, fog frame and pixel word during each operation.
    Shared registers and tables remain in guest memory. Other paths are
    unverified.
  - Each recording passed 5,312 CPU comparisons and 24,320 single-bit
    patch checks. The comparison caught a missing FPSCR update before
    a fog branch. Seven standalone tests cover aliases, repeated writes,
    frame saves, unavailable floating point and invalid addresses.
    Passed 25 CPU, 19 memory, 149 hardware, 837 OS, two optional OS,
    179 GX and five optional GX tests. The 441 SDK tests include 12 new
    tests. SDK formatting, documentation lint (163 files) and whitespace
    passed.
  - Muted strict E1 release with 16,630 local variants matched 98 standard
    and 111 four-player RAM and GX checkpoint pairs, 423 and 2,072 player
    samples, steps, nested calls, disabled bodies, draws and vertices per
    field. No skips or interpreted instructions. The new handlers replaced
    8,713 generated instructions on each route. No installation.
  - In 0x801C19F0..0x801CA650 both profiles retain 96 multi-instruction
    blocks and 56 single steps. Next check 85 blocks across 19 routines
    starting at 0x801C90A0 (display lists, matrices and related settings)
    and the 11 earlier blocks in the texture region callback and revision
    initialization. Other SDK families remain open.
- **2026-12-31, Codex, E1 GX textures.**
  - Converted 81 recorded multi-instruction blocks across 21 routines.
    Each profile retains three single-instruction entries in
    0x801C6D90..0x801C81F0. Rust owns the image, cache bank, register
    IDs, coordinate dimensions and matrix values for each block. Shared
    state remains in guest RAM. Both recordings retain 168 generated
    multi-instruction blocks in 48 GX routines in 0x801C1DB0..0x801CA650.
    Other paths remain unverified.
  - Per recording, 5,184 comparisons against CPU steps covered both
    floating-point lanes, memory, flags and ordered device writes.
    Rejected 22,176 single-bit changes. Nine standalone tests cover
    split command writes, aliases, bad addresses and matrix rounding.
    Passed 25 CPU, 19 memory, 149 hardware, 825 OS, two optional OS,
    179 GX and five optional GX tests. The 429 SDK tests include 16 new
    tests. SDK formatting, documentation lint (156 files) and whitespace
    passed.
  - Muted strict E1 release with 16,630 local variants matched 98 standard
    and 111 four-player RAM and GX checkpoint pairs, 423 and 2,072 player
    samples, steps, nested calls, disabled bodies, draws and vertices per
    field. No skips or interpreted instructions. These handlers replaced
    10,383 generated instructions on each route. No installation.
  - Next check 83 blocks in 29 routines in 0x801C81F0..0x801C90A0
    covering texture blending, fog and pixel state.
- **2026-12-31, Codex, E1 GX display and lighting.**
  - Converted 91 recorded multi-instruction blocks across 25 routines.
    Each profile retains five single-instruction entries in
    0x801C5920..0x801C6D90. Rust owns the copy, filter, vector, channel
    and tile values within each block. The render state and scale
    frame remain in guest RAM. Both recordings have 249 generated
    multi-instruction blocks in 69 GX routines in 0x801C1DB0..0x801CA650.
    Other paths remain unverified.
  - Per recording, 5,824 comparisons against CPU steps covered both
    floating-point lanes, flags, RAM and device events. Rejected 18,848
    single-bit changes. Nine independent tests include the corrected
    integer save offsets below the floating-point slots. Passed 25 CPU,
    19 memory, 149 hardware, 809 OS, two optional OS, 179 GX and five
    optional GX tests. The 413 SDK tests include 15 new tests. SDK
    formatting, documentation lint (148 files) and whitespace passed.
  - Muted strict E1 release with 16,630 local variants matched 98 standard
    and 111 four-player RAM and GX checkpoint pairs, 423 and 2,072 player
    samples, steps, nested calls, disabled bodies, draws and vertices per
    field. No skips or interpreted instructions. These handlers replaced
    2,454 generated instructions on each route. No installation.
  - Next check 81 blocks in 21 routines across 0x801C6D90..0x801C81F0,
    including texture objects, cache regions and indirect texture state.
- **2026-12-31, Codex, E1 GX graphics control.**
  - Converted 113 recorded multi-instruction blocks in 24 routines.
    Both profiles retain 11 single-instruction entries in
    0x801C47D0..0x801C5920. Rust owns the coordinate, blend, transfer
    and raster parameters within each block. Shared render state still
    uses guest RAM. Each profile has 340 generated multi-instruction
    blocks in 94 GX routines across 0x801C1DB0..0x801CA650. Unrecorded
    paths remain unverified.
  - Per route, 7,232 comparisons against CPU steps covered registers,
    memory, aliases and ordered device events. Rejected 19,104 single-bit
    changes. Nine standalone tests cover packed fields, command widths
    and order, mirrored loads and retries. Passed 25 CPU, 19 memory,
    149 hardware, 794 OS, two optional OS, 179 GX and five optional GX
    tests. The 398 SDK tests include 14 new tests. SDK formatting,
    documentation lint (141 files) and whitespace passed.
  - Muted strict E1 release with 16,630 local variants matched 98 standard
    and 111 four-player RAM and GX checkpoint pairs, 423 and 2,072 player
    samples, steps, nested calls, disabled bodies, draws and vertices per
    field. No skips or interpreted instructions. These handlers replaced
    1,551,326 and 1,773,844 generated instructions respectively.
    No installation.
  - Next check 91 blocks across 25 routines in 0x801C5920..0x801C6D90,
    including display copies, light records, color channels and texture size.
- **2026-12-31, Codex, E1 GX initialization.**
  - Converted 171 multi-instruction blocks across GXInit, __GXInitGX
    and GXInitFifoBase. Each profile retains 25 single-instruction
    entries in 0x801C1DB0..0x801C2D70. Rust owns the FIFO bounds,
    texture region, display dimensions and matrix values within each
    block. Other routines still use shared guest RAM. The recordings
    retain 453 generated multi-instruction blocks across 118 GX routines
    in 0x801C1DB0..0x801CA650. Unrecorded paths remain unverified.
  - Per recording, 10,944 CPU comparisons covered registers, both
    floating-point lanes, RAM and device writes. Rejected 31,520
    single-bit changes. Eight standalone tests include a regression for
    the three live tagged words after graphics clock setup. Passed
    25 CPU, 19 memory, 149 hardware, 780 OS, two optional OS, 179 GX
    and five optional GX tests. The 384 SDK tests include 11 new tests.
    SDK formatting, documentation lint (135 files) and whitespace passed.
  - Muted strict E1 release with 16,630 local variants matched 98 standard
    and 111 four-player RAM and GX checkpoint pairs, 423 and 2,072 player
    samples, steps, nested calls, disabled bodies, draws and vertices per
    field. No skips or interpreted instructions. These handlers replaced
    2,037 generated instructions on each route. No installation.
  - Next check 113 multi-instruction blocks in 24 routines across
    0x801C47D0..0x801C5920, including texture coordinate generation,
    pixel engine setup and dirty state submission.
- **2026-12-31, Codex, E1 GX command buffers.**
  - Converted 55 recorded multi-instruction blocks in eight routines.
    Six single-instruction entries remain in 0x801C2D70..0x801C37C0.
    Rust owns each FIFO or cursor snapshot for one block. Other users
    still access the shared records in guest RAM. Both recordings have
    624 remaining multi-instruction blocks in 121 GX routines across
    0x801C1DB0..0x801CA650. Unrecorded paths remain unverified.
  - Per recording, 3,520 single-step comparisons covered registers, RAM
    and the ordered device transactions. Rejected 14,592 single-bit
    changes. Seven independent tests cover cursor alignment, wrap,
    read order, linked flags, carry, aliases and fault retries.
    Passed 25 CPU, 19 memory, 149 hardware, 769 OS, two optional OS,
    179 GX and five optional GX tests on Linux. The 373 SDK tests
    include 12 new tests. SDK formatting, documentation lint (130 files)
    and whitespace passed.
  - Muted strict E1 release with 16,630 local variants matched 98
    standard and 111 four-player RAM and GX checkpoint pairs, 423 and
    2,072 player samples, steps, nested calls, disabled bodies, draws
    and vertices per field. No skips or interpreted instructions.
    The handlers replaced 7,433 generated instructions on each route.
    No installation.
  - Next check the 171 shared multi-instruction blocks in GXInit,
    __GXInitGX and GXInitFifoBase in 0x801C1DB0..0x801C2D70.
- **2026-12-31, Codex, E1 GX vertex state.**
  - Converted 144 multi-instruction blocks in 26 routines. Both profiles
    retain one single-instruction entry in 0x801C37C0..0x801C47D0.
    Rust owns descriptor and attribute fields for the current block.
    Shared GX state still lives in guest RAM. Across 0x801C1DB0..0x801CA650
    each profile still has 679 generated multi-instruction blocks in
    129 routines. Unrecorded paths remain unverified.
  - Per recording, 9,216 CPU comparisons included ordered FIFO writes,
    RAM and registers. All 26,784 single-bit mutations were rejected.
    Eight standalone tests include a regression for preserving bit 31
    in VAT B when texture coordinate four writes its fraction to VAT C.
    Passed 25 CPU, 19 memory, 149 hardware, 757 OS, two optional OS,
    179 GX and five optional GX tests. The 361 SDK tests include 17 new
    tests. SDK formatting, documentation lint (125 files) and whitespace
    passed.
  - Muted strict E1 release with 16,630 local variants matched 98
    standard and 111 four-player RAM and GX checkpoint pairs, 423 and
    2,072 player samples, steps, nested calls, disabled bodies, draws
    and vertices per field. No skips or interpreted instructions.
    The vertex handlers replaced 7,910 generated instructions on each
    route. No installation.
  - Next check 55 shared multi-instruction blocks in eight GX FIFO
    routines in 0x801C2D70..0x801C37C0, including CPU and GPU buffer
    setup, link checks and saved cursor records.
- **2026-12-31, Codex, E1 DVD files, queues and drive state.**
  - Converted 223 recorded multi-instruction blocks across 24 routines.
    Both profiles retain 26 single-instruction entries in
    0x801CA650..0x801D1060. Unrecorded paths remain unverified.
    Rust owns directory, request, transfer, history and waiting-list
    fields within a block. Opening a file checks redirected size reads
    before publishing its position. Removing a request from the queue
    and clearing its links stay on separate sides of interrupt restore.
  - Each recording passed 14,272 CPU comparisons and 32,352 single-bit
    rejections. Nine standalone tests cover mirrored tables, shift carry,
    all four queue priorities, invalid links, transfer bounds, cancellation
    and incomplete request records. Passed 25 CPU, 19 memory, 149 hardware,
    740 OS and both optional OS tests. The 344 SDK tests include 16 new
    tests. SDK formatting, documentation lint (120 files) and whitespace
    passed.
  - Muted strict E1 release with 16,630 local variants matched 98
    standard and 111 four-player RAM and GX checkpoint pairs, 423 and
    2,072 player samples, steps, nested calls, disabled bodies, draws
    and vertices per field. No skips or interpreted instructions.
    DVD file handlers replaced 460,536 and 358,847 generated instructions
    respectively. No installation. Performance paused.
  - Next check 144 shared multi-instruction blocks in 26 GX vertex
    routines in 0x801C37C0..0x801C47D0, including descriptor and format
    records, array setup and cache invalidation.
- **2026-12-31, Codex, E1 low-level DVD commands.**
  - Converted 53 recorded multi-instruction blocks in seven routines.
    Both profiles retain three single-instruction entries in
    0x801D1060..0x801D3870. Unrecorded paths remain unverified.
    Rust owns the slot indices and addresses for each block. Read
    submission checks each destination after accounting for earlier
    stores through RAM mirrors. The command and completion rings wrap
    separately. Callbacks reload from RAM after the last-read update.
  - Each recording passed 3,392 CPU comparisons and 12,512 single-bit
    rejections. Seven standalone tests cover context padding, independent
    ring wraps, redirected writes, late faults, busy and corrupt slots,
    callback order and invalid addresses. Passed 25 CPU, 19 memory,
    149 hardware, 724 OS and both optional OS tests. The 328 SDK tests
    include 12 new tests. SDK formatting, documentation lint (111 files)
    and whitespace passed.
  - Muted strict E1 release with 16,630 local variants matched 98
    standard and 111 four-player RAM and GX checkpoint pairs, 423 and
    2,072 player samples, steps, nested calls, disabled bodies, draws
    and vertices per field. No skips or interpreted instructions.
    DVD handlers replaced 151,423 and 111,831 generated instructions
    respectively. No installation. Performance paused.
  - Next check 223 shared multi-instruction blocks across 24 higher-level
    DVD routines from 0x801CA650 to 0x801D1060, including file lookup,
    read requests, state transitions, queue links and cancellation.
- **2026-12-31, Codex, E1 NAND file operations.**
  - Converted 182 recorded multi-instruction blocks in 23 routines.
    Both profiles retain 22 single-instruction entries in
    0x801D89F0..0x801DB840. Unrecorded paths remain unverified.
    Rust owns request fields, path buffer addresses and error pairs
    for one block. File completion checks redirected destinations
    before writing and rereads the callback after the stores. NAND
    and configuration share checked stack, byte and branch helpers.
  - Each recording passed 11,648 CPU comparisons and 24,928 single-bit
    rejections. Seven standalone tests cover redirected writes, late
    faults, path terminators, overlapping error pairs, stack alignment,
    safe file handles and initialization. Passed 25 CPU, 19 memory,
    149 hardware, 712 OS and both optional OS tests. The 316 SDK tests
    include 14 new tests. SDK formatting, documentation lint (106 files)
    and whitespace passed.
  - Muted strict E1 release with 16,630 local variants matched all 98
    standard and 111 four-player RAM and GX checkpoint pairs, 423 and
    2,072 player samples, steps, nested calls, disabled bodies, draws
    and vertices per field. No skips or interpreted instructions.
    NAND handlers replaced 5,965 generated instructions on each route.
    No installation. Performance paused.
  - Next check 53 shared multi-instruction blocks in seven low-level
    DVD routines, including command slots and completion records.
- **2026-12-31, Codex, E1 system configuration.**
  - Converted all 191 recorded multi-instruction blocks across 27
    configuration routines. Both profiles retain 14 single-instruction
    entries in 0x801DB840..0x801DD6D0. Unrecorded paths remain unverified.
    Rust owns the file parameters, directory metadata, item header and
    copy arguments for one block. Completion callbacks reread the active
    file and capacity. A mirrored header store can change the slot before
    the first open, and a descriptor write can change the saved return PC.
  - Each recording passed 12,224 CPU comparisons and 29,024 single-bit
    rejections. Seven standalone tests cover lengths, callbacks, mirrored
    writes, array sizes, partial records, signed offsets and publication.
    Passed 25 CPU, 19 memory, 149 hardware, 698 OS and both optional OS
    tests. The 302 SDK tests include 13 new tests. SDK formatting,
    documentation lint (99 files) and whitespace passed.
  - Muted strict E1 release with 16,630 local variants matched all 98
    standard and 111 four-player RAM and GX checkpoint pairs, 423 and
    2,072 player samples, steps, nested calls, disabled bodies, draws
    and vertices per field. No skips or interpreted instructions.
    Configuration handlers replaced 2,902,489 and 3,284,989 generated
    instructions respectively. No installation. Performance paused.
  - Next check 182 shared multi-instruction blocks in 23 NAND routines,
    including open, read and close callbacks, paths and file records.
- **2026-12-31, Codex, E1 DSP mailboxes, tasks and interrupt handling.**
  - Converted 74 shared multi-instruction blocks in 11 DSP routines.
    Each recording retains 24 single-instruction entries between
    0x801D56E0 and 0x801D6230. Unrecorded paths remain unverified.
    Rust captures mailbox halves, saved task registers, queue addresses
    and callback records within a block. Only the fixed device halfwords
    use MMIO. Polls return to dispatch and boot reloads task fields.
  - Each recording passed 4,736 CPU comparisons including bus events
    and 8,736 single-bit rejections. Seven standalone tests cover poll
    behavior, ordered mailbox transfers, control register rereads,
    invalid addresses, task updates and callback aliasing. Passed 25 CPU,
    19 memory, 149 hardware, 685 OS and both optional OS tests. The
    289 SDK tests include 14 new tests. SDK formatting, documentation
    lint (92 files) and whitespace passed.
  - Muted strict E1 release with 16,630 local variants matched all
    98 standard and 111 four-player RAM and GX checkpoint pairs, 423
    and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    DSP handlers replaced 5,616,114 and 6,370,372 generated instructions
    respectively. No installation or playback check. Performance paused.
  - Next check 191 shared multi-instruction blocks across 27 system
    configuration routines, including reload callbacks, buffer parsing,
    descriptor unpacking and typed item reads.
- **2026-12-31, Codex, E1 allocator, frame heap and list records.**
  - Converted 113 shared multi-instruction blocks across 21 routines.
    Each recording retains nine single-instruction entries in the heap
    and list range from 0x801D3880 up to 0x801D56E0. Unrecorded paths
    remain unverified. Rust captures allocation candidates, bounds,
    saved state, allocator descriptors and list entries within a block.
    Resize rereads size after locking. Tail insertion declines before
    writes if a new link could redirect a later store.
  - Fixed a register mismatch in backward allocation search. Both
    recordings passed 7,232 CPU comparisons and 19,808 single-bit
    rejections each. Eight standalone tests cover the two directions,
    lock changes, carry, list counts, overlapping writes, failed memory
    checks and tail calls. Passed 25 CPU, 19 memory, 149 hardware,
    671 OS and both optional OS tests. The 275 SDK tests include 15
    new tests. SDK formatting, documentation lint (88 files) and
    whitespace passed.
  - Muted strict E1 release with 16,630 local variants matched all
    98 standard and 111 four-player RAM and GX checkpoint pairs, 423
    and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    The handlers replaced 127,339 and 86,855 generated instructions
    respectively. No installation or playback check. Performance paused.
  - Next check the 74 shared blocks in 11 DSP routines, including
    mailbox access, task setup and the interrupt handler. Keep the
    halfword device accesses in order and preserve the polling boundary.
- **2026-12-31, Codex, E1 heap registration, lookup, splitting and recycling.**
  - Covered all 128 recorded multi-instruction blocks in
    `MEMiInitHeapHead` (39), `FindContainHeap_` (14), `MEMFindContainHeap`
    (26), `AllocUsedBlockFromFreeBlock_` (31) and `RecycleRegion_` (18).
    Six single-instruction entries remain in these ranges per recording.
    Rust owns the search frame, heap head, links, block fields and
    returned region within individual blocks. The lower and upper
    bound checks, child calls and lock operations remain separate.
  - Both profiles passed 8,192 CPU comparisons and 15,904 single-bit
    rejections each. Seven standalone cases include exclusive upper
    bounds, split thresholds, mirrored stack writes and late faults.
    Passed 25 CPU, 19 memory, 149 hardware, 656 OS and both optional
    OS tests. The 260 SDK tests include 12 new tests. SDK formatting,
    documentation lint (82 files) and whitespace passed.
  - The muted strict release with 16,630 local E1 variants matched
    98 standard and 111 four-player RAM and GX checkpoint pairs, 423
    and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    The heap handlers replaced 147,459 and 100,319 generated instructions
    respectively. No installation or playback check. Performance paused.
  - Next check the 113 shared multi-instruction blocks across the
    remaining 21 allocator, heap and list routines before 0x801D56E0.
    The two DSP mailbox checks starting there belong to the next range.
- **2026-12-31, Codex, E1 WPAD status and KPAD sampling.**
  - Converted all recorded multi-instruction blocks in the status
    decoder (22), `KPADInitEx` (31) and `KPADiSamplingCallback` (27).
    The two recordings each retain 12 single-instruction entries here.
    Rust owns the channel lookup, external bank, rotation inputs and
    ring cursor within each block. Publishing reloads capacity after
    the report and format calls. Status bytes are read in order even
    if the packet overlaps the control record through a RAM mirror.
  - Per recording, 5,120 single-step comparisons and 16,384 single-bit
    rejections passed. The 10 new tests cover callback changes, inline
    wrap, overlapping records, quantization and invalid ranges. Passed
    25 CPU, 19 memory, 149 hardware, 644 OS and both optional OS tests.
    The SDK subset passed all 248 tests. SDK formatting, documentation
    lint (77 files) and whitespace passed.
  - The muted strict release used 16,630 local E1 variants. Matched all
    98 standard and 111 four-player RAM and GX checkpoint pairs, 423
    and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    The handlers replaced 3,324,421 and 6,920,362 generated instructions
    respectively. No installation or playback check. Performance paused.
  - Next check 128 shared heap blocks across `MEMiInitHeapHead` (39),
    `FindContainHeap_` (14), `MEMFindContainHeap` (26),
    `AllocUsedBlockFromFreeBlock_` (31) and `RecycleRegion_` (18).
    The corresponding heap records are used in `src/runtime/dvd.rs`.
- **2026-12-31, Codex, E1 WPAD calibration and user reports.**
  - Converted all 70 recorded multi-instruction blocks in
    `__wpadGetDevConfig` and 36 in `__a1_21_user_data`. Each profile
    retains 24 single-instruction entries across these two ranges.
    Rust owns the register reply and sensor corner measurements within
    a block. Read callbacks can change the active address, so the
    next comparison reloads it. Math calls retain their boundaries.
  - Fixed two NaN payload mismatches and a debug overflow at the
    wrapped stack address. Both recordings passed 6,784 CPU comparisons
    and 24,736 single-bit rejections each. Synthetic cases cover
    callback reloads, integer quantization, mirrored stack aliases,
    invalid memory ranges and device addresses.
  - Passed 25 CPU, 19 memory, 149 hardware and 634 OS tests plus both
    optional OS tests. The 238 SDK tests include 15 new tests.
    SDK formatting, documentation lint (72 files) and whitespace passed.
  - Muted strict E1 release with 16,630 local variants matched all
    98 standard and 111 four-player RAM and GX checkpoint pairs, 423
    and 2,072 player samples, steps, nested calls, disabled bodies,
    draws and vertices per field. No skips or interpreted instructions.
    Native coverage grew by 2,022 and 5,840 instructions respectively.
    No installation or audio playback check. Performance work is paused.
  - Next check the 22 shared status decoder blocks, 31 in `KPADInitEx`
    and 27 in `KPADiSamplingCallback`. Keep status ring capacity reads
    on each side of the report calls.
- **2026-12-31, Codex, E1 controller reset, initialization and link events.**
  - Converted all 22 recorded multi-instruction blocks in
    `__wpadClearControlBlock`, 27 in `__wpadInitSub` and 21 in
    `__wpadConnectionCallback`. The two recordings each retain eight
    single-instruction entries across those routines. They cover device
    attachment. Disconnect and unrecorded paths remain unverified.
  - Rust captures the channel addresses, queue base and capacity, and
    the 48-byte link request within their blocks. Reset preserves the
    connect callback and reloads each queue after locking. The fixed
    device word at 0xCD0000C0 uses the existing guest bus. Synthetic
    device tests check a single read and write and preservation of
    all bits except the enable bit. Guest pointers still require RAM.
  - Each profile passed 4,480 CPU comparisons and 14,144 single-bit
    rejections. Fault retries checked unchanged entry state. Passed
    25 CPU, 19 memory, 149 hardware and 619 OS tests plus both optional
    OS tests. The 223 SDK tests include nine new tests. SDK formatting,
    documentation lint (65 files) and whitespace passed.
  - Muted headless strict E1 release with 16,630 local variants matched
    all 98 and 111 RAM and GX checkpoint pairs, 423 and 2,072 player
    samples, steps, nested calls, disabled bodies and per-field draws
    and vertices. No skips or interpreted instructions. Native coverage
    grew by 1,108 and 1,708 instructions respectively. No installation
    or audio playback check. Performance work remains paused.
  - Both profiles share 36 generated multi-instruction blocks in
    `__a1_21_user_data` and 70 in `__wpadGetDevConfig`. Next check
    user reports and calibration records, including floating-point
    availability and the callback after each register read.
- **2026-12-31, Codex, E1 WPAD transmission and connection setup.**
  - Converted all 24 recorded multi-instruction blocks in
    `__wpadSendDataSub` and 57 in `__wpadInitConnectionCallback`.
    The two recordings each retain two and nine single-instruction
    entries respectively on the generated path. Unrecorded paths
    remain unverified.
  - Rust owns the captured command header, deadline, register request
    and staged 48-byte message. Connection setup shares the signed
    queue helpers with the speaker path. It reloads the register and
    length after the copies. Sending reads the callback after marking
    the payload, even through a RAM mirror. The low deadline word is
    written first and the high addition determines the final carry.
  - Each recording passed 5,184 CPU comparisons and 20,576 single-bit
    rejections. Fault retries checked unchanged entry state. Passed
    25 CPU, 19 memory, 149 hardware and 610 OS tests plus both optional
    OS tests. The 214 SDK tests include eight new tests. SDK formatting,
    documentation lint (60 files) and whitespace passed.
  - Muted headless strict E1 release with 16,630 local variants matched
    all 98 and 111 RAM and GX checkpoint pairs, 423 and 2,072 player
    samples, steps, nested calls, disabled bodies and per-field draws
    and vertices. No skips or interpreted instructions. Native coverage
    grew by 28,454 and 113,280 instructions respectively. No installation
    or audio playback check. Performance work remains paused.
  - Both profiles share 22 generated multi-instruction blocks in
    `__wpadClearControlBlock`, 27 in `__wpadInitSub` and 21 in
    `__wpadConnectionCallback`. Next check controller reset and link
    events, including queue callbacks. Calibration and user data still
    have 70 and 36 recorded multi-instruction blocks respectively.
- **2026-12-31, Codex, E1 WPAD speaker commands.**
  - Converted the 88 multi-instruction blocks in `WPADControlSpeaker`
    shared by both recordings. Each has ten single-instruction entries
    left on the generated path in that function. Other modes and paths
    outside these recordings remain unverified.
  - Rust captures the connection fields, signed queue slot and entire
    48-byte command within the current block. Preserve the stack bytes
    outside the payload and reread the sampling mode at the register
    write. Clearing a slot and copying into it use separate reads of
    the base and signed head. The sign matters even for an invalid head
    of 0x80. Interrupt calls and copies still return to dispatch.
  - Each profile passed 5,632 CPU comparisons and 22,560 bit changes.
    Fault retries checked clean declines. Passed 25 CPU, 19 memory,
    149 hardware and 602 OS tests plus both optional OS tests. The
    206 SDK tests include nine new tests. SDK formatting, documentation
    lint (56 files) and whitespace passed.
  - Muted headless strict E1 release with 16,630 local variants matched
    98 and 111 RAM and GX checkpoint pairs, 423 and 2,072 player samples,
    steps, nested calls, disabled bodies and per-field draws and vertices.
    No skips or interpreted instructions. Native coverage grew by 742
    and 2,968 instructions respectively. No installation or playback
    check. Performance work remains paused.
  - Both profiles have the same 24 generated multi-instruction blocks
    in `__wpadSendDataSub` and 57 in `__wpadInitConnectionCallback`.
    Next check the command consumer and attach records against
    `src/runtime/input.rs`, including the callback and deadline stores.
- **2026-12-31, Codex, E1 AX studio and voice pools.**
  - Added 95 checked blocks shared by both recordings and six
    `AXSetVoicePriority` blocks seen only with four players. From
    0x801A0000 to 0x801A4000 (exclusive), each recording has 29
    single-instruction entries left on the generated path. This only
    measures the two recorded routes.
  - Rust owns the adjusted voice, parameter and pair addresses, priority
    list ends and neighboring links within each block. Tests drop RAM
    before checking the captured values. Record initialization rereads
    the count after stores through a possible alias. Channel calls,
    interrupt boundaries and stack clear resumptions remain separate.
  - Standard and four-player profiles passed 6,080 and 6,464 differential
    cases, 55 and 60 fault retries, and 20,960 and 22,080 single-bit
    rejections. Passed 25 CPU, 19 memory, 149 hardware and 593 OS tests
    plus both optional OS tests. The 197 SDK tests include ten new tests.
    SDK formatting, documentation lint (53 files) and whitespace passed.
  - Muted headless strict E1 release with 16,630 local variants matched
    all 98 and 111 RAM and GX checkpoint pairs, 423 and 2,072 player
    samples, steps, nested calls, disabled bodies and per-field draws
    and vertices. No skips or interpreted instructions. Native coverage
    grew by 6,239,583 and 7,069,835 instructions. No installation or
    audio playback check. Performance work remains paused.
  - Both profiles have the same 88 generated multi-instruction blocks
    for `WPADControlSpeaker`. Next check command records against
    `src/runtime/input.rs`, preserving stack bytes outside each payload
    and the interrupt and callback boundaries.
- **2026-12-31, Codex, E1 AX command lists and output setup.**
  - Added 23 checked command construction blocks, 22 DSP and output
    setup blocks and 14 for list initialization, levels and remote
    cursors. Both recordings now have just 21 single-instruction
    entries left on the generated path from 0x801A06D0 to 0x801A2180
    (exclusive). Unrecorded cases still need separate verification.
  - Rust owns DSP task parameters and the sampled remote cursor.
    The writer checks every destination before the first store and
    declines command data that could redirect its own cursor through
    a RAM mirror. The third route address spans two blocks. The second
    block rereads its low half from live RAM. Clear loops and the DSP
    startup poll retain their original dispatch boundaries.
  - Each recording passed 3,776 differential cases, 47 fault retries and
    19,872 single-bit rejections. Passed 25 CPU, 19 memory, 149 hardware
    and 583 OS tests plus both optional OS tests. The 187 SDK tests
    include nine new tests. Formatting, whitespace and SDK documentation
    lint on 49 files passed.
  - Muted headless strict E1 release with 16,630 local variants. Standard
    and four-player 1-1 matched all 98 and 111 RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies
    and per-field draws and vertices. No skips or interpreted instructions.
    Additional native counts were 1,445,553 and 1,443,195 respectively.
    No installation or playback check. Performance work remains paused.
  - Next check the 22 generated multi-instruction blocks in
    `__AXPrintStudio` and 23 in `init_record_pools_801a2ea0`. Both
    recordings include these. Only the four-player recording has
    the six remaining `AXSetVoicePriority` blocks.
- **2026-12-31, Codex, E1 AX banks and frame callbacks.**
  - Added 29 auxiliary processing and 24 output frame blocks plus 43
    related blocks for buffer pointers, registration, command buffer
    selection and interrupts. Both recordings have 14 single-instruction
    entries left in these ranges. Unrecorded paths remain unverified.
  - Rust owns bank indices, callback fields and the four route addresses
    during each block. Tests use these values after dropping the backing
    RAM. The callback is read after cache invalidation and the buffer
    pointer is read again after the callback. The longer bank rotation
    stops before the return. Restoring the link observes index stores
    even when the stack aliases the index through a RAM mirror.
  - Each recording passed 6,144 differential cases, 76 fault retries and
    17,952 single-bit rejections. Passed 25 CPU, 19 memory, 149 hardware
    and 574 OS tests plus two optional OS tests. The 178 SDK tests
    include ten new AX tests. Formatting, whitespace and SDK documentation
    lint on 45 files passed.
  - Muted headless strict E1 release with 16,630 local variants. Standard
    and four-player 1-1 matched 98 and 111 RAM and GX checkpoint pairs,
    423 and 2,072 player samples, steps, nested calls, disabled bodies
    and per-field draws and vertices. No skips or interpreted instructions.
    Additional native counts were 14,360,515 and 16,325,842 respectively.
    No playback check or installation. Performance work remains paused.
  - Both recordings still use 23 generated multi-instruction blocks for
    `__AXNextFrame`, seven for `__AXOutInitDSP` and 15 for `__AXOutInit`.
    Next check the command list and output setup records.
- **2026-12-31, Codex, E1 USB requests and completion.**
  - Added 132 checked blocks for USB library and device setup, interrupt,
    bulk and control submissions, asynchronous wrappers and completion.
    Both profiles have 16 single-instruction entries and no generated
    multi-instruction blocks left in the range 0x801EEB00 to 0x801EFEF0
    (exclusive). Unrecorded paths remain unverified.
  - Rust records own the request vectors and callback fields within
    a block. The payload remains in guest memory. Each control setup
    halfword uses little endian. The descriptor retains its full length.
    Completion reloads the count, buffer pointers and callback across
    calls. Device memory and incomplete writes decline before mutation.
  - Each recording passed 10,560 differential states, 60 fault retries
    and 18,944 single-bit rejections. Passed 25 CPU, 19 memory, 105 IOS
    and 564 OS tests plus two optional OS tests. The 168 SDK tests
    include eight new USB tests. Formatting, whitespace and SDK
    documentation lint on 41 files passed.
  - Muted headless strict E1 release with 16,630 local variants.
    Standard and four-player 1-1 matched 98 and 111 RAM and GX checkpoint
    pairs, 423 and 2,072 player samples, steps, nested calls, disabled
    bodies and per-field draws and vertices. No skips or interpreted
    instructions. Additional native counts were 20,274,160 and
    45,597,260 respectively. No installation. Performance work paused.
  - Both recordings still have 29 generated multi-instruction blocks
    in `__AXProcessAux` and 24 in `__AXOutNewFrame`. Next check the
    audio bank records and frame callback boundaries.
- **2026-12-31, Codex, E1 WPAD manager and queue records.**
  - Added 76 checked blocks for initialization, callbacks, settings,
    channel state, queue transfers and cleanup in `__wpadManageHandler`.
    The two recordings now have only 19 single-instruction entries
    left in generated code for that routine. Unrecorded paths remain
    outside this check.
  - RingEntry owns the signed cursor and payload base. Message owns
    48 bytes including the unused fields. Both survive the source RAM
    being dropped. Each clear rereads the header after the consumer.
    Staging reads the controller slot between the first two writes.
    The CPU comparisons caught a different nonempty branch target
    after the second queue count. Both queues have a regression test.
  - Both recordings passed 4,864 differential states, 42 fault retries
    and 13,056 bit changes each. Passed 25 CPU, 19 memory and 556 OS
    tests plus two optional OS tests. The 160 SDK tests include six
    new manager tests. Formatting, whitespace and SDK documentation
    lint on 38 files passed.
  - Strict E1 release with 16,630 local variants, muted and headless.
    Standard and four-player 1-1 matched all 98 and 111 RAM and GX
    checkpoint pairs, 423 and 2,072 player samples, steps, nested
    calls, disabled bodies and per-field draws and vertices. No skips
    or interpreted instructions. Native counts increased by 4,890,717
    and 5,666,323 instructions. No installation. Performance work paused.
  - Next, both recordings have 23 generated multi-instruction blocks
    in `__IntrBlkMsgInt` and 20 in `_intrBlkCtrlIsoCb`. Keep USB request
    and completion records separate across asynchronous dispatch.
- **2026-12-31, Codex, E1 WPAD report comparison and sampling.**
  - Added 27 report blocks, four recalibration blocks and 17 sampling
    blocks. SamplePair owns the signed readings and SampleClock owns
    the last timestamp and bus clock. Tests use both after dropping
    the backing RAM. A counter store can change the period through
    a mirror, so the helper reloads it. Interrupt calls, payload
    copies and callbacks retain their separate dispatch boundaries.
  - Both recordings passed 3,072 differential states, 35 fault retries
    and 9,312 single-bit rejection checks each. Passed 25 CPU, 19
    memory and 550 OS tests plus both optional OS tests. The 154 SDK
    tests include 14 WPAD tests. SDK documentation lint passed on 36
    files. Formatting and whitespace checks passed.
  - Muted headless strict E1 release with 16,630 local variants.
    The standard and four-player 1-1 runs matched all 98 and 111 RAM
    and GX checkpoint pairs, 423 and 2,072 player samples, steps,
    nested calls, disabled bodies, draws and vertices per field. No
    skipped fields or interpreted instructions. Native SDK totals
    increased by 9,785,577 and 38,432,654 instructions respectively.
  - Neither recording has multi-instruction blocks left in generated
    code for `__wpadIsControllerDataChanged` or `__wpadCalcControllerData`.
    The latter still has four single instructions. Both recordings
    have 76 generated multi-instruction blocks in `__wpadManageHandler`,
    including 36 ending in direct calls. Keep performance work paused.
    No installation.
- **2026-12-31, Codex, E1 IPC submission and vector calls.**
  - IOS decodes the submission header into an owned Rust record before
    device dispatch. Legacy STM recovery shares the checked decoder.
    The new tests drop the source RAM after capturing the header and
    vector and reject truncated and device-backed submissions.
    Held requests still use the live reply address.
  - Added 25 checked submission blocks and 21 vector blocks. A queue
    publication reloads the descriptor after all stores, including
    through a RAM mirror. The wait, interrupt and device calls remain
    separate. The vector loop reads the table again after a cache
    call and the count after a pointer store. No descriptor survives
    across a call in the direct path.
  - Each reference passed 2,944 differential states, 23 fault retries
    and 7,040 single-bit rejections. Passed 105 IOS, 149 hardware,
    25 CPU, 19 memory and 542 OS tests plus both optional OS checks.
    The 146 SDK tests include nine IPC tests. SDK documentation lint
    passed on 33 files. IOS documentation diagnostics were unchanged.
    Formatting and whitespace checks passed.
  - Strict E1 release with 16,630 local variants, muted and headless
    from boot. Standard and four-player 1-1 matched all 98 and 111
    RAM and GX pairs, 423 and 2,072 player samples, steps, nested
    calls, disabled bodies and per-field draws and vertices. No
    skips or interpreted instructions. The additional SDK counts
    were 16,704,007 and 38,604,360 respectively. No installation.
  - The two inferred IPC ranges now have only one single-instruction
    entry left in the recordings. Other SDK calls and device buffers
    still use guest state. Next check the 27 recorded multi-instruction
    blocks in `__wpadIsControllerDataChanged` and 17 in
    `__wpadCalcControllerData`. Preserve the per-sample comparisons,
    counter stores and changes across callbacks and interrupt calls.
- **2026-12-31, Codex, E1 copy and context records.**
  - Paused performance work at the owner's request. No dispatch
    instrumentation retained. The current priorities are SDK replacement
    and moving data out of guest memory.
  - Added 29 checked memcpy blocks for direction, alignment, length,
    tails and 32-byte transfers. A Rust record snapshots the four
    doubles before any write, including for mirrored overlapping
    buffers. No call or poll boundaries were merged.
  - Added nine OS context blocks for install, query, save, clear and
    initialization. Reused the cooperative save and initialization
    layouts. Clearing compares unsigned pointers in the opposite
    order from installation. The new differential test caught that
    distinction on mirrored frames.
  - The accounted cooperative loader now owns the checked register
    image. Tested restoration with the source RAM dropped, retaining
    only the return instruction in the second memory. Both restart
    branches matched single steps for three MSR settings after fixing
    the host FP override leaking into the restored machine state.
  - Added seven FPU blocks. The two owned representations preserve
    the bit patterns of scalar doubles and paired singles. The
    second save block reads the saved first register from RAM again.
    Disabled FP, device accesses and integer quantization decline
    before changing any state.
  - Each reference exercised 5,312 differential states, 22 fault
    retries and 12,576 one-bit patch rejections for the new blocks.
    Passed 43 focused tests, 141 SDK tests, 25 CPU, 19 memory,
    537 OS and both optional OS tests. The SDK directory passed
    formatting and documentation checks on 30 files. No changes
    to existing documentation diagnostics in threads.rs.
  - Verified the combined release from boot with the same 16,630 local
    variants, strict SDK mode and muted audio. Standard and four-player
    1-1 matched 98 and 111 RAM and GX checkpoint pairs, 423 and 2,072
    player samples, CPU steps, nested calls, disabled bodies and each
    field's draw and vertex totals. No skips or interpretation. Another
    46,457,224 and 64,122,209 instructions ran in checked Rust helpers.
    The installed binary and launchers were left alone.
  - The four selected ranges retain 17 single-instruction entries
    per recording, with no remaining multi-instruction variants in
    those ranges. This does not imply the SDK is fully native.
    Next, check the 25 remaining multi-instruction variants in
    the inferred `__ios_Ipc2` range and 21 in `__ios_Ioctlv`. Capture
    live request and vector fields without holding them across
    callbacks, interrupts or device operations.
- **2026-12-30, Codex, E1 AX voice service, USB logging and direct calls.**
  - Added 55 AX voice service blocks and three USB logging blocks.
    The short-lived Rust records hold live CPU and DSP addresses and
    the USB stack layout. Transfers preserve mirrored write order.
    A possible change to the clear pointer declines before writing.
    USB reads its logging flag before saving arguments. Floating-point
    saves, reporting and AX copy calls remain dispatch boundaries.
  - With each profile, the seven new tests exercised 3,712 differential
    inputs, 10 late faults with retries and 10,272 one-bit changes.
    Passed 95 focused tests, 128 SDK tests, 25 CPU, 19 memory, 523 OS
    and both optional OS tests. SDK formatting and documentation lint
    passed. No change in existing OS library diagnostics.
  - Compared the full nested call with invoking the adapter alone.
    Splitting integer and full frames, extracting the call and moving
    fallback work out of line did not beat inlining just
    `System::execute_direct`. With 12 rotating synthetic trials,
    median nested integer time fell from 48.36 to 43.46 ns and full
    adapter time from 62.46 to 57.53 ns. Both won all 12 trials.
    Standalone dispatch regressed from 13.81 to 14.89 ns and 26.23
    to 29.14 ns. Kept the single attribute after checking the replay.
  - Untrained release on Linux, strict SDK mode with 16,630 local
    variants, muted and unpaced from boot. The inlining change alone
    took 66.1296 s before, 65.8844 and 65.7287 s after, 66.0358 s
    before. Median standard emulation time fell 0.42%.
    With both changes through field 9700 the times were 66.4471 s
    before, 65.4258 and 66.1082 s after, 66.4195 s before. The median
    fell from 66.4333 to 65.7670 s (1.00%). Both pairs improved,
    by 1.54% and 0.47%. All eight runs had 43 fields over 16.67 ms.
  - Through field 11000 one four-player comparison took 124.3419 s
    before and 123.2080 s after. Fields over 16.67 ms fell from 3,018
    to 2,795. A single comparison cannot establish a repeatable gain.
    The busiest thread waited 0.11 to 0.14 s on standard and at most
    0.30 s on four-player in the combined comparison.
  - Both routes matched all 209 RAM and GX pairs, 2,495 player samples,
    step counts, nested calls, disabled adapters and per-field draw
    and vertex counts. No skipped fields or interpreted instructions.
    The new helpers handled another 33,837,672 standard and 58,479,162
    four-player instructions. After the standard comparison and cleanup,
    a redundant summary could not reopen its logs. Recomputed the
    medians from the recorded times and repeated the four-player checks.
  - Next, measure how often the same-address guard handles child calls.
    The two pane matrix and draw ranges still account for 25,117,948
    and 17,272,545 standard instructions despite registered adapters.
    This is inferred attribution, not proof of a fallback reason.
    Keep the guard for self-forwarding wrappers. For SDK work, the
    remaining multi-instruction copy blocks account for 12,293,262
    standard and 23,186,677 four-player instructions by range.
    Guest state and generated blocks remain. No installation or
    comparison to a trained build. The 21.14 s target is still open.
- **2026-12-30, Codex, E1 system clocks and memory loans.**
  - Added nine checked clock blocks. A transient Rust offset record
    reads the high and low halves from live RAM. The addition preserves
    the final carry, including overflow of the high half. Both frames
    check RAM before writes. The interrupt transitions remain calls.
  - Time-base reads account for the tick phase of each retired
    instruction. A high-half rollover returns to dispatch for the
    original retry. Recording and playback leave timer reads on
    the CPU path. The dispatcher still owns the clock and next PC.
  - With each local profile the new tests checked 592 CPU states,
    four late fault retries and 1,728 one-bit mutations. Passed all
    seven focused tests and 121 SDK tests. Broader runs passed 25 CPU,
    19 memory and 516 OS tests plus both optional OS checks. All 32
    platform tests and 9,817 core tests passed. No new formatting
    diagnostics. SDK documentation lint passed on 25 files.
  - Strict unpaced release, same 16,630 local variants, isolated saves,
    muted and headless from boot. Standard and four-player 1-1 matched
    all 209 RAM and GX checkpoint pairs, 2,495 player samples, guest
    steps, nested calls, draw counts and vertices. No skipped fields
    or interpreted instructions. The helpers handled another 32,999,025
    and 40,425,482 instructions respectively.
  - Compared memory loans over 24 rotated synthetic runs. Allowing
    the compiler to inline the first access after a runtime call
    reduced median ns per access from 9.53 to 7.56 with one access,
    5.34 to 4.72 with four and 4.73 to 4.55 with sixteen. These batches
    won 24, 19 and 18 comparisons respectively. Long runs on a cached
    loan had mixed results. The change did not alter the borrow rules.
  - Initial release comparison without compiler training. Through
    field 9700 the old and new builds took 111.2702 and 101.3019 s,
    then 72.5668 new and 66.3644 s old. The busiest thread waited
    5.12 and 15.13 s for CPU in the first pair and 0.72 and 0.35 s
    in the second. Other compilation overlapped the first pair.
    Through field 11000, four-player took 122.6245 s before and
    124.9126 s after. Keep these timings separate from the installed
    profile-guided release.
  - Two more alternating standard pairs took 65.5500 s on the
    control, 66.6834 and 66.7499 s on the candidate and 65.6617 s
    on the control. The median rose 1.69%. All four had 43 fields
    over 16.67 ms. These repeats have no CPU wait data. Reverted
    the first-access inlining experiment and rebuilt the clocks alone.
  - Clock-only untrained release in alternating order. Standard took
    66.6148 s new, 65.8005 and 65.8353 s old, then 65.8767 s new.
    Median rose from 65.8179 to 66.2457 s (0.65%). All four had
    43 fields over 16.67 ms and 0.10 to 0.13 s of CPU wait on the
    busiest thread. Four-player took 123.1208 s. Keep the clocks
    opt-in for SDK coverage. No installation or speedup claim.
    The 5x target remains 21.14 s.
  - Next examine the live AX voice service and USB trace frames.
    Inferred ranges account for 20,604,496 and 13,233,176 standard
    instructions, 29,085,006 and 29,394,156 with four players.
    For throughput, measure the cost of entering and leaving
    `execute_direct` before attempting more scalar inlining.
- **2026-12-30, Codex, E1 scheduler selection and AX voice tables.**
  - Added 32 scheduler blocks and 29 voice parameter blocks. The
    ready list shares the wakeup code's thread layout and frame restore.
    Reading the saved frame now needs one RAM range check. The scheduler
    preserves the old ready mask in the caller register and stores the
    updated mask in RAM. Queue redirection through a RAM mirror declines
    before any store. The idle loop still polls and dispatches interrupts.
  - Voice cache operations read the current table and count on each
    call. The channel cost record reads four indices from one checked
    table. Cache service, callbacks and context switches still execute
    separately. These transient records do not own guest storage.
  - On each recording the new tests covered 3,904 synthetic states,
    18 fault retries and 9,248 single-bit patch rejections. Passed 114
    SDK tests with the standard profile, then 25 CPU, 19 memory, 509 OS
    and two optional OS tests with the four-player profile. The SDK
    directory passed formatting and documentation checks.
  - In the isolated dispatch timing fixture the first comparison
    reused state 2 from the previous thread switch instead of the
    initial 0. Discarded that run. With fresh thread state and 16
    alternating pairs of recorded visit counts, the initial native
    helpers took 230.646 versus 221.881 ms compiled on standard input
    and 281.787 versus 269.472 ms on four-player. With the frame and
    table changes, native took 238.339 versus 239.546 ms compiled
    (ten wins), and 279.087 versus 272.976 ms (one win). The four-player
    fixture still costs more with the native path.
  - Standard 1-1 through field 9700 from boot, untrained x86-64-v3
    release, strict, muted, unpaced, same isolated save and 16,630
    local variants. The 341-block controls took 67.4166 and 69.7597 s,
    with the 402-block runs between them at 66.2434 and 67.4117 s.
    Median emulation time fell from 68.5882 to 66.8275 s (2.57%).
    The new runs both had 43 fields over 16.67 ms versus 43 and 44
    on the controls. This compares untrained builds only.
    On the busiest thread the controls waited 0.167 and 0.637 s
    to run, the candidates 0.172 and 0.166 s. Four-player reached
    field 11000 in 125.5713 s.
  - All four standard runs matched 98 RAM and GX pairs and 423
    player samples. Four-player matched 111 pairs and 2,072 samples.
    Guest steps, nested calls, draws and vertex counts matched with
    zero skipped fields and zero interpretation. The new helpers
    handled another 51,579,943 and 64,979,107 instructions respectively.
    Other routes still need separate verification. The installed
    binaries and launchers are unchanged. The 21.14 s goal stays open.
  - A separate sampled standard replay matched the same outputs and
    work counters. Of 83.708 s sampled on the emulation thread,
    14.832 s were exclusive to graphics verification in `Output::digest`.
    The frontend records emulation time before that digest. Keep it
    enabled for comparisons. The word load and store closures in
    `access_guest_memory` used 5.002 and 2.835 s exclusive. Next measure
    the cost of the runtime memory loan on these paths. Preserve access
    charging, local invalidation, device reads and fault handling.
  - Next SDK candidates by inferred range include `__OSGetSystemTime`
    (23,379,825 standard and 28,301,200 four-player instructions)
    and `__AXServiceVPB` (20,604,496 and 29,085,006). Keep time base
    access, cache service and interrupt polling observable.
- **2026-12-30, Codex, uninterrupted compiler training at 341 blocks.**
  - Used x86-64-v3, panic unwinding and the same 16,630 local variants
    as the installed strict release. Trained from boot through field
    9700 with the standard input and isolated save. The instrumented
    replay matched all 98 RAM and GX pairs, 423 player samples and work
    counters. The timing comparison excludes that training replay.
  - Alternating the order, muted and unpaced, the installed 15-block
    strict build and the 341-block candidate took 46.9839 and 46.4992 s,
    then 46.3437 for the candidate and 46.1918 s for the installed build.
    Medians were 46.5879 and 46.4214 s. The candidate saved 0.36%
    at the median but lost the reverse pair. The busiest thread spent
    0.141 to 0.179 s waiting for CPU time across these four runs.
    No reliable gain over the installed build. No deployment.
  - All four timed standard runs matched the same reference. Four-player
    through field 11000 took 86.1767 s and matched 111 RAM and GX pairs
    and 2,072 player samples. No skipped fields or interpreted instructions.
    Guest steps, nested calls, draws and vertex totals matched on both
    routes. Moving 661,644,363 standard instructions from compiled blocks
    to SDK helpers has not closed the gap to the 21.14 s goal.
- **2026-12-30, Codex, thread wakeup and transfer records.**
  - Added 14 wakeup blocks, ten controller ring blocks and eight
    IPC vector blocks. The Rust records hold only the fields for the
    current operation. Thread selection, mask changes, cache service
    and devices remain separate. A store through the old queue tail
    that could redirect the next pointer declines before any write.
    The IPC code checks where a partial pointer store will redirect
    the next read, including through RAM mirrors.
  - With each local recording the new tests compared 2,048 states
    and 13 late faults against single stepping, including a retry
    after every fault. All 106 SDK tests passed with the standard
    input. Four-player passed 25 CPU, 19 memory, 501 OS tests and
    the two optional OS tests. No skipped tests after the second pass.
  - Strict SDK release, muted and unpaced, same seed and 16,630
    variants. Standard and four-player 1-1 matched all 209 RAM and GX
    checkpoint pairs, 2,495 player samples, guest steps, nested calls,
    draws and vertices. No skipped fields or interpreter fallback.
    This moved 28,170,271 and 63,956,506 instructions from generated
    code to checked Rust helpers. It does not remove live guest RAM
    or establish coverage of other inputs.
  - Next inspect scheduler selection and AX parameter synchronization.
    The residual profiles attribute 26,001,388 and 26,709,048 standard
    instructions to these ranges, 33,225,446 and 33,258,065 with four
    players. The address ranges are inferred.
  - Untuned x86-64-v3 release with local tables, standard to field
    9700. In run order, emulation seconds were 75.1200 at 309 blocks,
    83.3012 and 113.4576 at 341, then 107.7832 at 309. Median rose
    from 91.4516 to 98.3794 s (7.58%). Both comparisons were slower.
    Host load varied, including a concurrent compiler. Four-player
    verification through field 11000 took 138.2826 s.
  - Isolated the 32 additions in one executable using the release
    dispatcher, synthetic RAM and recorded visit counts. Compared
    compiled and native CPU states and totals. With 16 alternating
    pairs after warmup, median standard time was 89.995 versus
    88.222 ms (native won 15), four-player 201.782 versus 202.510 ms
    (native won nine). This does not reproduce the seconds of extra
    time seen between processes. Keep the opt-in SDK coverage. No
    deployment or overall speed claim. The 21.14 s target remains open.
- **2026-12-30, Codex, cached branch status and E1 callback frames.**
  - The block cache keeps the final branch flag with the length and
    returns the validated slot. A second-page patch through a RAM
    mirror and a new stop both changed where execution polled in the
    regression test. The FPU-disabled path still checks its first word.
    In 20 alternating synthetic pairs with 512 starts, the median
    compiled call went from 28.43 to 20.99 ns, native from 28.11 to
    20.72 ns and decoded from 24.94 to 18.20 ns.
  - Added 20 member dispatch and argument blocks, seven GKI pool
    blocks and three event blocks. The temporary argument record
    preserves overlapping stores. A callback may sleep, so each
    transfer still ends at the original call. Tests caught a missing
    linked-call count. They now compare calls, exceptions and time
    base reads alongside the CPU snapshot and watched RAM.
  - Standard profile passed 94 SDK tests. Four-player passed 25 CPU,
    19 memory and 489 OS tests. The two optional tests passed separately.
    No new formatting or doc lint findings.
  - Same 16,630 variants, muted, strict, unpaced and isolated saves.
    Standard and four-player 1-1 matched 98 and 111 RAM and GX pairs,
    423 and 2,072 player samples and all work counters. No skips or
    interpretation. Native helpers handled 119,923,950 and 151,864,493
    additional instructions. Generated code still ran 706,368,270
    and 1,095,424,835 instructions.
  - Separately tried moving the dirty-local flush out of the common
    runtime call path, with and without forced inlining. In 24 rotated
    synthetic trials the two versions won only 13 word-call comparisons
    each and lost 17 and 18 dirty-local comparisons. Dropped both.
  - The native message queue owns its words and two wait IDs, but the
    live RAM queue still exposes guest buffers, lists and rescheduling.
    A native queue cannot take ownership until every producer, consumer
    and state restore sees the same queue. Do not cache it between calls.
  - Untrained x86-64-v3 release, emulation time through field 9700.
    With 309 SDK blocks alone the two runs took 96.4741 and 71.7691 s.
    Reusing the slot and branch flag took 94.5427 and 71.1419 s. The medians
    were 84.1216 and 82.8423 s, 1.52% less time with the cache. Both
    orders favored it, but the host varied more than this difference.
    The earlier 279-block control took 82.2641 and 98.9988 s,
    median 90.6315 s. Against that control the 309-block changes
    lost the first comparison and won the second. Compiler and
    rendering jobs ran on the same host. This does not establish
    a speedup over the installed profile-guided release.
    The busiest thread waited 10.74 and 0.68 s across the two runs
    without the cache change, versus 5.52 and 0.88 s with it. The
    four-player verification took 163.45 s during a concurrent build.
- **2026-12-30, Codex, Linux profile-guided SDK release at `323f72a9`.**
  - Used x86-64-v3 with panic unwinding. Trained in strict mode from
    fields 3600 and 7600 for 240 and 360 additional fields. Both
    sections matched their control instruction totals and nested calls.
    The optimized binary matched all 13 and 73 RAM and GX pairs from
    those snapshots. Only uninterrupted runs from boot count below.
  - Muted headless 1-1 through field 9700, same save and inputs.
    In run order the installed strict build took 50.3799 s, regular
    51.0868 s, the strict candidate 68.4381 and 50.7434 s, regular
    48.9839 s and installed strict 46.9550 s. The first candidate
    spent 27.642 s on fields 0-3599 versus 17.232 s on the repeat.
    The game thread spent 5.102 s queued on the first run and
    0.399 s on the second. The difference explains only part of
    the spread. The candidate lost both pairs against
    each installed build. The untrained comparison below does not
    establish an improvement over either installed release.
    No binaries or launchers were replaced. The 5x target is 21.14 s.
  - All six standard runs matched the 98 RAM and GX checkpoint
    pairs and 423 player samples. The four-player candidate matched
    111 pairs and 2,072 player samples through field 11000 in 93.43 s.
    No skipped fields or changes to guest steps, nested calls, draws
    or vertex totals. Both strict routes used zero interpretation.
    For the next comparison, train from boot like the installed
    strict release and repeat with the same training on both sides.
  - Of the remaining standard generated instructions, the multiword
    blocks in the three common, execute and draw callback ranges
    accounted for 50,069,356, 26,673,738 and 26,673,738. The same
    ranges accounted for 57,340,042, 30,343,992 and 30,343,992 with
    four players. Keep the existing exclusions for calls that can
    sleep. Check argument transfers inside each block without moving
    any call, interrupt poll or scheduler boundary.
- **2026-12-30, Codex, checked dispatch and SDK queue records.**
  - Added 72 checked E1 blocks. Fourteen handle ACL queue fields,
    29 handle GKI buffer allocation and release, six read mailboxes
    and 23 handle alarm lists. Header and queue fields live for one
    block. Guest RAM remains authoritative. The other 19 alarm
    variants still use generated code for calls and special registers.
  - Cached dispatch now resolves only unbound slots and single steps.
    It checks the session and the first strict miss before using a
    cached target. The scalar memory path inlines the guest access
    helper and moves the saturated counter check off the hot path.
    Runaway reads still stop before dirty locals flush.
  - Linux release, 16,630 local variants, strict SDK, muted, unpaced,
    same seed. Standard 1-1 to field 9700 took 72.7450 s before,
    69.2148 and 70.1039 s after, then 74.9501 s before. Median
    emulation time fell from 73.8476 to 69.6593 s (5.67%). Field
    7905 went from 93.19 and 91.36 ms to 83.72 and 82.43 ms.
    Both releases were built without compiler training.
  - Standard and four-player replays matched 98 and 111 RAM and GX
    checkpoint pairs, 423 and 2,072 player samples, instruction and
    nested call counts, draws and vertices, with no skipped fields.
    The new blocks moved 118,720,791 and 161,068,699 instructions
    from generated code to SDK helpers. Another 826,292,220 and
    1,247,289,328 still ran in generated code. Neither replay used
    the interpreter. The full 5x throughput goal remains open.
  - Passed 87 SDK tests with the standard recording and 525 CPU,
    memory and OS tests with the four-player recording. Both optional
    OS tests passed separately. All 9,817 guest-memory tests passed.
    No new formatting or documentation diagnostics.
- **2026-12-30, Codex, E1 interrupts, controllers and register saves.**
  - Added 74 checked blocks for GKI critical sections and message
    sends, interrupt dispatch and WPAD. Message headers, mailbox
    addresses, controller state and counters live for a single block.
    Calls, polling and device access retain their original boundaries.
    Save and restore helpers check every instruction field for the
    r14 through r27 entries. Both recordings use 26 of 28 variants.
    Saves to tracked RAM preserve the order of individual stores.
  - Calls of up to eight integer words can skip building a full ABI
    layout. Floats, pairs and spilled arguments retain the original
    path. Three focused call tests and all 9,816 guest-memory tests
    passed. All 66 SDK tests passed with the standard recording.
    With four-player input, all 502 CPU, memory and HLE tests passed.
    Both optional HLE tests also passed with local data.
  - With the same 16,630 local variants, strict SDK runs moved
    152,302,413 standard and 268,916,319 four-player instructions
    from generated code to native helpers. Generated code still ran
    945,013,011 and 1,408,358,027 instructions. Neither recording used
    the interpreter. Other inputs may need more compiled variants.
  - Muted standard through field 9700 and four-player through 11000
    matched all 98 and 111 RAM and GX pairs, 423 and 2,072 player
    samples, guest steps, nested calls, draws and vertices. No skips.
    The four-player check took 187.75 s of emulation.
  - Compared untrained Linux releases in both orders with the same
    save, input and tables. Standard emulation seconds through field
    9700 were 130.9064 control, 113.2994 new, 116.6698 new and
    107.1410 control. The median fell from 119.0237 to 114.9846 s,
    but the pairs split under changing host load. No reliable speed
    gain established. These opt-in strict runs are a separate series
    from the 45.485 s profile-guided result. The 21.14 s target
    remains open. No change to the installed release or launchers.
  - A separate strict standard replay with CPU sampling also matched
    all checkpoints and work counts. Of 91.394 sampled seconds on the
    emulation thread, graphics verification used 14.280 in
    `Output::digest` alone. This runs only with `--hash-gx`. Exclusive
    samples in the word read and write closures of `access_guest_memory`
    were 5.054 and 2.812 s. `Cpu::run_block` accounted for 14.990 s
    including its callees. The next experiments target scalar accesses
    and cached dispatch without changing verification.
- **2026-12-30, Codex, matrix transfer experiment.**
  - Kept the scalar implementation of `psmtx_concat` at `a5b1b906`.
    A prototype batched cached RAM reads after the first loan and
    reused the array store for twelve results. In 35 paired synthetic
    batches of 30,000 calls the median dropped from 264 to 139 ns per
    call. All 2,560 differential cases matched, including 768 faults.
  - Linux release, strict SDK, identical seed, muted and unpaced.
    Standard 1-1 emulation seconds for the scalar code were 75.31,
    71.03 and 74.14 (median 74.14). The prototype took 83.08, 80.76
    and 84.31 (median 83.08). Four-player took 153.92 and 151.52
    respectively. Host load varied. The full standard replay showed no
    reliable gain, so the prototype was dropped. Both builds matched all
    RAM and GX pairs, player samples, guest steps, nested calls, draws
    and vertices, with zero interpreter fallback and no skipped fields.
  - Three regression tests cover overlapping output, float payloads,
    dirty locals, charged reads, access limits and partial bank faults.
    The 9,814 guest-memory tests passed with the retained implementation.
  - After removing the 107 selectors from the recordings, the inferred
    GKI mask pair had three multistep variants covering 40,840,758 and
    61,715,682 instructions. GKI message send had 15, OS interrupt
    dispatch 38 and WPAD management 101. Inspect device and polling
    boundaries before changing any of these paths.
- **2026-12-30, Codex, checked E1 SDK operations.**
  - Added 17 signed division, 28 streaming LZ, 30 mutex and seven context
    blocks. The Rust records for signs, copy state, lock links, priorities
    and saved control registers last one block. Registers and guest RAM
    remain authoritative across interrupts, scheduling and fallback.
  - With the same 16,630 local variants, strict SDK release runs moved
    228,977,816 standard and 296,175,848 four-player instructions from the
    generated code to these helpers. The generated blocks still executed
    1,097,315,424 and 1,677,274,346 instructions. Both inputs retired zero
    interpreted instructions. This covers the two recordings only.
  - Muted standard through field 9700 and four-player through 11000 matched
    98 and 111 RAM and GX pairs, 423 and 2,072 player samples, step and
    nested call counts, draws and vertices. Neither skipped fields.
    All 44 direct SDK tests passed with the standard profile. The four-player
    profile passed the CPU, memory and HLE suites (480 tests). Both optional
    HLE tests passed separately.
  - Untrained Linux release, standard 1-1, control / SDK / SDK / control
    emulation seconds: 89.97, 75.31, 71.03, 71.17. Other host work varied.
    The four-player control ran during compilation, for correctness only.
    Neither installed launcher changed.
- **2026-12-30, Codex, E1 runtime reference measurements.**
  - Recorded muted standard and four-player replays from the same save
    through fields 9700 and 11000. No skips. The recordings contain
    98 and 111 RAM and GX pairs and 423 and 2,072 player samples.
    Combining 16,359 and 16,557 variants gave 16,630 local blocks.
    Applying the 25 selectors at `ace8b308` to the recorded variants
    gave 526,842,684 and 689,671,784 eligible instructions. A live RAM
    check can still decline an eligible block.
  - Excluding those selectors and single steps, the standard recording
    has 56,221,050 instructions in the signed division range, 57,837,241
    in streaming LZ, 77,605,656 in the two mutex ranges and 37,314,204
    in context loading. Ranges are inferred from the E1 name table.
  - Separately sampled the regular release on the standard input with
    hashing off. Player samples, guest step count, nested call counts
    and vertices matched the recording. Of 46.232 sampled CPU seconds
    on the emulation thread, exclusive times including inlined code
    were 7.185 in `call_registers`, 6.965 in `run_field` and 3.422 in
    `run_in_place`. Vertex reads and transforms ran on other threads.
    These are CPU samples, not a paired wall-time result.
- **2026-12-30, Codex, native integer copies.**
  - Six loop entries and four 16-byte blocks now use native Rust.
    Each group reads all four words before the first store, preserves
    store order and returns at the original branch. A partial RAM range
    declines before any write. The tests cover 400 comparisons with
    single steps, including overlapping RAM mirrors and counter wrap.
  - On Linux, an isolated release benchmark replayed the ten block
    frequencies from standard 1-1 with synthetic disjoint buffers.
    The median of six runs for 1,589,240 calls fell from 48.28 ms to
    40.41 ms. This measures only the copy blocks and dispatch.
  - The muted Linux quick build used 16,359 local variants in strict
    SDK mode. Standard 1-1 matched 98 RAM and GX pairs, 423 player
    samples, 2,103,819,601 steps and the reference nested call counts.
    Native SDK blocks handled 526,842,684 instructions (+13,549,122),
    generated blocks handled 1,326,293,240 and the interpreter handled
    zero. The quick build took 88.05 s versus 60.97 s for the installed
    release recording, with different compiler profiles and dispatch
    modes. No overall speedup established. No install or four-player
    run this time. Passed 458 unit tests and both opt-in OS tests.
- **2026-12-30, Codex, direct release and four-player coverage.**
  - Built `da53e7ff` on Linux. With the original direct tables,
    `scripts/1-1-4p.press` reached 271 more variants at 262 starts and
    interpreted 3,000,697 instructions. Both modes matched on all 111
    RAM and GX hash pairs and 2,072 player samples. Repeating
    `--direct-profile` with the standard recording and the four-player
    misses gave 16,630 variants at 16,551 starts. Generated files
    reproduced byte for byte. Keep them and both recordings local.
  - Trained the compiler from boot on the uninterrupted muted standard
    replay. Excluded a run with save states at fields 3600 and 7600
    because its RAM and GX hashes first differed at field 3700.
    With the merged release and strict mode, the standard run matched
    all 98 pairs and 423 player samples through field 9700. Four-player
    matched all 111 pairs and 2,072 samples through field 11000. It ran
    2,001,722,231 instructions in compiled blocks and 661,399,747 in
    native SDK helpers. Both runs had zero interpreter fallback and
    matched the regular build's guest steps and nested call counts.
    The separate single-step boot test still stopped at `0x800041C0`.
  - Installed `Play-Direct.sh` beside `Play.sh`. It uses the local
    SDK release and allows fallback on unrecorded code unless
    `NSMBW_NO_INTERPRETER=1` is set. The installed default direct run
    also matched all standard checkpoints with zero fallback.
    Muted headless emulation times in seconds were 60.15 regular,
    69.91 strict, 73.87 direct and 84.25 regular on the standard
    replay. Four-player took 158.04 regular and 162.84 strict. Other
    host work varied. These runs do not establish a speedup.
- **2026-12-30, Codex, native SDK blocks and fallback counts.**
  - `tools/direct_profile.py` counted 333,216,594 block and single-step
    visits on E1 1-1. Both rankings conserved 1,853,135,924 instructions.
    The trace mapped to 2,283 named ranges with 194 unresolved PCs
    (29,439,660 instructions). Names within inferred ranges are estimates.
  - Helpers use typed member descriptors and voice slots, read live RAM,
    and leave cycles and branches to the dispatcher. On a declined access
    the checked compiled block runs. Optional matrix operations that would
    interpret arithmetic outside the dispatcher decline in direct sessions.
  - Strict SDK replay through field 9700 matched the installed build on
    98 RAM and GX hash pairs, 423 player samples, 2,103,819,601 guest
    steps and 270,797,783 direct nested calls out of 314,905,048. The new
    helpers handled 513,293,562 instructions in 52,190,173 visits. Generated
    blocks handled 1,339,842,362. The interpreter profile had no rows.
    Coverage is specific to that input. The separate boot diagnostic stopped
    at its first missing single step with zero interpreted instructions.
  - All 15 blocks matched single steps on 128 synthetic inputs each.
    Passed 455 CPU, memory and OS unit tests, both opt-in OS checks, 183
    frontend tests, 26 Python tests and 13 Node tests. The three opt-in
    GPU tests were outside this CPU change. The ignored CPU speed fixture
    still has the pre-existing FPU issue noted below.
- **2026-12-30, Codex, checked direct-mode dispatch.**
  - Added per-thread recording and strict stops at the common block
    and single-step paths. A compiled binding expires on code writes,
    new hook boundaries and session changes. Nested calls use the same
    guards. Existing whole-function generation remains separate.
  - Recording and the installed build matched on 98 RAM and GX pairs,
    423 player samples, 2,103,819,601 guest steps and the direct nested
    counts. With empty tables strict mode stopped at `0x80004050` with
    no interpreted instructions. Both normally ignored OS tests passed.
    The ignored CPU speed test hit the disabled FPU vector on both
    `6763ea56` and this tree. Its fixture and the CPU defaults are unchanged.
  - Recompiled all 16,359 variants. Strict 1-1 matched the same checks
    with 1,853,135,924 compiled instructions and zero interpreter fallbacks.
    Compiled blocks still use guest registers and shared instruction helpers.
    Standalone `--boot` with these tables retired one compiled instruction
    and stopped at its first missing single step, `0x800041C0`.
  - A single release binary took 89.68 s strict and 82.26 s without
    direct compilation in consecutive runs with other host work active.
    Keep this opt-in. Neither run establishes a speedup.
- **2026-12-30, Codex, graphics gather queue experiment.**
  - Added a test that starts each width at every byte offset in a
    burst. It checks both address forms, the unflushed tail, byte
    order, wrap and the CP link bit when each burst completes.
    Passed before and after splitting the write path.
  - Checked the FIFO before normalizing other devices and moved
    burst publication out of partial writes. A page comparison
    selected the same 16 FIFO pages out of 1,048,576. Compiled
    word stores fell from 262 to 138 instructions in the scalar
    slow path. Both training sections matched 13 and 73 pairs,
    14,628,352 device writes, 14,551,097 FIFO writes, 1,305,724
    bursts, 19,313,177 adapter calls and 208,307,885 scalar accesses.
  - Won three of eight short comparisons and three of five full
    pairs in both orders. Direct 1-1 emulation times in seconds
    were 46.513, 49.378, 47.919, 47.199, 45.705 for the installed
    release and 46.086, 47.127, 47.850, 47.629, 46.760 for the
    candidate. The median fell just 0.15%. Median field time rose
    from 5.178 to 5.189 ms. Both medians had 33 fields over
    16.67 ms. All ten runs matched 98 RAM and GX pairs, 423
    player samples and all work counts with no skips.
  - Kept the simpler runtime. All 149 hardware tests passed.
    The wider suites passed 10,877 with eight ignored on both
    versions. All 13 Node tests and source integrity passed.
    No new formatting or doc-lint diagnostics.
  - In the installed profile, six thread-local memory helpers
    each had 15 different accessor targets across codegen units,
    accounting for 208,244,630 calls. A shared key that keeps
    each thread isolated remains an untested idea.
- **2026-12-30, Codex, scalar access to devices and locked cache.**
  - A failed fixed-width RAM lookup already rules out a valid bank
    access. Share the remaining checks with range translation.
    Confirmed in the release disassembly that all three scalar
    write widths lost their second bank lookup. Word stores
    dropped from 274 to 262 instructions in the compiled function.
  - The new port test passed on both versions, including mirrors,
    byte ordering, locked cache, unsupported widths and faults.
    All 30 guest memory tests and 10,876 tests in the wider Rust
    suites passed (eight ignored). All 13 Node tests, source
    integrity and `cargo check -p ppc-recomp` passed. No new
    rustfmt or documentation diagnostics.
  - Both training sections matched all 13 and 73 checkpoint pairs.
    Counted the same 19,313,177 calls across 4,054 adapters and
    208,307,885 scalar platform accesses. Both builds made
    14,628,352 hardware writes. Of these, 14,551,097 went to the
    gather pipe and completed 1,305,724 bursts.
  - Short runs without hashes split three wins to five, combined
    time down 0.012%. Muted direct 1-1 to field 9700 in both
    orders. Control 45.605, 45.662, 46.164 s. Candidate 47.156,
    45.475, 45.485 s. The median fell 0.39% with overlapping
    ranges. Median field time fell from 5.094 to 5.081 ms,
    p99 rose from 7.504 to 7.683 ms and both medians had 32
    fields over 16.67 ms. Median GX wait fell from 0.922 to
    0.799 s. Kept the smaller path. Timing benefit uncertain.
  - All six matched 98 RAM and GX pairs, 423 player samples,
    2,103,819,601 instructions, native counters, 52,800,233
    draws and 368,748,564 vertices with no skips. Installed
    the tested file and matched 73 more pairs and 31 player
    samples. Both launch scripts stayed unchanged.
- **2026-12-30, Codex, decoded operation storage.**
  - A separate diagnostic run matched all 98 RAM and GX pairs.
    Of 333,216,594 block lookups, 909,569 rebuilt blocks, including
    890,829 conflicts. No page-generation mismatch was observed
    in this replay. Of 1,852,637,171 instructions in complete
    blocks, 688,066,980 prefix and 311,543,314 final instructions
    used inline handlers.
  - Simulated direct indexing by 17 word bits reduced address-only
    misses from 905,482 to 154,271. The real change reduced builds
    from 66,266 to 15,807 in the two training sections. Measured
    the same 20,372,226 lookups with the same LLVM counter layout.
    It won only two of eight alternating short runs. Full emulation
    took 45.903 s against 45.810 s with the installed table.
    The candidate matched all 98 pairs. Restored the 16-bit index.
  - Aligned decoded entries to four bytes. The word stays aligned
    and the handler is copied by value. Confirmed the stride in
    the compiler output changed from 16 to 12 bytes on x86-64.
    This saves 8 MiB at 2,097,152 entries. No change to the
    16-byte lookup slots, page checks, FPU fallback or fault paths.
  - New test compared CPU snapshots against stepping all 32
    suffixes of a mixed block twice, before and after the change.
    All 12 block tests passed. Wider Rust suites passed 10,875
    tests with eight ignored. The 13 Node tests, source integrity
    and `cargo check -p ppc-recomp` passed. No new rustfmt or
    doc-lint findings. The separate ignored `guest-cpu` speed
    test failed on the unchanged control. Its FP loop starts with
    the FPU off and traps to 0x800, where it finds word zero.
    A temporary probe reproduced the trap and matched 40,000
    instructions against stepping with the FPU enabled. Left the
    existing benchmark intact.
  - Both training sections matched the 13 and 73 hash pairs,
    19,313,177 calls across 4,054 measured adapters, 208,307,885
    scalar platform accesses and 66,266 block builds. Won three
    of eight short comparisons without hashes. Their combined
    time rose 0.14%. Muted direct 1-1 to field 9700 with the
    compiler idle, both run orders. The previous release took
    45.639, 45.567 and 47.132 s. The new one took 45.281, 45.537
    and 45.517 s. Median emulation time fell 0.27%, small compared
    with the spread. Median field time fell from 5.094 to 5.087 ms,
    p99 from 7.514 to 7.458 ms and fields over 16.67 ms from
    32 to 31. GX wait rose from 0.808 to 0.975 s. Total field
    intervals with verification fell from 62.507 to 62.402 s.
  - All six matched 98 RAM and GX pairs, 423 player samples,
    2,103,819,601 instructions, native counters, 52,800,233 draws
    and 368,748,564 vertices. No skips. Kept the smaller layout.
    The installed binary matched the tested file and passed 73
    more pairs and 31 player samples. Launch scripts unchanged.
    The fivefold target still requires removing 24.376 s.
  - Sampled the installed build without hashes, with the same
    player samples, instructions and work totals. Of 47.239 CPU
    seconds on the emulation thread, 7.579 were in `run_field`,
    7.046 in `call_registers` and 3.411 in `run_in_place`. Slow
    scalar stores in `guest-mem` took 1.520 s across widths
    4, 1 and 2, including inlined device handling. Next measure
    repeated bank checks and gather-pipe writes.
- **2026-12-30, Codex, decoded integer multiply and shift.**
  - Select plain `mullw` and `srawi` once when decoding. Keep
    the generic interpreter for record and overflow-enabled
    forms. The immediate shift sets carry when a negative input
    loses any nonzero bit. The main block loop is unchanged.
  - A regression compared 1,904 cases with single steps on both
    versions, including every shift distance, register aliasing,
    XER state and flag-setting forms. A separate temporary harness
    exercised all register combinations with 16 input sets per
    encoding. All 1,048,576 comparisons against `interp::op31`
    agreed on integer registers, XER and CR.
  - All 11 block tests and the wider Rust suites passed (10,874
    passed, eight ignored). The 13 Node tests, source integrity
    and `cargo check -p ppc-recomp` passed. No new rustfmt or
    doc-lint findings. Both training sections matched 13 and 73
    RAM and GX pairs. All 19,313,177 calls across 4,054 measured
    adapters and 208,307,885 scalar platform accesses matched.
    Calls to the general opcode 31 handler across both block
    sites fell from 13,167,866 to 6,294,967.
  - Won seven of eight alternating short comparisons with hashing
    off. Medians in ms for 241 fields from 3600 and 7600 were
    1234.82 to 1227.13 and 1208.14 to 1202.16. Full muted direct
    1-1 to 9700 on Linux with the compiler idle, both run orders.
    The `6f76fdb4` release took 45.970, 45.928 and 46.021 s.
    The new release took 45.692, 45.812 and 45.461 s. The median
    fell 0.60%. Median field time fell from 5.140 to 5.106 ms
    and p99 from 7.553 to 7.449 ms. Fields over 16.67 ms fell
    from 33 to 31. GX wait rose from 0.833 to 0.838 s. Total
    field intervals with verification fell from 62.883 to 62.595 s.
  - No skips. All 98 RAM and GX pairs, 423 player samples,
    2,103,819,601 instructions, native counts, 52,800,233 draws
    and 368,748,564 vertices matched. The installed binary matched
    the tested file and passed 73 more pairs and 31 player samples
    from field 7600. Both launch scripts stayed byte-identical.
    The median still needs to fall by 24.550 s for fivefold speed.
  - Profiled the installed executable separately with hashing off.
    All other counters and player samples matched. Of 47.776 CPU
    seconds sampled on the emulation thread, the exclusive times
    were 7.739 in `run_field`, 7.053 in `call_registers` and 3.416
    in `run_in_place`. Summing rounded PC samples in the two
    inlined block paths gave about 1.03 s in lookup, 0.67 s
    in checks and setup, and 3.52 s in the prefix loops. These
    include inline handlers. Next measure decoded operation
    storage and cache misses. Keep code generation checks, both
    backing pages, and the FPU-disabled and fault paths intact.
- **2026-12-30, Codex, decoded integer dispatch.**
  - Tried calling `cmpi`, `rlwinm`, plain `or` and plain `add` directly
    in block prefixes. The other forms kept their decoded handlers.
    In the two training sections the indirect call count in this
    loop dropped from 52,190,509 to 33,998,203. Calls at block
    ends, 208,307,885 scalar platform accesses and 19,313,177
    measured adapter calls matched. The 13 and 73 pairs matched.
  - Four alternating pairs in each section without hashes.
    From 3600 the 241-field median rose from 1242.47 to 1284.14 ms.
    From 7600 it rose from 1209.76 to 1246.68 ms. Lost all eight.
    The full run took 47.717 s versus the installed median of 45.988.
    All 98 RAM and GX pairs, 423 player samples, instruction, native,
    draw and vertex counts matched without skips. The compiled
    `run_block` grew from 4,938 to 5,273 bytes. Dropped the change.
  - A new test compares complete CPU snapshots with single steps
    for 60 cases covering flags, overflow and conditional branches.
    It passed on both versions. The trial passed 10,873 Rust tests
    with eight ignored. After restoring the old dispatcher, 51 CPU
    tests passed with one ignored. The 13 Node tests and source
    checks passed. No new formatting or doc-lint diagnostics.
  - The generic opcode 31 handler still took 12,846,746 prefix
    calls and 321,120 calls at block ends. For diagnosis only,
    matched its 224 LLVM counters to the same control flow in a
    separate guest-cpu build, checking the function hash before
    reading switch weights. None of the diagnostic profiles went
    into the release. Of 13,167,866 calls, 3,917,285 selected
    multiply low word (XO9 235) and 2,955,614 selected signed
    immediate shift right (XO 824). Test dedicated handlers for
    those two next. Keep carry, overflow and record behavior.
- **2026-12-30, Codex, guest-local array stores.**
  - Keep the first scalar store to acquire a memory loan. For
    `u32` and `f32` arrays of 12 elements or more, write the rest
    together only in contiguous RAM on a reusable loan. Keep
    per-word access and epoch counts. Use scalar stores for
    dirty locals, code, watches, devices, faults, charged runtimes
    and near the access limit. Continue marking dirty pages.
  - Three tests passed before and after the change. They cover
    both banks, unaligned page crossings, float bits, access
    counters, code and watch generations, overlapping locals,
    runtime reentry and a limit reached partway through a store.
    All 26 platform tests and the wider Rust suites passed
    (10,872 passed, eight ignored). The 13 Node tests and source
    integrity passed. No new formatting or doc-lint diagnostics.
  - Both training sections matched the 13 and 73 RAM and GX
    pairs. The same 4,054 measured adapters made 19,313,177 calls.
    Scalar word stores fell from 77,767,603 to 54,988,812.
    Bulk loops wrote the other 21,878,310 integers and 900,481
    floats. Other scalar access counts matched. Without hashing
    the 241-field medians from 3600 and 7600 fell from 1250.74 to
    1236.92 ms and 1224.85 to 1204.79 ms. Won seven of eight.
  - Full muted direct replay through field 9700 on Linux, compiler
    idle, both run orders. The `8c87e354` control took 46.482,
    46.616 and 46.540 s. The new release took 46.159, 45.941 and
    45.988 s. Median emulation time fell 1.19%. Median field time
    fell from 5.212 to 5.145 ms and p99 from 7.573 to 7.538 ms.
    All six runs had 32 fields over 16.67 ms. Field 7905 rose
    from 56.03 to 56.83 ms. GX wait rose from 0.751 to 0.841 s.
    Field intervals with verification fell from 63.449 to 62.892 s.
  - All 98 RAM and GX pairs, 423 player samples, native counts,
    2,103,819,601 instructions, 52,800,233 draws and 368,748,564
    vertices matched with no skips. The installed executable
    matched the tested release and passed the 73 pairs and 31
    player samples from field 7600. Launch scripts unchanged.
    The fivefold goal still needs 24.846 s off the median.
  - Both compiler profiles showed 5,149,051 calls to the decoded
    `fast::or` handler and 4,993,772 for `fast::cmpi`. Measure their
    share in block prefixes before specializing dispatch.
- **2026-12-30, Codex, access limit profile.**
  - Sampled the installed `8c87e354` release across all 9,701
    fields on Linux with hashing off. Player, instruction, native,
    draw and vertex totals matched the timed replay. No skips.
  - Out of 48.953 sampled CPU seconds on the emulation thread,
    `run_field` used 7.540 itself, `call_registers` used 7.109
    and `run_in_place` used 3.799. The first vector load of the
    entry register snapshot remains a hot site in `call_registers`.
    The host samples at that instruction totaled 0.949 s.
  - Functions with `GuestLocal<` in their name accounted for about
    2.3 exclusive CPU seconds. Array exports for 1,030 words,
    152 words and 12 floats accounted for 0.284, 0.235 and
    0.232 s respectively. These are samples of the whole functions.
    Measure the effect of replacing the scalar store loop for
    ordinary RAM while preserving runtime calls and tracked writes.
- **2026-12-30, Codex, guest access limit.**
  - Check the thread's panic state only when the runtime has used
    its 20,000,000 accesses. In the release the common word read
    no longer loads the panic flag. The limit remains per call.
    Unwind cleanup can count up to that limit, then the counter
    stays saturated and cleanup cannot cause a second limit panic.
    Returning or unwinding restores the caller's counter.
  - A new test ran on both versions. It permits the last store,
    blocks the next before memory changes, unwinds through the
    frame guard and spends the caller's last access after the
    nested panic. All 23 platform tests passed. The wider Rust
    suites passed 10,869 with eight ignored. The 13 Node checks
    and source integrity passed. No new formatting or doc findings.
  - Both training runs matched 13 and 73 RAM and GX pairs. All
    231,086,676 platform loads and stores matched by width, along
    with 19,313,177 calls across 4,054 single-counter adapters.
    From 3600 and 7600 the 241-field medians without hashing fell
    from 1273.83 to 1255.24 ms and from 1254.09 to 1226.89 ms.
    Won eight of eight alternating pairs. The total fell from
    10.119 to 9.934 s (1.83%).
  - Three full direct comparisons used both orders, with the
    compiler idle, the same save and inputs and audio muted.
    Control times were 47.481, 47.384 and 47.247 s. The release
    took 46.461, 46.425 and 46.739 s. Median emulation time fell
    by 1.95%. Median field time was 5.200 vs 5.303 ms and the
    99th percentile was 7.595 vs 7.782 ms. Fields over 16.67 ms
    rose from 32 to 33 and graphics wait from 0.630 to 0.789 s.
    Intervals with verification totaled 63.369 vs 64.320 s.
  - Each run matched all 98 RAM and GX pairs, 423 player samples,
    native counters, 2,103,819,601 instructions, 52,800,233 draws
    and 368,748,564 vertices. No skipped fields. The installed
    executable matched byte for byte and both scripts are unchanged.
    The installed check from 7600 matched 73 RAM and GX pairs
    and 31 player samples. Another 25.319 s must come off the
    median to reach 21.142 s.
- **2026-12-30, Codex, platform memory code layout.**
  - Measured the profile-guided x86-64 Linux build. Counting
    references to the access limit (20,000,000 or its successor)
    in the disassembly gave 38,257 across 13,385 functions, with
    as many as 240 in one. This measures duplication, not execution
    frequency. Tried keeping the generic helper out of line. The
    address, runaway, local, borrow and fault checks are unchanged.
  - All 22 focused platform tests and 10,868 Rust tests across
    the wider suites passed, eight ignored. The 13 Node tests and
    source integrity passed. No new rustfmt or doc-lint findings.
  - Both training sections matched all 13 and 73 RAM and GX pairs.
    The 4,054 single-counter adapters had the same 19,313,177
    calls. All six platform access counts agreed at 231,086,676
    combined. Include 50,283 word and 12,972 byte reads counted
    separately under native hooks by the old compiler profile.
  - The number of compiled copies of the generic access helper
    fell from 93 to six. Limit references fell to 4,693 across
    4,513 functions, at most 13 in any one. The text section
    shrank from 47,182,643 to 43,202,611 bytes (8.4%). The file
    shrank from 101,667,080 to 97,520,024 bytes.
  - Smaller code lost all eight alternating pairs. Median times
    on the sections without hashing rose from 1277.61 to 1325.77 ms
    and 1258.16 to 1301.24 ms. The full replay took 48.908 s
    against a 47.441 s control median. No skipped fields. All
    98 RAM and GX pairs, 423 player samples and remaining work
    counts matched. Dropped the inlining restriction.
- **2026-12-30, Codex, fixed-width cached MEM1.**
  - Tried one unsigned range check for the whole access in cached
    MEM1. Other addresses still use the bank table. A temporary
    harness compared both versions for 4,201,920 lookups across
    1, 2, 4 and 8 bytes. All matched. In 18 shuffled rounds, each
    with 1,048,576 word reads, the median for a chain through
    cached MEM1 fell from 2.481 to 1.817 ns. At a 50% mix with
    other mappings the independent reads rose from 0.812 to 1.065 ns.
  - The two training sections took the new path for 70,695,918
    of 101,699,170 platform word reads. The rest included 28,456,308
    in MEM2. The 13 and 73 RAM and GX checkpoint pairs matched.
    Counts on the same 4,054 adapters totaled 19,313,177 calls.
  - The 18 memory tests passed, including bank edges and mirrors.
    Wider Rust suites passed 10,868 with eight ignored. The 13 Node
    checks and source integrity passed. No new rustfmt or documentation
    diagnostics.
  - Four alternating pairs per section without hashes gave medians
    of 1276.66 to 1289.65 ms from 3600 and 1257.33 to 1270.10 ms
    from 7600. The only win was the first pair. The new build took
    47.621 s through 9700 against the control median of 47.441 s.
    All 98 RAM and GX pairs, 423 player samples, instruction, native,
    draw and vertex counts matched without skips. Dropped the change.
  - Also tested a checked read through the host's flat mapping in
    isolation. At 70% cached MEM1 and 30% cached MEM2 in randomized
    order, dependent reads rose from 2.210 to 2.686 ns. The repeat
    was 2.197 to 2.659. Reading after a store rose from 1.588 to
    2.097 ns and 1.595 to 2.109. Kept the contiguous mapping.
- **2026-12-30, Codex, native lookup cache size.**
  - A temporary meter recorded 1,519,575 slow lookups out of
    138,486,853 successful table searches. Among 268,977,327
    successful nested resolutions, 1,373,579 missed the binding
    cache. The meter matched all 98 RAM and GX pairs.
  - Replayed the observed keys in shadow tables. At 32,768 slots
    the estimates were 348,350 and 292,581 misses. The model uses
    the resolved index or disabled count as a tag. It excludes
    explicit invalidations and cannot model changes in calls from
    one lookup to the other. At the original 8,192 slots it missed
    the actual counts by zero and 198.
  - Timed a release with 32,768 slots, costing up to 960 KiB more
    per system on x86-64. On both training sections combined the
    measured successful nested cache fills fell from 107,037 to
    28,161. Both collision tests and the wider 10,868 Rust tests
    passed, with eight ignored. The 13 Node checks and source
    integrity passed. The 13 and 73 pairs matched, with identical
    counts on 4,054 adapters.
  - Four alternating pairs from each of fields 3600 and 7600
    without hashes gave medians of 1277.04 to 1268.50 ms and
    1255.32 to 1246.53 ms. Larger tables won six of eight. Total
    emulation time fell from 10.121 to 10.064 s (0.56%).
  - Full direct times were 47.375, 47.005 and 47.329 s against
    the control's 47.441, 47.484, 47.488, 47.314 and 47.432 s.
    All 98 RAM and GX pairs, 423 player samples, instructions,
    native counters and draw and vertex totals matched without skips.
    The 0.112 s median difference is within the observed variation.
    Dropped the larger tables and kept the installed dispatch build.
- **2026-12-30, Codex, decoded immediate adds and word stores.**
  - Timed the guest audio callback at `0x801A5C10` in a temporary
    diagnostic build. Its 47,724 calls spanned 369,037,077 guest steps
    but only 1.417 s of the 48.299 s run, including any slice work.
    The diagnostic used the previous training profile, with compiler
    profile mismatches for edited functions. Treat the 2.9% as an
    estimate. All 98 checkpoint pairs and work counts matched.
    Removed the timer. Audio processing remains enabled.
  - In a decoded straight-line prefix, dispatch `addi` and `stw`
    directly to the existing handlers, as for `lwz`. No change to
    the last instruction or to other opcodes. The two training
    sections recorded 52,190,509 indirect prefix calls, down from
    73,305,248. The difference matches all 11,512,644 word stores
    and 9,602,095 immediate adds. Indirect calls at block ends for
    these instructions stayed at 94,507 and 434. All 4,054 sampled
    adapter counts matched, totaling 19,313,177 calls.
  - Checked CPU snapshots, memory and error results against single
    steps for two forms of add, including wraparound and a zero base,
    followed by a store and reload. Targets cover both RAM banks,
    a mirror, an MMIO echo device and an unmapped address. All nine
    block tests passed. The Rust suites passed 10,868 tests with
    eight ignored. All 13 Node checks passed and source integrity
    found nothing. No new rustfmt or documentation diagnostics.
  - Both training runs matched the 13 and 73 RAM and GX pairs.
    In four alternating pairs per section without hashes, median
    emulation fell from 1284.27 to 1278.30 ms from 3600 and from
    1263.84 to 1257.97 ms from 7600. Won seven of eight comparisons.
    Total time in those sections fell by 0.58%.
  - The five full control times in seconds were 47.858, 47.731,
    48.390, 47.690 and 47.954. The new release took 47.441,
    47.484 and 47.488. Median emulation time fell by 0.78%.
    Field intervals totaled 64.406 s at the median, down from 64.774.
    No skips. All 98 RAM and GX pairs, 423 player samples, native
    counters, 2,103,819,601 instructions, 368,748,564 vertices and
    52,800,233 draws matched. The installed executable matched the
    tested file. From 7600 it matched 73 pairs and 31 player samples.
    This is 2.226x the 105.709 s baseline and 2.032x the 96.505 s
    rerun. Another 26.342 s is needed for fivefold throughput.
  - For the 801,346 floating-point results in the two training
    profiles, simulated lookup over 908 generated registrations
    took about 5 ns grouped or 18 ns mixed, versus about 1 ns with
    an extra 768 KiB table. The order used link addresses and the
    mixed test included misses. Left registration alone.
  - A separate run of the installed code without hashes under the
    host profiler matched player, instruction, native and GX totals.
    The emulation thread used 50.205 CPU seconds. Its largest
    exclusive shares were `run_field` (15.77%), `call_registers`
    (14.74%) and `run_in_place` (7.37%). Sampling pointed to the
    nested binding table and binary search over registered bodies.
    Measure conflicts in the two hint tables before changing them.
- **2026-12-30, Codex, short register arguments.**
  - Temporary counters on the control counted 261,526,464 calls to
    `call_in_place` through field 9700. Of these, 83,538,876 took
    one integer word and 79,400,201 took two. 234,884,139 took
    no floating-point arguments. The counter build reproduced the
    98 RAM and GX pairs and the work totals. Timings below exclude it.
  - Compared eight ways to set the live arguments. All 147,456
    synthetic entry and restore cases matched. With lengths sampled
    from the observed transitions, the first and last fixed-width
    stores took 9.92 and 9.86 ns per call in two trials, versus
    12.61 and 12.51 ns with a variable-length copy. Overlapping
    stores write the same word. No source or destination padding
    is read or written. The variant kept one integer snapshot.
  - Added a test of all 81 integer and floating-point length pairs,
    including the inactive paired lanes, and both overlength errors.
    All 24 nested tests passed. Wider Rust suites passed 10,867 tests
    with eight already ignored. The 13 Node tests and source integrity
    checks passed. No new formatting or documentation diagnostics.
    Training matched all 13 and 73 checkpoint pairs. The 4,054
    adapters with a single active counter recorded 19,313,177 calls.
  - The release removed three memcpy sites from `call_registers`,
    increasing its size from 36,901 to 37,302 bytes. It won five
    of eight alternating short comparisons, 0.34% in total.
    Full direct runs in seconds were 47.858, 47.731 and 48.390
    for the control and 47.434, 47.918 and 47.738 for the variant.
    All six runs matched the same 98 checkpoint pairs, 423 player
    samples, 2,103,819,601 instructions, body counts and GX totals.
    Kept the test and dropped the more complex copy. The 0.120 s
    median reduction was smaller than variation in either series.
  - The 47,724 calls at `0x801A5C10` spanned 369,037,077 guest
    steps including slice work. Measure host time separately.
    The profile of the two training sections counted 11,512,644
    indirect word stores and 9,602,095 indirect immediate adds
    in decoded block prefixes. Test their existing checked handlers
    at the dispatch site with the installed release as control.
- **2026-12-30, Codex, nested entry register copy.**
  - Isolated the general register snapshot from the earlier ABI
    experiment. Copied the caller's integer registers before setting
    the callee's stack and arguments. Filled the entry array and the
    live arguments independently. Kept the original return path,
    panic recovery, guest fallback and floating point behavior.
  - A synthetic test covered zero through eight arguments. It checked
    the entry stack, unused arguments, r11, r3 and r4 results, all
    caller registers on return, and exactly nine nested calls.
    All 24 nested tests passed. The wider suites passed 10,867 Rust
    tests with eight ignored, plus all 13 Node checks. The training
    sections matched 13 and 73 RAM and GX pairs. The 4,054 measured
    adapters still accounted for 19,313,177 calls.
  - The release was slower in all eight alternating comparisons,
    even though the standalone copy was faster. For 241 fields from
    3600, the median went from 1283.80 to 1306.73 ms. From 7600
    it went from 1259.76 to 1290.63 ms. Total time rose 2.24%.
    The x86-64 release showed two calls to memcpy before the adapter
    where the installed version made one. The compiled
    `call_registers` grew from 36,901 to 38,216 bytes. Its stack
    reservation grew from 1,528 to 1,800 bytes. These observations
    do not isolate a single cause.
  - The full 1-1 run took 48.743 s with all 98 RAM and GX pairs,
    423 player samples, instruction totals and native counts intact.
    Dropped the experiment. Checked the installed executable against
    the tested release from `f83945b4` and both scripts again.
    The installed median of 47.706 s leaves 26.565 s to remove
    for the fivefold goal. Next test fixed-size copies in
    `System::set_call_args` for short argument lists. Keep one
    register snapshot and verify the emitted code and replay.
- **2026-12-30, Codex, direct dispatch.**
  - The same registered address was resolved twice in the field loop
    and twice when resuming a nested guest call. A filter hit for a
    special address can short-circuit the first nested check. Counted
    both lookups at a normal address with a test-only counter.
  - Passing the selection to the dispatcher cut both counts from two
    to one. Replacing the function between calls changed its result
    from 42 to 43 as expected. Lockstep still checks for a body after
    returning from a pending call. No selection survives a block.
  - The focused test failed on the old path and passed on the new one.
    Rust suites passed 10,867 with eight ignored. All 13 adapter and
    batch tests passed. Both training sections matched their 13 and
    73 hash pairs. Counted 19,313,177 calls across 4,054 adapters.
  - In four alternating pairs per section with hashing off, the
    median from field 3600 was 1278.59 ms for the installed build
    and 1278.55 ms for the candidate. From 7600 it was 1264.05
    and 1258.87 ms. The candidate won five of eight and saved
    0.20% in total. The full replay ran in both orders.
    The candidate took 47.597 and 47.303 seconds against 47.473
    and 47.824 for the installed version. All 98 RAM and GX pairs,
    423 player samples, instruction totals and work counts matched.
    Each build won one pair. The candidate saved 0.42% in aggregate
    but the timing ranges overlapped, so kept the simpler dispatcher.
  - Isolated just the register copy in a standalone Rust benchmark.
    Varied the order of four implementations across 16 rounds of
    1,048,576 calls each. Two runs checked 73,728 entry and restore
    cases each for arities zero through eight. Mixed medians in ns
    were 12.26 and 12.25 for taking a snapshot after writing the
    arguments. Staging the whole register file took 16.29 and 16.32.
    Writing the arguments separately to the live and entry arrays
    took 9.24 and 9.29. These timings exclude the rest of dispatch.
- **2026-12-30, Codex, RAM ranges and nested bindings.**
  - Tested each change alone and together against `132ec6ed`.
    Reusing the bank table for variable lengths matched 4,179,774
    lookups. Across 24 samples the median MEM1 lookup fell from
    3.48 to 1.99 ns. Packing a nested binding into 16 bytes halved
    the cache size on x86-64. For 8,192 active entries the median
    synthetic lookup fell from 1.89 to 1.80 ns. Oversized disabled
    sets fell back to ordinary resolution.
  - All three variants matched the 13 and 73 training pairs. The
    4,054 active single-counter adapters had the same 19,313,177
    calls. The busiest had 338,155 calls (1.75%). Rust tests passed
    10,866 for each single change and 10,867 together, eight ignored.
  - Rotated all four releases through each position once from each
    saved field, 3600 and 7600. Eight 241-field runs per release
    without hashes totaled 10.180 s for the control, 10.153 s for
    ranges, 10.273 s for compact bindings and 10.251 s for both.
    Compact bindings lost all eight against the control and the
    combination lost seven. Their full runs took 48.156 and 47.854 s.
    Dropped the smaller cache.
  - Full direct 1-1 pairs ran in both orders, with no build running.
    Control times in seconds were 47.772, 47.724 and 48.007. Ranges
    took 47.852, 47.398 and 47.706. Ranges won two of three, with a
    median 0.14% lower. That difference is within the observed spread.
    Kept the shared table and boundary checks. Each run matched all
    98 RAM and GX hash pairs, 423 player samples, 2,103,819,601 guest
    instructions, native counters, 52,800,233 draws and 368,748,564
    vertices. All 9,701 fields ran without skips.
  - Installed the range build on Linux. The executable matched the
    tested file byte for byte. Both scripts are unchanged. The muted
    check from field 7600 matched 73 hash pairs and 31 player samples.
    All 13 adapter and batch checks passed. Source integrity found
    no issues. No new rustfmt or documentation diagnostics.
  - Profiled the installed executable over the same replay with
    no compiler running. Omitted hashing during sampling. Instructions,
    body and draw counts and player samples matched. Of 50.328 CPU
    seconds on the emulation thread, exclusive samples attributed
    14.88% to `call_registers`, 14.56% to `run_field` and 6.47% to
    `run_in_place`. The first load in the integer register snapshot
    was the largest single sample site in `call_registers`. The
    decoder used 10.968 CPU seconds and the transform worker used
    11.611. Worker time overlaps the emulation thread.
  - Next measure the cost of resolving the same PC in the field loop
    and again in `before` through `run_native`. Preserve the recheck
    after lockstep completion and all link, thread and polling checks.
- **2026-12-30, Codex, guest memory scope.**
  - Use an empty context when no memory or runtime is available.
    The first access checks for a runtime. A cached loan no longer
    needs a separate scope check. Borrowing the runtime still drops
    its cached memory and the guard still restores the previous
    context on return or unwind. Added a test for missing access
    both during the loan and after the scope ends.
  - With the compiler idle, 32 samples of four million operations
    each gave medians of 2.992 to 2.757 ns for a word read, 3.483
    to 3.246 ns for a write and 11.796 to 10.155 ns for a call
    into a test runtime. All 17 platform tests and 10,865 tests
    across the affected suites passed, with eight ignored.
  - All 13 and 73 training hash pairs matched. Across both profiles
    the 4,054 active generated adapters with a single counter had
    identical counts, totaling 19,313,177 calls in each build.
    Four alternating pairs of 241 fields per section without hashes
    won eight of eight against `3857539d`. Median time from 3600
    fell from 1302.29 to 1285.33 ms and from 7600 it fell from
    1288.20 to 1268.82 ms. The total fell 1.43%.
  - The full direct replay took 47.772 s versus 48.953 s with the
    vertex change alone. Matched 98 RAM and GX pairs, 423 player
    samples, 2,103,819,601 instructions and work counts. No skips.
    Field intervals totaled 64.705 s and graphics wait was 0.623 s.
    32 fields took longer than 16.67 ms.
- **2026-12-30, Codex, CPU profile after vertex changes.**
  - Sampled the full direct replay on `3857539d` without hashes.
    Instructions, player samples and work counts matched. A build
    ran concurrently. Use percentages to choose experiments only.
    On the emulation thread, exclusive time was 14.58% in
    `call_registers`, 14.50% in `run_field` and 6.51% in
    `run_in_place`. The register path included samples on the
    cached binding lookup, register copies and return checks.
- **2026-12-30, Codex, vertex transforms.**
  - In a sample of one in 256 draws from field 3600, 63,352 of
    72,323 vertices shared the unlit layout with a base texture and
    two normalized texture projections from the normal. Select it
    once per draw when the matrices are shared. Use the same
    arithmetic and keep the general path for all other layouts.
  - An initial specialization changed some NaN payloads. Retry a draw
    with the general loop before publishing vertices when positions or
    texture coordinates contain a NaN. Keeping the matrix reader inline
    also removed 54 payload differences in the general loop. Compared
    35,388,180 float values both together and as separate libraries.
    A second seed matched all 141,556,572 values. The seven-vertex
    test fell from 37.74 to 21.54 ns per vertex over 12 samples each.
  - Four alternating pairs per 241-field section, without hashes.
    From 3600 median emulation fell from 1453.68 to 1314.75 ms,
    with graphics wait down from 180.23 to 25.47 ms. From 7600 the
    median rose from 1278.80 to 1283.49 ms. Together the eight
    timings fell 4.66%. All 13 and 73 training hash pairs matched.
    Rust passed 10,864 tests with eight ignored. The 13 adapter
    and batch checks passed and source integrity found no issues.
  - Full muted replay through field 9700 with a fresh compiler
    profile took 48.953 s, down from 51.107 s on the installed
    release. Field intervals totaled 65.850 s versus 68.030 s.
    Graphics wait fell from 3.000 to 0.687 s. Transform time
    fell from 16.966 to 12.538 s. Decoding rose from 11.602 to
    12.666 s. The workers overlap. All 98 RAM and GX pairs,
    423 player samples, 2,103,819,601 instructions and work counts
    matched, with no skips and 33 fields over 16.67 ms.
- **2026-12-30, Codex, nested word calls.**
  - Repeated the installed release through 9700 in 51.107 s. Measured
    an integer-only return through the runtime, staging arguments in
    the immutable entry register copy before publishing them to the CPU,
    and separating interpreter fallback from nested dispatch. Over
    24 samples of four million mixed calls, the median went from
    31.45 to 28.04 ns per call. Both training replays matched all
    13 and 73 RAM and GX pairs, player samples and work counts.
  - In four alternating pairs without hashing per section the release
    lost all eight runs. From 3600 the median rose from 1448.67 to
    1464.29 ms. From 7600 it rose from 1280.89 to 1313.72 ms. The
    single-callee timing missed the cost on the real call mix.
    Dropped this variant. Keep the existing ABI and fallback path.
- **2026-12-30, Codex, vertex transform profile.**
  - A 641-field sample from 3600 on the installed direct build
    attributed 25.12% of CPU time across threads to
    `Xf::transform_into` and 7.99% to vertex input. Builds ran in
    parallel. Use these samples to choose work only. The graphics
    threads overlap emulation, so measure the full replay too.
- **2026-12-30, Codex, texture and palette mask experiment.**
  - Counted adapters with one profile counter across both training
    sections, including the extra table's `nx_` names. Of 19,313,177
    calls, 16,832,043 went through integer templates. Of these,
    11,695,462 read at most two argument registers in the wrapper.
  - Tested a direct RAM shortcut for `0x8023CCC0` and `0x8023CDF0`.
    Checked 18,432 synthetic inputs with the actual wrappers and again
    with the shortcut. Both matched the expected return pairs. Across
    39,204 adapter counters only those two changed, each falling from
    330,856 to zero. All 13 and 73 training hash pairs still matched.
  - Four alternating pairs per section saved 11 ms in 10.96 s combined.
    The median from 3600 improved 3.9 ms and from 7600 regressed 2.9 ms.
    Full direct replay took 51.259 s with 3.206 s of GX wait versus
    50.872 s with 3.104 s of GX wait. All 98 RAM and GX pairs, player
    samples and work counters matched. Discarded the shortcut.
  - Next, measure the common cost of passing and restoring r3 through
    r10 and taking a 32-word snapshot inside `execute_direct`.
    Preserve live state for calls made inside a wrapper and for
    exceptional returns. A small input count alone cannot rule out
    a call back into the guest.
- **2026-12-30, Codex, Linux replay and interpreter comparison.**
  - Installed the release from `a001f45a`. After installation the
    muted direct replay from 7600 through 7960 took 2.005 s versus
    2.159 s on the previous release. All 73 RAM and GX pairs,
    31 player samples and work counters matched. Both launcher
    scripts stayed unchanged. On the retained code 10,850 Rust
    tests passed with eight ignored, 13 adapter and batch tests
    passed and source integrity found zero issues in 1,049 files.
  - Discarded a wider hook filter. A test caught the remapped
    strcmp case before timing. Even after fixing it the filter
    lost seven of eight alternating comparisons. It matched all
    98 direct replay pairs but took 51.175 s versus 50.872 s.
  - Compared the installed executable with `NSMBW_RUST_BODIES`
    set to `direct` and `0` using otherwise identical settings.
    In four alternating pairs per section, median emulation time
    for 241 fields without hashes from 3600 was 1.453 s direct
    versus 2.255 s interpreted (1.55x). GX counts matched.
    From 7600 the medians were 1.280 s versus 2.344 s (1.83x).
    All 25 player samples matched. Starting at 7636, direct mode
    made 223 more draws and processed 892 more vertices across
    171 fields. The previous direct release had the same counts.
    Use these comparisons for timing only.
  - Boot through 9700 with the same input and hash settings took
    50.872 s direct versus 83.899 s interpreted. The modes follow
    different paths. Draw counts first differ at field 27. At 100
    both hashes differ. At 1120 the player's x position is 478.0
    versus 477.0. The interpreter recorded 511 player samples
    versus 423 direct. Compare optimizations within direct mode
    against the unchanged direct reference.
  - The 33 direct fields over 16.67 ms totaled just 1.410 s.
    Fields 3000 through 6999 took 23.630 s with 2.200 s waiting
    for GX. Focus next on recurring nested register transfers
    and decoded dispatch. Measure GX wait alongside them, as
    faster guest execution can move time into the graphics queue.
- **2026-12-30, Codex, decoded block cache footprint.**
  - The table had 65,536 slots of 32 bytes. A block spans at most
    two consecutive backing pages. Store the next generation in a
    separate table and read it only across a page boundary. The
    16-byte hot entry plus that table saves 768 KiB per cache.
    Tested colliding MEM2 blocks, exact boundaries and writes
    through both mirrors. Rust passed 10,818 tests with eight
    ignored. All eight adapter checks and source integrity passed.
  - In four alternating pairs without hashes, median emulation
    time for 241 fields from 3600 changed from 1457.2 to 1452.7 ms.
    From 7600 both medians were 1283.5 ms. Full muted direct 1-1
    took 50.872 s versus 51.147 s at `ffc855e5`. Field intervals
    totaled 67.798 s. GX wait rose from 3.009 to 3.104 s. The
    small time change may include run-to-run variation. All
    98 RAM and GX pairs, 423 player samples and work counts
    matched. No skips and 33 fields over 16.67 ms.
- **2026-12-30, Codex, word returns and decoded loads.**
  - Sampling the main thread attributed 13.84% of its CPU time to
    the runtime register call itself and 56.45% including children.
    The field loop took 12.97% itself. Use these to select work,
    as the profiler ran alongside a build. Specializing argument
    copies lost time in a mixed-call test and was dropped.
  - Of 17,576,657 calls to the platform integer helper in the two
    profile sections, 301 needed the register pair. Keep those on
    the full interface and pass only r3 back from the other helpers.
    The decoded block loop now calls the existing checked lwz
    handler directly. The new test compares dependent RAM, mirror,
    MMIO and faulting reads to single steps, including CPU state.
  - Ran all six orders of three releases over 241 fields from each
    of 7600 and 3600, without hashing. Median emulation times for
    nested integer inputs, then word returns, then both changes
    here were 1309.42, 1295.17 and 1283.17 ms from 7600 and
    1463.59, 1464.11 and 1455.36 ms from 3600. The combined build
    won all 12 pairs against each other build. Median GX wait
    from 3600 increased from 161.62 to 178.92 ms.
  - Full muted direct replay through field 9700 took 51.905,
    51.847 and 51.147 s. The last build totaled 68.051 s in field
    intervals, 5.921 ms median and 7.971 ms p99 emulation time.
    All 98 RAM and GX pairs, 423 player samples, instructions,
    native counts, draws and vertices matched the fresh baseline
    with no skips. All three had 33 fields above 16.67 ms.
    Rust passed 10,817 tests with eight ignored. The eight adapter
    checks and source integrity passed. No new doc lint findings.
- **2026-12-30, Codex, nested integer inputs.**
  - The direct dispatcher copied a 512-byte floating-point register
    file and published special registers even when an adapter could
    only read integer arguments. In a 16-million-call experiment,
    paired medians were 54.96 and 44.95 ns with and without those
    two snapshots. The full replay remains the performance test.
  - Identify only the plain generated DOL call template at build
    time. 15,176 of 16,638 rows matched. Keep custom, floating-point,
    REL and hand-written adapters on the full path. Keep the flag on
    the function to invalidate it on replacement. Live registers,
    nested calls, interrupt checks and panic fallback still work
    through the same runtime. Lockstep and accounted modes keep both
    snapshots.
  - The two profile runs matched 13 and 73 RAM and GX pairs. In
    four alternating pairs of 241 fields without hashes, median
    emulation time from 3600 went from 1.4865 to 1.4610 s. From
    7600 it went from 1.3662 to 1.3108 s. All eight improved with
    matching work counters. Median GX wait from 3600 rose from
    132 to 167 ms.
  - Rust suites passed 10,816 tests with eight ignored. Both new
    regressions, the eight adapter checks and source integrity passed.
    No new documentation lint findings on the changed files.
  - Full muted direct 1-1 from boot through 9700 took 51.905 s
    versus 53.210 s on a fresh run of `1f47eddb`. Field intervals
    totaled 68.806 versus 70.187 s. The median went from 6.130 to
    5.988 ms and p99 from 8.385 to 8.144 ms. Both had 33 fields
    over 16.67 ms. All 98 RAM and GX pairs, 423 player samples,
    native counters, 2,103,819,601 instructions, 52,800,233 draws
    and 368,748,564 vertices matched. No skipped fields.
- **2026-12-30, Codex, decoded CPU blocks.**
  - The two training sections recorded 11,167,447 conditional
    branches, 5,426,384 unconditional branches and 2,321,390 branch
    instructions through LR in the old indirect dispatch profile.
    The decoder already ends a block at every operation that can
    redirect execution. Give the last instruction its own dispatch
    site. Use the existing branch handlers and keep the decoded
    fallback for exceptions, stops and all other endings.
  - Compared against single steps in 20 two-instruction cases,
    including traps, faults in either slot, linked branches and a
    system call. The eight library suites and CPU and memory
    integration tests passed 10,814 tests with eight ignored.
    All eight adapter tests and the source integrity check passed.
    The block module's six documentation lint findings were unchanged.
  - Four alternating pairs without hashes. From 3600 the median
    for 241 fields dropped from 1.5420 to 1.4825 s. From 7600 it
    dropped from 1.4247 to 1.3639 s. The new build won every pair
    and matched the instruction and native counters each time.
  - The full muted direct replay with a fresh compiler profile
    matched all 98 pairs of RAM and GX hashes, 423 player samples,
    native counters, 2,103,819,601 instructions, 52,800,233 draws
    and 368,748,564 vertices. No fields skipped. Emulation fell
    from 55.556 to 53.597 s and the sum of field intervals from
    72.457 to 70.550 s. Median emulation time was 6.153 ms, p99
    8.538 ms, with 33 fields over 16.67 ms. Fields 7905 and 7912
    took 59.04 and 29.39 ms. Rechecked the installed build from
    7600 to 7960. All 73 hash pairs and 31 player samples matched.
  - Repeated the four alternating pairs on this binary with just
    `NSMBW_RUST_BODIES` changed. The interpreter also benefited.
    Direct and interpreter medians were 1.485 and 2.420 s from
    3600, then 1.367 and 2.479 s from 7600. All 25 player samples
    from the second section agreed. These are headless CPU timings.
  - The training profile included 17,597,311 calls across 3,666
    generated adapters with one counter. The top ten made up 15.4%
    of those calls. The optimized Linux `call_registers` still has
    a 512-byte copy of the floating-point register file. Measure
    the cost of this common snapshot in `execute_direct` before
    specializing more adapters. Preserve nested calls, exceptions,
    thread and FPU checks and all return registers.
- **2026-12-30, Codex, GX replay checks.**
  - Training on ordinary playback exposed a cost in `--hash-gx`.
    With the local-array change below, emulation took 55.68 s, but
    the sum of field intervals went from 72.84 to 114.26 s. Both
    runs matched all reference checks. The old digest collected a
    fresh vector of 36 words for each of 368,748,564 vertices.
  - Feed the position, colour and texture bits straight into the
    existing accumulator. Feed the same command bytes without a
    second vector. A fixed two-vertex test with signed zero and
    distinct NaN payloads passed before and after the change.
    Ordinary playback does not request a digest.
  - Rotated four binaries through each position once, using 241 fields
    from 3600 with RAM and GX checks every 20 fields. All 16 runs
    matched the 13 reference pairs and counters. With playback-only
    training the median total fell from 4.542 to 2.470 s. Emulation
    took 1.571 and 1.561 s. With checks included in training, total
    time was 2.477 s on `2d191eba` and 2.472 s with both changes.
    A compilation overlapped this comparison.
  - Six rotations with no hashes and no compiler running gave 241-field
    medians of 1.5471, 1.5379 and 1.5436 s from 3600, then 1.4334,
    1.4239 and 1.4234 s from 7600. In order these were `2d191eba`,
    training with checks and training without. All 36 runs matched
    their section's native counters and instruction totals. Kept the
    profile trained with checks for the full comparison.
  - Full muted direct 1-1 through field 9700 took 55.556 s in
    emulation and 72.457 s including checks. No skips. All 98
    RAM and GX pairs, 423 player samples, 2,103,819,601 instructions,
    all native counters, draw and vertex totals matched. The median
    field took 6.345 ms and p99 was 8.705 ms. Field 7905 took
    66.8 ms versus 61.1 on the preceding build. The installed binary
    matched all 73 pairs and 31 player samples from 7600 to 7960.
  - Four alternating pairs on that binary changed only
    `NSMBW_RUST_BODIES` from `direct` to empty. Kept audio muted,
    the AX and memcpy options identical and checks off. All 241
    fields ran without skips. From field 3600 direct took 1.545 s
    versus 2.975 s with the interpreter. From 7600 it took 1.430 s
    versus 3.062 s, with 25 matching player samples. The sections
    have different instruction counts between modes. Use the
    direct-to-direct full replay to measure progress toward 5x.
  - With both changes, 10,804 Rust tests passed and seven were
    ignored. All eight adapter checks and source integrity passed.
    The GX module's 39 documentation findings were unchanged.
- **2026-12-30, Codex, guest local array reloads.**
  - A read from cached RAM used to invalidate every exported local.
    Alternating 16 reads and 16 lookups in a 16-word local made 272
    guest accesses. The regression now counts exactly 16. Stores,
    device reads and fresh runtime borrows still invalidate locals.
    Charged accesses still go through the runtime every time.
  - The isolated array loop dropped from 58.25 to 5.74 ns per
    iteration across 31 shuffled rounds. Independent stores rose from
    4.05 to 4.31 ns in that test. Across the two training sections
    the access counter dropped only from 253.51 to 253.14 million.
  - Rotated `2d191eba` and the two profile builds through all six
    orders from each saved state. In 241 fields from 3600 the medians
    were 1.5511, 1.5531 and 1.5424 s. From 7600 they were 1.4298,
    1.4306 and 1.4269 s. The second build trained with hashes and
    the third without. All 36 timings omitted hashing and matched
    instruction and native counters. The small differences overlap
    run-to-run variation. Use the array timing only for that loop.
  - 10,803 Rust tests and eight adapter checks passed, with seven
    ignored Rust tests. The source integrity check passed. Documentation
    lint reported the same 12,833 findings across `src` and zero in
    `src/platform.rs` on either side of this change.
- **2026-12-30, Codex, playback CPU profile.**
  - On `2d191eba`, profiled the same 9,701 fields with `gprofng`,
    muted, headless and unpaced. Omitted RAM and GX hashing to keep
    verification costs out of the samples. All 423 player samples,
    instruction totals and native counters matched. Compilations ran
    alongside profiling. Use these samples to prioritize work only.
  - Of 61.23 CPU seconds on the emulation thread, `call_registers`
    used 8.08 s itself (13.2%) and 34.04 s including callees (55.6%).
    `run_field` and `run_in_place` used 7.95 and 3.65 s themselves.
    The next dispatch work should measure the whole nested call,
    including register setup, block lookup and indirect handlers.
  - The two graphics workers ran concurrently. Vertex transforms
    used 14.16 of 16.78 CPU seconds on one worker. Vertex reading
    used 4.65 of 11.41 s on the other. Compare any transform changes
    with the CPU reference and the existing GX capture digests.
- **2026-12-30, Codex, checked guest memory lookup.**
  - Use the address prefix for the bank size and bit 28 for the
    backing offset. Checking the whole transfer against its bank
    removes the per-machine 4 KiB page table and lets a dependent
    load calculate its offset independently of the bounds lookup.
    Device and locked-cache accesses still go through `locate`.
    Cross-page writes still mark both pages. A regression checks
    every high nibble and all former 4 MiB boundaries at all widths.
  - In 21 shuffled rounds of 2,097,152 dependent word loads through
    a 1,024-entry ring, the mixed-bank median fell from 3.117 to
    1.626 ns per load. Independent loads took 0.840 and 0.844 ns.
    Independent reads through the physical and uncached mirrors
    slowed from 0.853 to 0.972 ns. Mixed writes improved from 1.322
    to 1.284 ns. Use full runs for the actual effect on the port.
  - A fresh profile replaced the incompatible one. Four alternating
    pairs against `dc51b4e0` without hashing reduced the time for
    241 fields from 1.566 to 1.551 s at 3600 and from 1.461 to
    1.427 s at 7600. The counts matched in every pair.
  - 10,802 Rust tests passed with seven ignored, including the memory
    boundary and CPU instruction suites. All eight adapter tests passed.
  - The same muted direct 1-1 comparison through field 9700 matched
    all 98 RAM and GX hash pairs, 423 player samples, 2,103,819,601
    guest instructions and native counters. The 9,701 fields had
    no skips and the same draw and vertex totals. Emulation took
    55.836 s, with 33 fields over 16.67 ms, median 6.38 ms and
    p99 8.79 ms. The intervals including checks totaled 72.84 s.
    Compiler load differed across full runs. Use the alternating
    pairs above to estimate the incremental effect on throughput.
    The installed release matched 73 pairs and 31 player samples
    over 361 fields. The launch scripts were unchanged.
- **2026-12-30, Codex, indexed GX vertices and Linux release timing.**
  - The CPU decoder now recognizes indexed XYZ, normal, RGBA8 and ST
    in the layout plan. It uses the same checked array reads as the
    general path. Matrix indices, extra attributes and other formats
    keep the usual decoder. A regression checks 32 layouts against
    the reference with valid RAM, a bank boundary and missing RAM.
  - Five alternating pairs of release `gx_bench` runs using
    `--records --digest --rounds 7` used two 12-field captures. Median decode time
    per field fell from 3.86 to 3.25 ms near field 3600 and 1.99 to
    1.82 ms near 7600. Wall times fell from 6.06 to 5.73 ms and 2.70
    to 2.57 ms. Digests matched. The CPU check of shader inputs
    (`--check-gpu`) agreed on all 791,376 triangles across both sets.
  - The six library suites passed 10,511 tests with seven ignored.
    All eight adapter checks passed. The release used a fresh compiler
    profile from the two saved sections in the Linux recipe in `docs/RUST_PLAN.md`.
    They matched 13 and 73 RAM and GX checks against the original.
  - Four alternating pairs without hashing from field 7600 cut the
    median for 241 fields from 2.575 s at `6a19621a` to 1.481 s.
    The installed build matched the 73 pairs and 31 player samples
    in a separate 361-field check. Only the executable changed.
  - Full comparison used `scripts/1-1.press`, identical starting saves,
    direct nested mode, `--no-audio --headless --unpaced --frames 9700`
    and `--hash-every 100 --hash-gx --watch-player --perf times.csv`.
    All 9,701 fields ran without skips. All 98 RAM and GX hash pairs,
    423 player samples, 2,103,819,601 instructions, 270,797,783 direct
    nested calls and remaining native counters matched in all four runs.
    Draw and vertex totals held at 52,800,233 and 368,748,564.
  - Summed emulation time was 105.71 and 96.50 s on the original,
    60.60 and 65.10 s on the new release. The consecutive 96.50 and
    60.60 s runs were 1.59x apart. The fastest new result was 1.74x
    the initial throughput. Median field time fell from 10.84 to
    6.63 ms in the consecutive pair. Their field intervals including
    checks totaled 126.09 and 77.97 s. Other compilations overlapped
    parts of these runs. Fields over 16.67 ms varied from 99 to 373
    on the original and 57 to 109 on the new release. This measures
    CPU throughput without a window or a frame rate cap.
  - Next, profile nested dispatch and memory accesses together. In the
    two training sections 16,109,710 of 17,597,311 generated adapter
    calls used only integer arguments or no registers at the wrapper.
    A wrapper alone cannot prove that its callees need no CPU state.
    Keep live thread checks, interrupt timing and panic fallback.
- **2026-12-30, Codex, repeated direct calls and compiler profiles.**
  - The direct replay makes 270,797,783 nested Rust calls. The nested
    path caches adapter bindings by address. Rebinding invalidates
    the slot, filtering rebuilds the table and a growing disabled set
    makes older hits miss. Each call checks the thread, recursion,
    polling, active observers, CPU state and checked SDK transitions.
  - In eight alternating synthetic runs with 64 targets the median
    lookup fell from 34.62 to 7.29 ns and a complete call from 124.98
    to 99.23 ns. In four quiet pairs from field 7600, the 241-field
    median fell from 2.117 s at `dc26f2c8` to 2.071 s. The two saved
    sections matched 13 and 73 RAM and GX pairs. Direct 1-1 matched
    all 98 pairs, 423 player samples, 2,103,819,601 instructions and
    all native counters. The five library suites passed 10,334 tests
    with two ignored. All eight adapter checks passed.
  - On `dc26f2c8` alone, profile-guided compilation reduced the same
    241-field median from 2.464 to 1.715 s over four pairs. It matched
    the same full replay in 90.93 s with concurrent compilation.
    Training used 241 fields from 3600 and 361 from 7600. See the
    Linux recipe under Speed in `docs/RUST_PLAN.md`.
- **2026-12-30, Codex, platform access costs.**
  - Moved the initial runtime borrow and dirty-local scan off the common
    path. Kept the address-width check, per-call limit, fault handling
    and epoch changes. All 20 platform tests, the five library suites
    (10,333 passed, two ignored) and eight adapter checks passed.
  - Rotated four builds across four run orders from field 7600, muted
    and unpaced. Medians for 241 fields were 2.611 s at the installed
    baseline, 2.488 s at `e236ce73`, 2.384 s at `95762ddd` and 2.330 s
    with this change. Compiler load varied during the runs.
  - The checks from fields 3600 and 7600 matched 13 and 73 RAM and GX
    pairs respectively. Direct 1-1 through field 9700 matched all 98
    pairs, 423 player samples, 2,103,819,601 instructions and all native
    counters. That run took 141.15 s during compilation. Use it for
    correctness only. Recheck full timing after the builds finish.
- **2026-12-30, Codex, nested machine-state register calls.**
  - In 13 fields the two Rust adapters made 39,652 calls back to the
    original two-instruction helpers. The direct E1 path now checks
    the live instructions at both addresses, the binding, the calling
    thread and the time remaining in the slice. It keeps the guest's
    two retired instructions and both call counts. A patch, a new
    binding or a due interrupt leaves execution on the ordinary path.
  - Four alternating pairs from field 7600 took a median of 2.469 s
    with `e236ce73` and 2.405 s with the wrappers for 241 fields.
    Both used the same saved state and muted unpaced Linux release
    settings. Run orders and background load matter at this scale.
  - The 361-field transition matched 73/73 RAM and GX pairs and 31
    player samples. Direct 1-1 through field 9700 matched 98/98 pairs,
    all 423 player samples, 2,103,819,601 instructions and all native
    counters. The five library suites passed 10,333 tests with two
    ignored. All eight adapter checks passed.
- **2026-12-30, Codex, direct memory access and frame setup.**
  - The installed release spent 2.79 s on 241 fields from field 7600,
    compared with 3.59 s for the interpreter from the same state. The
    full interpreter run took 141.08 s with some concurrent compilation.
    Positions differ between modes, so use the direct reference for parity.
  - A temporary counter build matched the reference's native and guest
    counts on 13 fields. It measured 5,429,455 memory accesses and
    588,142 frame lookups. A direct body with zero access cost now
    borrows memory until its next runtime call. Frame queries also end
    the borrow. Charged and instrumented accesses still consult the
    runtime each time. Common stack allocations read the live prologue
    directly. Aligned MEM1 void returns use one bit per instruction.
  - Four alternating pairs under compiler load reduced the 241-field
    median from 4.381 to 4.000 s. From field 7600 the 361-field check
    matched 73 RAM and GX pairs and 31 player samples. The full muted
    `scripts/1-1.press` replay through field 9700 matched 98/98 RAM
    and GX pairs, all 423 player samples, 2,103,819,601 instructions
    and all native counters. That full run took 132.60 s during a build,
    so only the alternating pairs compare speed under load.
    Five library suites passed 10,332 tests
    with two ignored. Eight adapter tests passed. The documentation
    linter produced identical failures before and after this change.
- **2026-12-30, Codex, bounded heap list searches on Linux.**
  - The archive owner search and the MEM heap containment search can
    now reject several nonmatching nodes per Rust runtime call. Only
    registered direct-mode iterators can batch, and the original loops
    still check every returned candidate. An unsupported runtime takes
    the normal single-step path. No list contents persist across calls.
  - Each batch is capped at 1,024 links and respects the caller's
    remaining access budget. Non-RAM links abort speculative reads before
    committing any counters. A synthetic comparison using both searches
    matched single-step results and iterator counts in 7,740 cases,
    including duplicates, boundaries and six child levels.
  - The CPU, HLE, hook and guest-memory library suites passed 10,350
    tests with three ignored. All eight adapter checks passed. The
    standalone build without `guest-memory` still reports the same 26
    missing `platform::call_registers` errors as `31a75f42`. The full
    documentation linter returned identical output on both revisions.
  - Rotated all six run orders twice from the same cached field 7912
    (`--frames 0 --no-audio --headless --unpaced --perf times.csv`).
    Median emulation times across all 12 runs per build were 128.8 ms
    at `79450416`, 74.4 ms at `31a75f42` and 61.4 ms with batching.
    A separate set during concurrent compilation gave 210.6, 99.7 and
    90.0 ms respectively. All runs kept the same guest and native counts.
  - Muted direct 1-1 through field 9700 matched `79450416` at 98/98 RAM
    and GX pairs, 423 player samples, all native counters and 2,103,819,601
    instructions. All 23 consecutive pairs from 7912 matched. The installed
    release matched 73 pairs and 31 positions from 7600. Median emulation
    time was 11.4 ms across these 361 fields, with eight over 16.7 ms.
    Fields 7905 and 7912 took 123.5 and 60.3 ms respectively.
- **2026-12-30, Codex, direct list traversal and call overhead on Linux.**
  - A disposable build counted 225,195 calls to NW4R List_GetNext
    and 145,778 to MEMGetNextListObject in field 7912 alone. Both were
    already running in Rust. The two helpers accounted for 370,973 of
    615,716 nested requests.
  - Only the two word adapters registered in `crates/native-hooks/src/lib.rs`
    get the short path in `crates/hle-os/src/lib.rs`. It reads the current
    list head or the link at previous + offset + 4 from RAM. Registration
    changes invalidate eligibility. Access charging, observers, non-RAM
    reads and slice boundaries keep the existing dispatch path.
  - Other calls validate the complete 32-byte prologue window once and
    decode only the needed words. The watchdog times progress on its own
    thread. A repeated-call test ran for 33 seconds without a warning,
    then a stalled body produced one warning after 30 seconds.
  - The Rust CPU, HLE and hook tests passed 545 with three ignored.
    Muted direct 1-1 from boot to field 9700 matched all 98 RAM and GX
    checkpoint pairs, 423 player samples, 2,103,819,601 instructions
    and the native call counts of `79450416`. All 23 consecutive pairs
    from 7912 and 73 pairs from 7600 matched in separate replays.
  - Alternating 12 runs of each release from the same cached field 7912
    with `--frames 0 --no-audio --headless --unpaced --perf times.csv`
    gave medians of 120.6 and 71.9 ms. All samples included. Host load
    varied during the long replays, so compare the alternating runs.
- **2026-12-30, Codex, timed nested strcmp on Linux.**
  - In `crates/hle-os/src/nested_strcmp.rs` the direct-mode path checks
    registered E1 code and reads only RAM. It derives the branch cost,
    last instruction and volatile results for byte and word scans.
    A slice crossing, changed code, unsupported read or active observer
    leaves the call to the interpreter. The caller restores the other
    registers. Lockstep and accounted execution keep their existing paths.
  - A local comparison against guest CPU steps matched r3 through r8,
    cycles and return PC on 102,400 inputs across all 16 alignment pairs.
    All declined at the exact slice boundary. CPU and HLE tests passed
    428 with three ignored, including four new passing regression tests.
  - Muted headless direct-mode 1-1 from boot through field 9700 matched
    the previous release at 98/98 RAM and GX checkpoint pairs, 270 player
    positions and 2,103,819,601 instructions. From field 7905, all 23
    consecutive pairs matched. The installed build repeated the 361-field
    replay from 7600 with 73/73 pairs and 31 positions matching.
  - Alternating the two releases on the same cached field 7905 with
    `--frames 0 --no-audio --headless --unpaced --perf times.csv` gave
    median emulation times of 263.6 and 121.0 ms (12 runs each, all
    included). The installed replay measured 124.5 ms at field 7912.
- **2026-12-30, Codex, field 7905 profile on Linux.**
  - Replayed `scripts/1-1.press` from field 7600 in direct nested mode
    with the local cache and `--no-audio --headless --unpaced --frames 360
    --watch-player --hash-every 5 --hash-gx --perf times.csv`. Two controls
    matched 73 RAM/GX pairs and 31 player positions. Emulation at 7905
    took 259.5 and 259.9 ms with under 0.1 ms GX wait. Field 7912 took
    124.2 and 117.8 ms and needs separate attention.
  - Saved just before 7905 and replayed with `--frames 0 --profile-guest`.
    PCs in strcmp (0x802E1AB4 to 0x802E1BCF) accounted for about 80% of
    49,209 guest slice samples. These are not host time percentages.
    gprofng showed call_in_place, resume_in_place and Cpu::run_block
    on the hot path. The IOS trace counted 52 disc reads. Disc::read
    rounded to 0.000 s in the I/O profile. At 7912 the isolated replay
    made 564,107 direct nested calls out of 615,716 requests.
  - BREFF and BREFT name searches in src/render/gx_band.rs call strcmp
    per candidate. System::direct_allowed excludes this special address.
    System::before also suppresses the shortcut for a registered body
    outside lockstep, so direct mode runs the original instructions.
  - Diagnostic only. Omitting that registration in a disposable launcher
    enabled the existing Rust comparison and reduced field 7905 to 86.8
    and 92.9 ms. Starting at 7905 with identical RAM, both RAM and GX
    diverged at 7906. Prioritize a comparison path preserving guest cycles,
    register effects and slice boundaries. No runtime changes shipped.
- **2026-12-30, Codex, Linux loading stalls.**
  - Install `scripts/cache-game.sh` beside the executable. From that folder
    run `./cache-game.sh --refresh` with the original extraction at `game`.
    It compares a staged copy byte for byte and uses GNU mv's atomic
    exchange on subsequent refreshes. The local launcher holds a shared
    flock on the cache directory during play and passes the helper's
    `--path` output to `--game`. Set `NSMBW_GAME_CACHE=0` for the original.
  - Four muted headless runs per source, alternating order, same binary
    and saves. Median host time for 976 startup fields fell from 7.975 s
    to 7.315 s. In the 361-field replay from field 7600 it fell from
    5.08 s to 4.87 s. Field 7905 still took 261.6 ms locally (424.1 ms
    on the mount). A separate offline comparison matched all 22 RAM/GX
    pairs, 31 player positions, instruction counts and native counters.
    These timings exclude presentation and audio playback.
- **2026-12-29, Codex, nested Rust calls on CachyOS.**
  - With nesting enabled, eligible same-thread function adapters now call
    the Rust body without entering the guest run loop. The caller saves
    SP, r3 through r10, LR and PC. The callee still gets the full entry
    snapshot. A completed call that crossed a slice resumes after its
    return branch. A panicking adapter is disabled before guest fallback.
  - The new `native nested` total is a subset of the existing guest call
    count. In muted headless comparisons against the previous release,
    12,340,175 of 15,604,962 calls at startup and 12,109,634 of 14,374,945
    in the 361-field 1-1 sample used the shortcut. The two runs matched
    all 22 RAM/GX checkpoint pairs, 31 player positions, instruction
    counts and fallback counters. This sample used a new checkpoint at
    field 7600. Compare against the same checkpoint within each batch.
  - Four new synthetic tests cover return registers, rejected entries,
    panic fallback and a slice crossing. The hle-os suite passed 378
    tests with two ignored. The frontend suite passed 182 with three
    ignored. No new live validation claimed.
  - Timed the first 241 fields from that checkpoint before respawn with
    `--frames 240 --perf sample.csv`, muted, unpaced and headless. Four
    runs per release build in alternating order, retaining runs with at
    least 70% average system idle time, yielded 13.90 to 12.90 ms mean
    emulation time and 64 to 52 late fields out of 964. The installed
    build matched the full 361-field replay again, including a remaining
    438 ms stall at field 7905. The short timing sample excludes that stall.
- **2026-12-29, Codex, direct-mode performance on CachyOS.**
  - `BodyFilter` caches 8,192 table positions. It compares the current
    address before using a hint, so a collision or an insertion during
    module linking cannot substitute another body. A replacement at the
    same address uses the new binding. The direct-mode guards still run.
  - A thread-local flag skips the dirty-local list when it is empty.
    Partial flushes update the flag before writing through the platform.
  - Both the quick build and a thin-LTO release with panic unwinding
    matched the previous quick build on 10 boot and 12 in-course RAM
    and GX digest pairs. The course replay loaded field 7600 of
    `scripts/1-1.press` and matched all 37 sampled player positions.
    The two replays retained the same instruction and dispatch counts.
    The hle-os and guest-memory library tests passed (10,178, two ignored).
  - For timing, use `--no-audio --headless --unpaced --frames 360`
    with that checkpoint and press file, without hashing. In two passes
    in opposite order on one Linux machine, 361 fields averaged 7.23 s
    before, 5.335 s with the changes in quick, and 5.22 s with
    `CARGO_PROFILE_RELEASE_PANIC=unwind cargo build --locked --release -p frontend`.
    All three used x86-64-v3 and nested direct mode. The last build missed
    16.7 ms on 57 of 722 fields, down from 560. These headless runs
    cover a short section of 1-1. Windowed pacing and audio remain untested.
- **2026-12-29, Codex, CachyOS test build.** Build with
  `cargo build --locked --profile quick -p frontend`. SDL now accepts an
  input-only Unix build. The window still uses winit.
  - During a fresh E1 boot, the AXFX allocator at `0x802653D0` discarded the
    heap pointer. The first buffer clear used the length as the destination.
    The Rust function and generated adapter now return the pointer in r3.
  - After dismissing the save prompt, nested `LoadResTev` caused a GPU wait
    at `GXDrawDone`. Each BP payload needs its own `0x61` opcode. Restored
    both bytes at `0x8024BCB0`, `0x8024BEC0`, `0x8024BF70`, `0x8024C020`
    and `0x8024C0E0` after checking the five original store sequences.
  - The final build passed a 40-seed snapshot differential run for these
    six addresses (761 comparisons, 79 invalid inputs, zero failures or
    suspects). Five functions still had uncovered branches. The snapshot
    came from field 2070 with nested `0x8024BCB0` bypassed for diagnosis.
  - With no extra exclusions, the E1 Vulkan run reached the opening
    sequence through file and player selection. It presented 4,125 of
    4,150 frames with 39,151 bodies switched and 95,317,307 direct calls.
    The interpreter still handled guest code, including thread and FPU
    fallbacks. The log reported 87 audio dropouts and 1,627 fields over
    16.7 ms. Use `--no-audio` for subsequent tests.
  - With an existing QA save, the muted headless `scripts/1-1.press` run
    finished 9,701 fields with 312,556,906 direct calls. Player 1 moved
    and jumped in 1-1, then respawned. At field 8880 this run was at
    x 1414.0 instead of the documented flagpole position of 6704.0.
    The replay did not clear the course.
  - Passed 49 input, 21 differential harness and 182 frontend unit tests,
    two additional Vulkan tests and the windowed startup test. The
    PowerShell saved-log GPU comparison was not run. The adapter and batch
    tests passed 13 checks, and the Python tooling passed 18.
- **2026-12-29, Codex, isolated adapter probes.**
  [The 173 addresses](docs/rust-plan/phase2-probe-173.tsv) reproduce the
  untested set from the 40-seed run below. The SHA-256 of the sorted,
  comma-joined lowercase addresses including `0x`, with no newline, is
  `122ba6f392103ff3ddbb9b18192f3879087c73bfa4e9155829eb6e74ca14616b`.
  - A separate temporary Rust harness compiled the selected generated
    adapter functions against recording stand-ins using the Rust bodies'
    signatures. Target names were checked against the Phase 1 name table
    or the address suffix. All 173 called the selected target once and
    forwarded the expected arguments and return channel. Changing one
    input register at a time triggered all 282 negative controls. The
    hardware ID at `0x802E9300` arrives in r5. These are adapter-level
    checks, including logical arguments for interior labels.
  - To repeat the real-body probe, extract the first column of the TSV
    without its header as `focus.txt`. Run the quick `diff-test` binary with
    `--dol <main.dol> --rels <ELF directory> --filter-file focus.txt --probe --timeout 2 --jobs 6 --out probe.tsv`.
    The probe always attempts the registered Rust adapter, including when
    the interpreter cannot finish. It uses zeroed argument buffers, a
    free DVD request record and parent frames for the switch arms.
    The call fraction gives the matching prefix over the number of Rust
    calls, checking the target, explicitly supplied registers and memory
    digest at each call. A prefix alone cannot establish a return value.
  - Two consecutive runs produced identical sorted rows.
    The repeat took 2.38 seconds after compilation. Of 95 returns, 63
    matched the reference on this fixture, 17 passed a local variable
    to a stubbed callee and 15 lacked a reference return. Of the rest,
    32 agreed on at least one outgoing call before stopping, 42 stopped
    without that evidence and four timed out. No process crashed.
    The initial zero-filled inputs produced five guest faults where the
    reference returned. With appropriate setup, the animation group and
    thread exit matched. Boot and rail returned but need a real callee.
    HOME creation still faulted on both sides after 17 matching calls.
    These results do not change the ordinary differential or live totals.
- **2026-12-29, Codex, differential and multiplayer investigation.**
  Reproduced the 40-seed result after batches 18 and 19 with the patched
  input described above. Across 39,291 rows, 39,066 passed, 49 failed,
  two were aliases, one was suspect and 173 were untested.
  - The final `diff-test --seeds 40` covered 39,291 unique addresses.
    39,116 passed, 173 remained untested and there were no aliases,
    crashes or timeouts. All 48 non-patch failures and both earlier
    aliases moved to pass. The failure at `0x801AF5D0` and suspect
    at `0x800C9F90` match the two-word patch note above. The test
    inputs on both PCs had the patched hash. Neither reference nor
    the Rust implementations of those two functions were changed.
  - The same quick build passed the unfiltered 1-1 gate at budget 16.
    All 98 hashes and 13,216,297,630 instructions matched.
    Across 39,228 switched bodies, 52,966 checks validated, zero
    failed and 26,185 were inconclusive.
  - The CPU and differential suites passed 64 tests with one ignored.
    The library and HLE suites passed 10,176 with two ignored. A
    release-mode float cast can turn a constant negative NaN into
    `0x7FC00000`. Load the fixture bits with `single_to_double`
    and preserve the first NaN payload when narrowing fused results.
  - Sixteen failures panicked in PowerPC-only host stubs. The isolated
    differential machine now exposes its own CPU for the register writes,
    locked-cache transfers and FPU context restore. The comparator checks
    the corresponding register state and the stack pointer at alternate
    stack callbacks. The live registration exclusions are unchanged.
  - The callback at `0x8019F420` used an alternate stack without writing a
    back chain. In state 0 the original retained r4, passed the address of
    the stack global in r5 and wrote the saved r1 to `0x8042A4E8`.
    The two OS fiber callbacks have a separate back-chain convention.
  - State 4 of `0x801C07A0` wrote `0xFFFFFFFF` at the first result word,
    while the Rust path wrote `0x7FFFFFFF`. The floating-point trace
    showed the negative NaN surviving the fused subtraction at
    `0x801C07D4`. Keep memory and FIFO comparisons bit-exact.
  - With only `0x80060DB0` selected, replay and stats enabled and budget
    16, both ground-pound cases reproduced three failures each. A temporary
    watch on the two differing addresses traced both writes to the block
    at `0x802DA804`, inside the effect parameter copy called from
    `0x8016C890`. Both sides had r1 = `0x8043F788` at the copy. The next
    request reused stack bytes left by the previous slot. The caller
    loads the effect height into f31 at `0x80060DDC` and passes r1 + 8
    to both effect calls. Scoping f31 and reserving the two frames
    fixed the first eight bytes. Both cases then differed eight bytes
    later, at `0x80DFE17C` and `0x80DFE3EC`. The missing `0x8043F9D8`
    was the stack back chain (entry r1 minus 0x50 and 0x20). Calling
    `0x800D8B00` through its guest ABI writes the nested frames.
  - On the updated build, `t6-4p-pound-pair` validated all three calls.
    `t6-4p-pound-all` validated eight with one interrupt (`extend_irq`).
    Both had zero failures. These fresh-save runs retired 10,451,796,014
    and 10,569,049,255 instructions respectively. The two runs cover
    [one distinct address](docs/rust-plan/phase2-multiplayer-validated.txt).
    Append that file with `--validated-list` to the three lists below for
    25,180/39,233 (64.18%) on the published basis. Keep the old failing
    logs excluded. These scene runs preceded the three overlap corrections
    and the final change to fused NaN narrowing.
  - `t6-4p-bubble-all` at `0x80139180` was inconclusive on a thread
    switch. A temporary replay with all four A presses moved from
    field 6500 to 6506 crossed an interrupt. Neither contributes live
    coverage. The differential test passed 40 comparisons with both
    branch outcomes covered.
  - For overlapping inputs, `0x8000AE50` loads all 12 floats before
    writing, but `0x801C0DA0` interleaves first-row stores and eye
    loads. At `0x8028FEA0` the direction of crossing selects the sign
    of the cap adjustment. Both crossings from below subtract epsilon
    (`0x80290244`, `0x8029043C`), even though the constant is positive.

- **2026-12-29, Codex, local v38 batches 18 and 19.** Applied both
  `mothy/staging` source updates (`d8050754..ee4b6fec`) together on top
  of the previous local integration. All nine changed functions match
  `ee4b6fec`. Existing changes elsewhere in `src/runtime/dvd.rs` remain.
  - Ran the [batch command](#running-the-gate) once for both groups.
    The quick build took 11m 33s. The focused differential test took
    about one second. All nine rows passed at 40 seeds, with 1,085
    passing comparisons, 355 invalid inputs, zero failures or suspects
    and 364/442 branch outcomes covered. These results apply to the
    nine addresses only. The prior full differential results and extended
    multiplayer failures below remain separate.
  - The same build passed the unfiltered 1-1 gate at budget 16. All
    98 RAM hashes and 13,216,297,630 instructions matched. Across 39,228
    switched entries, there were 52,966 validations, zero failures and
    26,185 inconclusive checks. The build, differential test and replay
    took 18m 17s together. No live coverage increase claimed.
  - All 32 gate and sweep tests passed. Rustfmt flagged the same five
    source files on the candidate and on unmodified `6a382529`.

- **2026-12-28, Codex, local v38 verification.** Integrated audit batches
  11–17 on the v38 staging base. The frame heap destructor returns its guest
  address. The adapters at `0x8020074C`, `0x80269F00` and `0x801BBA30`
  propagate r3. With 100 seeds, the three rows passed 400, 101 and 400
  comparisons respectively, with 299 invalid inputs and zero failures or
  suspects. The 1-1 run did not reach these three entries.
  - Before the harness and safety fixes, the combined quick build passed
    `rust-gate.ps1 -Budget 256` with 98/98 hashes, 13,216,297,630 instructions,
    39,228 switched, 637,927 validated, zero failed and 267,986 inconclusive.
    Used the two-word patched DOL described above.
  - On the final build, the unfiltered `rust-gate.ps1 -Budget 16` matched
    all 98 RAM hashes and 13,216,297,630 instructions. Of 39,228 switched
    entries, 5,502 recorded a positive count. There were 52,966 validations,
    zero failures and 26,185 inconclusive checks. Every positive address
    was already in the v37 list.
  - The differential tester now passes the caller's r1 to the same frame
    decoder as live execution, including nested calls. At 40 seeds,
    `0x801B82F0` went from 9 differences to 153 passing comparisons and
    `0x801B84C0` passed 160. The lift seat counter bounds both writes to
    its four host slots after a crash in `0x806DEFD0` at seed 103.
    Replaying through seeds 102 and 103 yielded 11 passes each, with
    92 and 93 invalid states respectively. Seed 103 no longer crashes
    but remains invalid. The full focused run had 16 passes and 144 invalid.
  - Three SDK tests failed on unmodified `6a382529` and passed after routing
    alternate receive and tail allocator wrappers through checked replay
    and avoiding empty stats entries on dispatch probes. The short receive
    path checks all three call targets, protects the two frames and caller
    linkage against aliases, and limits shadow execution to the returning
    path with the existing observer and MMIO checks.
  - The final quick build passed the separate 1-1 SDK replay with
    `-Mode off -SdkHooks scripts/phase3-sdk-e1.txt -Budget 256`.
    All 98 RAM hashes and 13,216,297,630 instructions matched. Of 122
    SDK entries, 108 recorded a positive count. There were 23,430
    validations, zero failures and 146,045 inconclusive checks.
    `0x801B24C0` and `0x801D4140` each validated 256 times, and
    `0x801ACFB0` validated six times. These counts do not distinguish
    wrapper layouts or contribute to the Phase 2 game-body total.
  - The final `diff-test --seeds 40` and clean `6a382529` runs used matching
    DOL and REL inputs with Rust 1.99.1. Of 39,291 distinct addresses,
    39,066 passed, 49 failed, one was suspect, two were alias cases and
    173 remained untested. There were no crashes or timeouts. The only
    status change from the clean build was `0x806DEFD0` (crash to pass).
    Sixteen failures require native PowerPC operations. The patched DOL
    accounts for the `0x801AF5D0` failure and `0x800C9F90` suspect above.
    Check the other differences against the same seed count before
    comparing with older published totals.
  - Retried only the 173 untested addresses with `--seeds 200 --timeout 60`.
    Five passed with partial branch coverage. `0x80087510`, `0x800E6090`,
    `0x80260FA0`, `0x80642540` and `0x80C1D550` passed 2, 9, 15, 2 and
    3 comparisons respectively. Two were suspect with zero passes.
    `0x80164460` exceeded 600 Rust calls at search state 327 and
    `0x80174E10` faulted on a guest write at state 197. A focused replay
    of each state hit the original's 600-call limit with callees enabled
    (words 162 and 95 respectively). The standard 1-1 replay validated
    `0x80164460` 11 times but had only an inconclusive call for `0x80174E10`.
    The remaining 166 had no valid comparisons. Keep this retry separate from the 40-seed
    comparison. Of the original 173, 67 had live evidence in the v37 and
    Tier 6 union, which does not resolve their differential status.
  - The aligned-frame comparison exposed a second subtraction of 0x3FE0
    in `0x800E0540`, `0x800E0C20`, `0x800E0D20` and `0x800E11D0`.
    Their three buffer declarations now use offset 0x20 within the frame
    already established by the runtime. All four passed 40 comparisons each
    with `diff-test --seeds 40`, covering 18/18, 4/4, 10/10 and 10/10 branch
    outcomes respectively.
    None of the four appeared in the 1-1 gate's per-body report.
  - After the receive guard changes, `cargo test --locked -p nsmbw -p native-hooks
    -p diff-test -p frontend -p hle-os --no-fail-fast` passed 10,483 tests
    with six ignored. All 38 script tests and 18 Python tests passed.
    Formatting the first 58 changed Rust files in scratch copies flagged the
    same 55 files in both trees. The receive guard and its new regression
    in `synthetic_sdk_e1.rs` passed their focused format checks. The source
    documentation linter reported 12,833 findings in both trees.
  - `tools/phase_coverage_report.py` counts all 9,926 DOL names from
    `proven_name` and still reads older `chosenName` tables. It now counts
    39,228 default hooks, including hand registrations and untabled RELs.
    Use complete per-body records from UTF-8 or BOM-marked UTF-16 logs.
    To reproduce the cumulative count, export the validated list at
    `d03de9cd` as `base.txt` and run `python -I tools/phase_coverage_report.py
    --validated-list base.txt --validated-list docs/rust-plan/phase2-tier6-validated.txt
    --validated-list docs/rust-plan/phase2-replay-validated.txt`.
    Use lists with matching live REL bases. Repeated PCs count once, even
    if the address also appears in a log supplied with `--sweep-dirs`.
  - The ten `scripts/scenes/tier6-*.txt` cases ran on the first quick build
    with `rust-sweep.ps1 -Budget 16` and the `d03de9cd` validated list as
    `NSMBW_RUST_BODIES_SKIP_FILE`. Across 14,247 remaining hooks, 1,368
    calls validated, zero failed and 10,722 were inconclusive. Append the
    [136 new live PCs](docs/rust-plan/phase2-tier6-validated.txt) to that
    list for the same REL bases. This gives 25,119/39,233 (64.03%) on the
    historical basis, 383 short of exceeding 65%. With the observed bases
    and current registration tables, 25,117/39,228 match. The two older
    SDK entries `0x801ACDB0` and `0x801ACE30` are outside the default set.
    The cannon case added no clean PCs. The two multiplayer targets remain
    open. Clear the skip file before any full gate.
  - On the final build with `NSMBW_RUST_LOCKSTEP_REPLAY=1`, budget 16
    and the same v37 skip file, 1-1 matched 98/98 hashes and 13,216,297,630
    instructions. The 19 positive PCs (32 validations, zero failed, 1,281
    inconclusive) all appeared in the eight clean Tier 6 reruns as well.
    Those eight runs validated 1,681 calls at 196 distinct PCs, with
    7,691 inconclusive. All 136 earlier PCs appeared again. These
    [60 more live PCs](docs/rust-plan/phase2-replay-validated.txt) bring
    the total to 25,179/39,233 (64.18%), 323 short of exceeding 65%.
    The default registration basis gives 25,177/39,228.
  - **Open replay mismatch at `0x80060DB0`.** Exclude the complete
    `t6-4p-pound-pair` and `t6-4p-pound-all` logs from that union.
    They recorded 0 and 5 validations respectively at that address,
    with three failed calls each. The first differing RAM addresses were
    `0x80DFE174` and `0x80DFE3E4` respectively. Both showed Rust bytes
    `0000000100000014` versus original `40ADB00000000000` with no FIFO
    difference. This is a void adapter. The 40-seed differential test
    passed 138 comparisons but covered only 5/12 branch outcomes.
    With replay disabled on the same build, the pair and all-player
    runs left all 3 and 9 calls respectively inconclusive. The bubble
    run had one inconclusive call at `0x80139180` in both modes.
    Reproduced all three pair failures with only `-Set 0x80060DB0`,
    `NSMBW_RUST_LOCKSTEP_REPLAY=1` and `NSMBW_RUST_LOCKSTEP_STATS=1`.
    The nested frame trace contained `0x800D8BB0`. In a throwaway build,
    wrapping its parent in `platform::in_frame(0x800D_8B00, ...)` added
    that frame to the trace and changed the first eight Rust bytes to
    zero. All three failures persisted at the same first difference.
    The experiment was discarded. Identify the writer of `0x80DFE174`
    on each side before changing stack placement or the comparator.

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
