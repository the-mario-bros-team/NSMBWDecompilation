# Native engine

`NativeEngine::boot` takes save bytes, a course unlock graph, and optional campaign rules. Register courses with `register_course`. Each course supplies its parsed stage, collision grid, spawn, goal regions, and optional Star Coin regions. The caller can also supply screen layouts, cue effects, and a decoded BRSTM stream.

Drive the controller by calling `tick` 60 times per second with menu commands or player inputs. Each successful call returns UI draw commands, the latest world frame when present, and 800 signed 16-bit stereo PCM frames at 48 kHz. While paused, the world frame stays visible and the audio and gameplay cursors stop. Persist the returned `committed_save` bytes on clear, game over, or quick save and pass them to `boot` to resume campaign progress.

`snapshot` captures an in-process checkpoint of the runtime, mixer, menu, and course catalog. Pass it to `from_snapshot` or `load_snapshot` to resume at the exact frame and audio cursor. Use the save bytes for persistence across process restarts.

## Software rendering and import

Create a reusable `rasterizer::Framebuffer` with `Resolution::R640x360`, `R854x480`, `R1280x720`, or `R1920x1080`. The 720p and 1080p presets replicate each pixel of the 640×360 framebuffer by 2×2 and 3×3 respectively. Call `render(&frame)` after a tick. `rgba()` returns tightly packed pixels in row order, `pixel_digest()` hashes those bytes, and `write_png` and `write_ppm` accept any `std::io::Write`. The renderer uses procedural markers, a bitmap font, and no texture assets.

For an authored course, call `retail_bridge::CourseArchive::parse` with the archive bytes and `register` with the desired file, entrance, tilesets, grid dimensions, and gameplay rules. Registration expands the chosen collision layer and retains the visible placement layers. The selected entrance determines the starting zone and spawn. `retail_bridge::boot_from_save` validates the save image and highlights the header-selected slot.

Use `save_archive_bytes` for a versioned, checksummed native save that preserves all three profiles and their quick slots. Both save formats can be opened by `boot_from_save`. Pass a separately kept backup to `boot_from_save_with_backup` to recover a corrupt input.

## Native demo and benchmark

Run the standalone `native-nsmbw` binary from this crate. The demo uses an original training course and procedural sound effects. It advances one simulation tick at a time, without wall-clock pacing.

```text
cargo run --manifest-path crates/native-engine/Cargo.toml --bin native-nsmbw -- --headless-demo --ticks 180 --out-png demo.png --out-wav demo.wav --width 854 --height 480
cargo run --release --manifest-path crates/native-engine/Cargo.toml --bin native-nsmbw -- --benchmark-ticks 120
```

The demo prints a JSON object with the final framebuffer FNV-1a digest, the digest of all interleaved PCM bytes, and the final runtime snapshot digest. To control playback, pass `--inputs` with one character per tick: `.` idles, `l` or `r` moves, `j` jumps, and `L` or `R` moves and jumps. Export paths must be new files.

Use `--benchmark-campaign` to time the four-seat, nine-world smoke route, including save reload, boss and bubble milestones, and the credits. It defaults to 2,800 ticks and returns a nonzero exit status if it runs out of ticks before completion.

The benchmark times engine ticks, rasterization, and an independent stereo mixer workload. It reports whether the warmed raster scratch capacities stayed stable. The framebuffer reuses its pixel, sprite-order and spotlight buffers as long as the scene fits those capacities.

Start a `PartyReplay` with `NativeEngine::start_demo` during an active stage. Each gameplay tick uses one recorded input for each seat. Send `Command::TakeOverDemo` with live input to hand off on that tick. Pause and snapshots preserve the demo cursor.

Register a `RoomReverb` preset by course and area with `register_room_audio`. Echo follows panned effects and freezes during pause. Mixer music and effects mutes leave playback cursors running, and an active voice handle can be muted or gain-ramped independently.

Use `--out-ppm` for an uncompressed screenshot, alongside the existing PNG and 48 kHz stereo WAV exports. PNG and PPM capture the final frame unless `--screenshot-tick N` specifies a 1-based frame. WAV still covers the whole run.

