# Player models, Yoshi and the rescue bubble

Addresses are US `main.dol` unless marked P1. Source: our own disassembly unless marked.

## Player slots (arrays with one entry per player)

| Address | Content |
|---|---|
| `0x80354E50` | mPlayerEntry: is the player in the game |
| `0x80354E60` | mPlayerType: character |
| `0x80354E80` | mCreateItem: flags, 8 = rescue Toad |
| `0x80354E90` | mRest: lives |
| `0x80429CA8` | Byte with one bit per active player |
| `0x80429CC4` | mKinopioMode: the rescue Toad's power-up |
| `0x802EF308` | Character to model type |

Player 2 of the type table is the **blue** Toad and 3 the **yellow** one (checked on the head textures).

## Model size index (+0x152)

Many comments call model +0x152 a "terrain byte", "route byte" or "player index". It is the power-up size index.
The table `0x80370DA8` is `dPyMdlMng_c::m_hio.m_08` = {1, 1, 1, 0.6, 1, 1, 1}, so only Mini Mario (3) is scaled.
The constructor at `0x8005DB00` fills it.

## Animations

- Animation table `0x802F1350`: 177 entries of 0x24 bytes: name, ride name, Yoshi name, penguin name, play once,
  speed, blend, face mode, flags (0x40 = keep the step phase).
- Face table `0x802F1250`: 14 entries of 16 bytes: name, loop or once, speed, frame.
- Joints of Mario, Luigi and Toad: 0 = root, 1 = skl_root, 4 = ankle_l1, 7 = ankle_r1, 8 = spin, 11 = wrist_l1,
  14 = wrist_r1, 15 = cap (Toad: face_1).

## `dPlayerMdl_c`

The functions called `water_actor_*` and the "four-player star-colour layout" are the player model:

| Function | What it is |
|---|---|
| `0x800D2DD0` | Constructor; node callbacks at +0x794 and +0x79C |
| `0x800D3280` | `initialize`: sets the callbacks on the bodies and the propeller head |
| `0x800D3380` | `createPlayerModel`: body and head models |
| `0x800D36E0` | `_calc`: body, then head = joint matrix x scale (+0x138) |
| `0x800D3BF0` | `setTexAnmType`: face animation |
| `0x800D5DD0` | `setAnm`: body animation |
| `0x800D7480..0x800D8510` | `dPropelParts_c`, the propeller on the helmet |

## `daYoshi_c` and its rider

Addresses are P1 (US = P1 - 0x140).

- +0x1524 = unique ID of the rider's actor. `0x8014EAF0` returns that actor.
- Getting on `0x8014EB70`, getting off `0x8014ECC0`, player number `0x8014ED80`.
- `setDamage2` `0x801515B0`:

```
if status 4 or 6: nothing
type 3..6:  rider->setDamage(...)
type 17:    setReductionScale
otherwise:  rider invincible for 127 frames, rider->setJump (thrown off), Yoshi runs away (DamageRun)
```

The names `wm_secondary_target`, `wm_attach_complete`, `wm_attach_cancel` and `wm_set_attach_variant` in the repo are
these four functions: `getPlayerRideOn`, `setRideOnPlayer`, `setRideOffPlayer` and `setPlrNo`.

## Rescue bubble: `daEnHatenaBalloon_c`

The "course-background controller with lanes" (US `0x80112B30..0x80113E40`) is the bubble a player sits in after
losing a life.

`remocon_speed_set` (`0x80112F50`), on every shake:

```
target = searchNearPlayer(&delta);  if (!target) return;
dx = (target.x <= this.x)        ? -1 : +1;     // position +0xE8 by 0.45, speed +0x10C by 1.8
dy = (target.y <= this.y + 16.0) ? -1 : +1;     // position +0xEC by 0.3,  speed +0x7CC by 0.9
// with the small-data flag bit 0x40: 0.63 / 2.52 and 0.42 / 1.26
```

`searchNearPlayerNormal` (`0x800647A0`) only looks at players whose bit is set in `0x80429CA8`. It starts with the
constant 1.0e9 at `0x8042BB38`.

Draw order (P1 `0x80110A10`): back disc, player, dome. The player is drawn at scale 0.9 with a Y offset per power-up:
{0, -4, -4, 4, -6, -2, -4} (P1 `0x802F51D0`).
