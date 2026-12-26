# Phase 1 REL ownership and actor field audit

The Phase 1 inventory now accounts for **7,649 of 7,649 REL functions**
that started without a class owner. Join the [name table](phase1-name-table.tsv),
[generated class table](phase1-rel-owners.tsv), and [29 audited rows](phase1-rel-ownership-audit.tsv)
on the REL module and synthetic address. The generated class table is an input
to source relocation. The audit records shared ownership and receiver evidence.

| REL | Generated class rows | Audited rows | Total |
| --- | ---: | ---: | ---: |
| `d_basesNP` | 4,202 | 10 | 4,212 |
| `d_en_bossNP` | 652 | 6 | 658 |
| `d_enemiesNP` | 2,738 | 7 | 2,745 |
| `d_profileNP` | 28 | 6 | 34 |
| **Total** | **7,620** | **29** | **7,649** |

## Ownership and name evidence

- **24 module routines.** The four REL entry points run module-level
  initializer tables. Their associated functions push and drain module
  registries, publish or clear the profile descriptor, provide empty hooks,
  or release storage for multiple callers. The module is the owner.
  [Bases](../../src/game/bases.rs) · [Bosses](../../src/game/bosses.rs) ·
  [Enemies](../../src/game/enemies.rs) · [Profile](../../src/game/profile.rs)
- **Two shared Lift callbacks.** The factories at `0x806cd050` and
  `0x806cd210` both allocate `0x9b38` bytes and install vtable
  `0x807fa1a8`. The callbacks at `0x806cd6e0` and `0x806cd720`
  operate on their shared layout. The table records both lift classes.
  [Normal factory](../../src/objects/lifts/lift_objbg_h_move.rs) ·
  [Big factory](../../src/objects/lifts/lift_objbg_h_move_big.rs) ·
  [Callbacks](../../src/game/bases.rs)
- **Three queries on `daWmMap_c`.** The `WM_MAP` profile identifies the
  factory at `0x80771500`. Its constructor at `0x80771540` installs
  `0x808172a8` and builds arrays at `+0x3394` and `+0x5c7f4` with
  strides `0x16518` and `0x3f08`. Map setup at `0x80771a10` initializes
  the selector at `+0x338c` and publishes the same pointer at
  `0x8042a18c`. The world-map player passes that pointer to all three
  queries. This proves the receiver class. The link record and key semantics,
  and the original member names, remain open.
  [Profile](phase1-rel-profiles.tsv) · [Factory](../../src/rel_fill/bases_11.rs) ·
  [Constructor](../../src/world_map/map.rs) · [Setup](../../src/rel_hand/batch_07.rs) ·
  [Call sites](../../src/world_map/player.rs)

The audited name-table rows keep their original provenance. In particular,
the five Lift and world-map rows have no sourced name. Their Rust bodies
support these descriptions:

| Synthetic address | Body evidence |
| --- | --- |
| `0x806cd6e0` | When the flag at `+0x9b34` is clear, passes the `+0x3d4` subobject to a helper. |
| `0x806cd720` | Calls cleanup helpers for the `+0x3d4` and `+0x9a0c` subobjects. |
| `0x80772280` | Queries the two map arrays and converts the returned record to a boolean result. |
| `0x80772300` | Uses the same two query calls and returns the record that the caller reads. |
| `0x80772370` | Scans area records for a key pair. The supported result is a boolean match. |

## Layout field promotions

The audit prioritizes layouts used across the actor, enemy, player, and
collision code. Each row records a proposed name or the reason to defer.
The JSON notes use the existing field names and storage definitions. Promotion
to a Rust field identifier still requires the typed and gated use specified
in [FIELD_NAMES.md](FIELD_NAMES.md).

| Layout field | Name or decision | Rust evidence |
| --- | --- | --- |
| `dActor_c +0x34a` | `background_squeeze_check_mask` | The actor constructor clears it. The rider pass sets bit 2, and the background squeeze check tests bits 0 through 3 against background collision predicates. [Actor](../../src/actors/base/actor.rs) · [Rider pass](../../src/objects/lifts/lift_ride_move.rs) |
| `dEn_c +0x50c` | Defer | Pre-execute decrements this byte while death is not pending. The expiry action is unproven. [Enemy base](../../src/actors/base/enemy_base.rs) |
| `dEn_c +0x51c` | `holder_ptr` | The constructor stores the guest address of a four-byte allocation. The destructor calls the pointed-to object's virtual release function. [Enemy base](../../src/actors/base/enemy_base.rs) |
| `daPlBase_c +0x1035` | `cc_line_kind` | `getCcLineKind` reads the byte when the relevant flags are set. `endAmiRollAction` assigns values 1 and 2. [Player base](../../src/player/player_base.rs) · [Player](../../src/player/player.rs) |
| `daPlBase_c +0x1080` | `tread_count` | `clearTreadCount` stores zero, and `calcTreadCount` increments after a signed limit check. The byte storage stays as documented. [Player base](../../src/player/player_base.rs) |
| `daPlBase_c +0x1404` | `has_horizontal_cc_player_rev` | The collision code sets it when initializing the horizontal adjustment and checks it before applying that adjustment. The reset clears it with the accumulator. [Player base](../../src/player/player_base.rs) |
| `dAcPy_c +0x1dc8` | `hang_direction_index` | Hang move indexes its direction table with the byte and toggles bit 0. Hang wait uses the byte as a direction-table index too. [Player](../../src/player/player.rs) |
| `dAcPy_c +0x2061` | `swim_action_substate` | Normal, penguin, and fire swim actions branch on it. Swim setup clears it and the action handlers update it. [Player](../../src/player/player.rs) |
| `dAcPy_c +0x2a78` | `carried_actor_id` | Spin-lift reserve stores the target's `FBase::id`, the carry test compares the ID, and cancel resolves and clears it. The enemy ice callback independently resolves it. [Player](../../src/player/player.rs) · [Enemy base](../../src/actors/base/enemy_base.rs) |
| `dCc_c +0x24` | Defer a shape-independent name | The box/circle resolver interprets it as radius for a circle and as Y half-extent for a box. [Collision resolver](../../src/game/stage.rs) |
| `dCc_c +0x28` | Defer a shape-independent name | The same resolver uses it as X half-extent for a box. Uses on other shapes remain unaudited. [Collision resolver](../../src/game/stage.rs) |