Use `--speedrun` for course-attempt and cumulative world timers. Only gameplay ticks count. Supply `--ghost-replay PATH` with a single-course input replay from the same start and party. The reference is simulated independently, and the lead seat is drawn when it is in the live player’s zone. A finished reference enables a personal-best time and a signed finish delta. Ghosts and timers survive in-process engine snapshots.

`--hud-palette high-contrast` adds dark text backdrops. `--hud-palette colorblind` remaps warm and green signals to amber and blue. `--sound-captions` labels recent gameplay cues regardless of audio gain.

`--validate-pack PATH` checks one authored U8 archive or every top-level `.arc` in a directory. Supply referenced collision sets with `--tileset SLOT PATH` and profile names or rules with the same arguments as gameplay. The check validates zone and entrance references and runs the native import for each course file's default entrance. It emits JSON counts after all imports succeed.

## Rollback simulation and challenge runs

Create a `rollback::NativeRollback` from an active two- to four-seat stage. Submit each tick's connected-seat mask and known inputs with `push`. Correct missing inputs by tick and seat with `receive`. The rollback window is bounded and applies backpressure if missing inputs prevent confirmation. The preview labels the latest input arrival delay and rollback depth. Only `drain_confirmed` delivers audio and save commits. Co-op reserves all seats at stage entry so reconnecting players with lives remaining can rejoin in a rescue bubble.

`--boss-rush` chains nine authored arenas and ends at the ninth round's results. The default driver attacks exposed targets, then moves to the clear objective. Pass `--low-gravity` for 55% gravity, `--time-attack` for a 45-second ceiling, or `--ironman` to end the attempt on the first party hazard hit.

A complete profile shows five badges for the finale, course clears, regular coins, bonus coins, and all exits. Five stars shine when the profile has never used assistance. The versioned native save archive preserves the distinction between an offered guide and an activated guide. Legacy saves without that distinction are interpreted conservatively.

## Native authored courses

Run `--author-course OUTPUT --blueprint-source SOURCE` to build a native course image, or omit the source path to enter the same commands on standard input. The builder encodes the course, reloads it, and compares both simulations. `--validate-authored-course PATH` repeats the round-trip check on a saved image. Set `--ticks` and `--inputs` to exercise transitions between areas.

An authoring line starts with `course WIDTH HEIGHT SECONDS`, then defines the zones, entries, tiles, actors, links, and the goal. Zone bounds, goal bounds, and link triggers are in world units. Tiles, entrances, and actors use grid cells.

```text
course 32 16 90
zone 1 0 0 256 256
zone 2 256 0 256 256
entry 1 1 3 2
entry 2 2 17 2
start 1
link door 1 2 26 0 64 110
goal 420 0 40 140
tile 0 0 solid right
actor 2 patrol 18 2
modifiers 2 1 0.5 0.7 80
```

The modifiers row takes zone, wind, conveyor, retained quicksand momentum, and spotlight radius. Use a dash for an optional modifier. The native authoring format uses the same actor rules and simulation as the engine.

Four-seat speedrun HUDs show each player's arrival split or their co-op status. Arena telegraphs show remaining phase ticks and numeric health. `Keybinds::assign` validates collisions across a shared keyboard and separately addressed controllers. Register a `ZoneAcoustics` preset per area to fade its reverb, music low-pass, and effects-triggered music ducking without resetting the music cursor.

## User-supplied extraction compatibility

`--audit-retail GAME-DIR [--ticks N]` scans the extraction's Stage archives, optionally uses typed world-map routes and the sound archive's cue table for metadata counts, and exercises each course file whose default entrance and collision objects the native importer can load. The audit defaults to one tick per file and reports parsed, rejected and simulated files separately. Secondary course files can be previewed at their recorded inbound entrances when their default entry leads elsewhere. The summary counts preview entries and distinct route-table worlds. The input may be the extraction root or its files directory.

`--play-retail-course GAME-DIR STAGE` runs one supplied archive through the existing native adapter and accepts the normal deterministic replay and export options. It resolves collision tilesets inside the extraction. Supply `--actor-profiles` and `--actor-rules` to attach authored behaviors. Unbound placements remain markers. Route and sound tables are counted as metadata, and the playback uses the native adapter's original cue effects.

Register `ZoneModifiers` by course and area for gusts, moving ground, quicksand drag, or an overridden spotlight radius. Engine snapshots and runtime snapshots preserve the modifiers.

Open settings from pause or with `MenuAction::Settings`. Audio, input mapping, display and captions persist through `settings_bytes` and `load_settings`. On the world map, `MenuAction::Hints` opens a shop that spends Star Coin credit without removing it from campaign progress. Purchase flags belong to each profile in the settings image. Call `register_hint_movie` with an authored party replay and `Command::PlayHint` during the stage to view it.

Use `set_bgm_loop_crossfade_ms` to blend the end of supplied looping streams into the start around their existing loop markers. The mixer shares this policy with adaptive stems and retains each playback cursor.

## Authored archive and campaign replay

`--course-archive PATH --goal X,Y,W,H --ticks N` plays one caller-authored U8 course. The goal specifies the lower-left corner and size in native world units. Set `--course-file N` or `--entrance N` to override the defaults. Pass each authored collision tileset with `--tileset SLOT PATH` (slots 0–3). The bridge reads the collision table and tile-object commands from the supplied archive. Use `--save-in PATH` to select a slot from an existing save image and `--out-save PATH` to export the resulting save.

Use `--script PATH` for a text input recording. It accepts the compact controls above, whitespace, line comments beginning with `#`, and repeats such as `R r*90 . j*2`. One action runs per tick, and input becomes neutral once the script ends. The `replay_digest` in the JSON summary covers the ordered world, UI, and PCM output digests for every tick.

`--campaign-soak --ticks 400` runs five original courses. It reopens the engine from committed save bytes after the fourth clear, then follows the saved next-world unlock. The summary reports how many courses cleared and how many save reloads occurred. PNG, WAV, and save output flags also work in this mode.

## Match presentation and audio

Choose Coin Battle or Free-for-All after selecting 2–4 players in the engine screen flow. Coin Battle ranks collected coins. Free-for-All ranks score, including descending player contacts. Competitive rounds display standings and tied winners at the finish independently of campaign save progress.

The engine accepts caller-supplied PCM16 WAV or BRSTM streams through `BrstmStreamPlayer::decode`. Install compatible base and percussion tracks together to start their cursors in sync. Mounted companions enable percussion, the stage timer controls hurry speed, and the local listener's water state controls filtering. Call `set_invincibility_music` to control an optional priority track. Checkpoints preserve the mix and playback cursors.

Pass a `native_ui::localized::LocalizedBmg` catalog and a course message key to show a localized map banner. The catalog uses English as a fallback and decodes only the escape actions bound by its caller. UI commands carry the original Unicode text, with width-aware wrapping and clipping.

## Encounters, inventory, and saves

`--boss-demo --ticks 320` runs an original bridge arena. The default driver launches projectiles during open attack windows and walks to the switch and exit after victory. Native course authors can register an `ArenaSpec` for a story course, with boss bounds, a key or switch region, and optional bridge cells to remove. Encounter health and phase appear in the HUD. Both the encounter and in-flight projectiles are retained in engine checkpoints.

Pass `--save-slot 1|2|3` to select a file at boot and `--multiplayer 1..4` to set the party size. The native file picker shows regular and quick-save presence. Copy and erase return committed save bytes through `EngineFrame`; the caller controls persistence. `--out-save` writes a new file.

Authors can register a gift house on a dedicated map node. Collecting its gift records the visit in that file, and the world-map HUD shows the updated stock. `Command::UseStock` equips a party member for the next stage. A Star primes a timed effect for the next stage in the current engine session. The Star Road banner announces newly opened courses using the existing per-world 24-coin gates.

Run the standalone tests with `cargo test --manifest-path crates/native-engine/Cargo.toml`.

## Authored course play

Story co-op players can set `Input::bubble` to float in a rescue bubble. Contact from an active teammate releases them. A hazard costs a life. Players with a life left enter a bubble when the party can still rescue them. An all-bubbled party ends the attempt.

Use `register_course_features` or `CourseArchive::register_with_features` to supply an authored midpoint checkpoint, an optional glider, and timed assist inputs. Midpoint checkpoints preserve the current attempt's progress and respawn eligible players after a hazard wipeout. Engine snapshots preserve the active checkpoint, bubble timers, glider pickups, thrown seed, and assist cursor.

Set `Input::interact` to mount the glider and collect nearby fruit or seeds. Hold jump in midair for a short burst of lift. A second interaction throws a carried seed, and every three fruits grant a power reward. An authored solo assist is available after eight course losses. `Command::StartAssist` starts the route and `Command::StopAssist` returns control. The compact replay inputs `b` and `i` map to bubble and interact.

Register `StageDynamics` with `NativeEngine::register_stage_dynamics` to enable the optional movement kit and autoscroll. For running jumps, press jump again shortly after each landing to chain three launch heights. Press jump from a wall slide to push away, or spin for a ground launch or one midair boost. Crouch and interact together to dismount the glider. While mounted, interact can capture a compatible carry prop within forward reach. Checkpoints and engine snapshots preserve course progress, and snapshots preserve movement inputs, momentum, and camera timing.

Use `NativeEngine::boot_from_worldmap` with parsed map sections and explicit node-to-course bindings. Bind secret-exit routes separately. On the world map, Next and Previous follow available forward and backward route edges. Loaded zone background IDs select variations of the software rasterizer's procedural scenery.

## Authored events and tile behaviors

Use `NativeEngine::register_course_events` after registering a story course. Define location rectangles in native world coordinates with Y up. Repeated location IDs form one trigger region. Switches apply set, clear, or toggle operations to channels 0 through 63 in declaration order. An entry switch fires when the region changes from empty to occupied by walking players. An interact switch fires on a fresh press by a walking player in the region. Each switch can fire once per tick, even with several players present.

Use `CourseArchive::register_with_tile_behaviors` to override the collision layer by source tile ID (tileset slot times 256 plus tile index). `TileCell::for_kind` provides solid ground, coins, breakable and question block contact, hazard, conduit, ice, and water. `TileCell::on_slope` adds a slope. Water and ice use the same swimming and traction paths as authored rectangular environments. Hazard tiles use the existing life-loss and checkpoint flow.

A conduit route starts in a location with a pipe tile and ends at the center of one destination rectangle. A fresh interact press uses the route if its optional channel is set. Switches are evaluated before routes. Save-state snapshots keep the live channel mask and entry-switch occupancy, and starting a course initializes them again from the authored configuration.

### Authored area links and four-player play

Use `NativeEngine::register_area_links` for a course whose parsed stage file contains several areas. Each `AreaLink` supplies its source area, a rectangle in world coordinates, pipe or door kind, and an existing destination entrance in the same course file. A fresh interact press in that rectangle moves the party together. For the archive CLI, pass `--area-links PATH` with one `AREA pipe|door ENTRANCE X,Y,W,H` row per link. Use native world coordinates with Y up. Area visits preserve actor and checkpoint state. The timer, power-ups, stock, medals, and teammate bubble state travel with the party.

Walking teammates can bounce off each other in story co-op. The course commits one save when the party clears. Stage and pause HUD cards show each seat's status, coins, lives, and score. The world map shows medal slots and clear status for the selected course.

`ramp_audio_bus_q15` can ramp music and effects levels independently. Player movement and actor cues retain their emitting world X coordinate, so a shared stereo mix can pan each teammate's effects independently. The adaptive music keeps its tempo change on the low timer and uses the underwater filter when at least half the active listeners are submerged.

## Party replay and nine-world progression

`--course-arc PATH --ticks N` runs a caller-authored U8 course through the same archive adapter as `--course-archive`. Supply collision tilesets with `--tileset SLOT PATH` when the selected layer references them. Use `--goal X,Y,W,H` to test a finish region. Omitting it runs the simulation without a reachable exit.

Use `--record-replay PATH` to record the controls sent to each party slot. Version 2 tapes store input changes, a seed, an eight-byte state and frame digest per tick, and the original run-level seal. `--verify-replay PATH` requires a sealed recording and compares an independent simulation. A version 2 mismatch reports the first divergent zero-based tick. `--play-replay PATH` accepts old tapes and infers the party size and tick count. Both commands check seals when present.

Playback defaults to the demo. For a campaign, arena, or archive run, supply the same mode and setup options used for recording. `--seed N` selects the procedural render variation for the run. Playback uses the seed from the tape. `--verify-determinism` compares a second run when recording or playing with scripted input. `--summary-json PATH` writes the same JSON report printed to standard output.

`Campaign::original` supplies a nine-world roster and route graph for original courses. The regular route runs through each world's ambush arena and castle. Secret exits open optional cannon nodes, which activate on the map and save their destination unlock. Stage authors supply the course geometry and register an arena for each ambush. The active save profile exposes five badges for the finale, regular clears, regular coins, bonus coins, and all exits.

## Navigation and positional sound

In the controller, use `MenuAction::Courses` on the world map to browse courses, and `MenuAction::Characters` to choose an appearance for each player. The browser shows which courses are locked. `MenuAction::Controls` opens the available control hints and returns to the same menu and focus. Character choices affect the rendered party appearance.

`set_spatial_sound` positions an effect at the lead player's X coordinate when it plays. The camera is the listener, and the supplied range sets where the effect becomes inaudible. `set_sound` retains its fixed panning. Hard pause is silent by default. Opt into a ducked base-music preview with `set_pause_duck_q15(Some(gain))`; it uses its own cursor while the game and stage audio stay frozen.

## Multi-zone archives and the full-suite smoke

The archive adapter keeps world coordinates for tiles, actors, entrances, and render commands. For archives whose origin-based extent would allocate more than 1,048,576 cells, it builds a bounded dense window around the selected entrance. An oversized starting zone uses at most 256 by 256 cells around that entrance. Use `--entrance N` to exercise a different zone in a very large archive.

Run the complete authored verification with:

```text
native-nsmbw --full-suite-smoke --out-png smoke.png --out-wav smoke.wav --summary-json smoke.json
```

The run plays all nine worlds, takes the six secret cannon routes, clears the eight ambushes and final arena, and earns all five profile badges. It verifies a one-time gift house grant, a save reload, teammate bubble rescue, and audible stereo panning. The route ends on the credits screen with the final save bytes intact. A second simulation compares the frame and native state against the recorded input on every tick. Use `--record-replay` and `--play-replay` with the same mode to save or verify the input recording. The smoke defaults to file 3 and a two-player party.

## Authored actor profiles and inventory

`--audit-course-actors PATH` reads one archive or the `.arc` files in a directory and reports aggregate sprite instances, type frequencies, and unreadable archives. With `--actor-rules PATH`, the report also counts instances and archives with declared rules. These counts measure declared profile rules. Course geometry, tileset behavior, and retail gameplay compatibility have separate coverage requirements.

For caller-authored courses, `--course-arc PATH --actor-rules RULES --ticks N` uses a text file with a profile number or declared profile name and one behavior per line. Blank lines and comments beginning with `#` are accepted. Rules run in story mode, and profiles with no rule remain markers.

| Behavior | Interaction |
|---|---|
| `pickup` | Collect one coin on contact. |
| `patrol` | Stomp a short-range walker. Side contact knocks the player back. |
| `launch-pad` | Bounce on landing. |
| `reward-block` | Bump from below for one coin. The spent block stays solid. |
| `breakable-block` | Bump from below to clear the block and earn points. |
| `rolling-hazard` | Stomp to set the obstacle rolling. |
| `rising-hazard` | Contact causes knockback during the extended part of its cycle. |
| `transit-gate` | Place exactly two gates with the same profile in one area. A fresh interact press next to a gate moves the player to its partner. |
| `moving-platform` | Land on the platform to ride it horizontally. |
| `checkpoint` | Touch to record a story respawn point. |
| `exit` | Touch to request a normal course clear. Existing course clear conditions still apply. |
| `flare-pickup`, `frost-pickup` | Equip a fire or ice shot. A fresh ability press fires once. Ice briefly freezes hostile actors. |
| `rotor-pickup`, `current-pickup`, `compact-pickup` | Equip an aerial lift, stronger swim movement, or a narrower high-jumping form. The compact form needs a ground pound to defeat a patrol from above. |
| `shield-pickup` | Temporarily defeat hostile actors on contact. |
| `kickable-prop` | Stomp to launch, or interact to carry, then interact again to throw. A moving prop can hit a hostile actor. |
| `falling-mass` | A timed falling obstacle returns to its starting height. |
| `orbit-platform`, `swing-platform`, `balance-platform` | Ride a cyclic or swinging platform, or one that lowers under a rider and rises when empty. |
| `medal-1`, `medal-2`, `medal-3` | Collect one of the course's three medal slots. Geometric and actor pickups share those slots. |
| `scoring-exit` | Touch the beacon to start a short scoring animation, then clear through the normal save path. |

Crouching on a floor slope slides downhill. Input scripts accept `s` for an ability or shot, `c` to crouch, and `p` for a ground pound. Advanced actor snapshots preserve carried props, projectiles, frozen hazards, medals, and the scoring exit timer.

Provide `--actor-profiles ALIASES` with either `--course-arc` or `--audit-course-actors` to separate a course's sprite type from its native profile ID. Each row contains two decimal numbers, sprite type followed by profile ID, and an optional name such as `7 1001 ridge-cache`. Use `ridge-cache reward-block` or `1001 reward-block` in the rules file. Names start with an ASCII letter and can contain letters, digits, hyphens, and underscores. Several sprite types can point to one profile, with one unique name per named profile. An explicit manifest uses only listed aliases for behavior, while unlisted sprites remain visible as static markers in their area. Omitting the manifest retains the authored archive's identity convention.

The audit reports `profile_alias_instances`, `profile_alias_types`, and `archives_with_all_profile_aliases` for records with explicit IDs. It reports `profile_name_instances`, `profile_name_types`, and `archives_with_all_profile_names` for the subset with an authored name. Types are distinct source sprite IDs, including when several share a profile. Each frequency row reports its explicit `profile_alias`, its `profile_name` when present, and whether the supplied rules declare a behavior for the profile. A declared behavior count is independent of identity coverage and does not measure gameplay compatibility. Complete-archive counts apply to parsed archives containing sprite records.

### Lookup source notes

The translation of `dActor_c::construct` at main.dol `0x80064610` forwards the profile argument to the inner constructor (`src/actors/base/actor.rs`). The translation of `0x800D90C0` looks up a section entry by its byte ID (`src/stage/rail.rs`, also identified in the function ledger). The `d_basesNP` helper at synthetic module address `0x806514D0` passes a fixed profile to the constructor and supplies the section-derived resource as a separate argument (`src/stage/big_hana_mgr.rs`). These references establish the lookup and constructor roles. The general retail sprite-to-profile table address is unverified by these call sites.

Round 38 playback and diagnostic controls

- Use `--press-file PATH` or `--script PATH.press` for field-indexed macros. The syntax is `[p1:|p2:|p3:|p4:]frame:buttons[:duration]`, with six frames per hold by default, `+` for simultaneous buttons, and `#` for comments. The native stage driver interprets a sideways Wii Remote: Up/Down move left/right, Right crouches, 2 jumps, 1/B interact, A bubbles, and Shake spins. System and menu-only buttons are neutral in this driver. Emulator restart directives are rejected. Macro ticks start at native stage entry, so scripts timed for a retail title sequence will keep those initial idle ticks.
- `native_runtime::quick_slots::QuickSlots` provides ten rotating in-memory slots, one-frame runtime stepping and a cursor restored with the snapshot. The CLI replay recorder still produces the existing party replay format.
- For opt-in category rules, an actor alias line may include a fourth field, `sprite_id profile_id name category`. A rule line such as `@collectible pickup` resolves each profile assigned that category by the manifest. A rule naming a profile or profile ID takes precedence. Unmapped entries remain markers.
- `--out-wav`, `--out-music-wav` and `--out-sfx-wav` write same-length 48 kHz stereo PCM outputs from one mix pass. Optional `--bgm`, `--victory-fanfare` and `--castle-fanfare` take supplied WAV or BRSTM streams. Stems include bus gain, master gain, and independent limiting.
- `--debug-osd` adds tick, modifier, rollback and quick-slot rows. A live host can supply measured FPS and active rollback or slot values through `NativeEngine::set_debug_overlay`. Headless output leaves unavailable measurements blank to keep replay output deterministic. `--menu-motion` enables a brief menu entrance fade while navigation stays responsive.
