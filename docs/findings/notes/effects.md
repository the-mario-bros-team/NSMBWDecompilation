# Effects: how the game groups, stores and draws particles

Addresses are US `main.dol`, as in NSMBWDecompilation. Source: our own disassembly.

## "Wm_" does not mean world map

Effect names such as `Wm_mr_landsmoke`, `Wm_mr_yssweat` or `Wm_mr_halfspin` are used by the **in-level** player
and Yoshi. Several functions were filed under `game::worldmap`, or got a `wm_` name, although they are `dAcPy_c`
(the player in a level) or `daYoshi_c`. The whole range US `0x80126510..0x8014A6F0` is `dAcPy_c` code.

## Spawn helpers

| Function | What it does |
|---|---|
| `0x8008FB60` | One-shot effect for a player |
| `0x8008FBA0` | Held effect (`levelEffect_c`): create if not alive, else move. Called every frame while the action lasts; when the calls stop, the effect ends |
| `0x8008FBF0` | Follow effect (`followEffect_c`): created once, then moved with `follow()` |
| `0x8008FC40`, `0x8008FC80`, `0x8008FCD0` | The same three with the multiplayer name |

All of them store the player number at `r13-0x7C48` during the call and set it back to -1 afterwards. The effect
creator reads it to choose the effect group.

Multiplayer names (`0x8008F920`): with 2 / 3 / 4 active players, `Wm_xx` becomes `Wm_01_` / `Wm_02_` / `Wm_03_`
+ the name without its first 3 letters. `Wm_mr_landsmoke` becomes `Wm_01_mr_landsmoke`. These are lighter versions
from `effect_wnmario_vs.breff`.

## Effect groups

There are 15 groups. `0x80092F10` picks one per emitter:

```
base = (flags & 1) + (flags & 0x8000 ? 2 : 0)        // 0x802D89E0, flags = EmitterDesc user data bytes 2-3
if (dInfo + 0xAFC)      player == -1 ? 7 : (base == 1 ? player + 11 : player + 7)
else if (flags & 0x4000) 6
else if (flags & 0x0800) 5
else if (flags & 0x1000) 4
else if (player != -1 && base == 0) player + 7
else if (player != -1 && base == 1) player + 11
else                     base
```

| Step | Function | Order |
|---|---|---|
| Calculate | `0x80093A50` | 3, 2, 1\*, 11-14, 0\*, 7-10, 4 (\* skipped while `dInfo + 0x394` is set) |
| Draw | `0x80093F10`, jump table `0x80311A74` | 0, 4, 5, 7-10 normal; 1, 11-14 indirect; 2, 3, 6 are 2D |

## Memory

`0x800931F0` creates the pools: 150 effects, 250 emitters, 300 particle managers, 1500 particles.

`0x802D8E70` sets up the EGG `MemoryManager` (0x3C bytes, vtable `0x80350890`): counts at +4 / +C / +14 / +1C, pools
at +8 / +10 / +18 / +20. A pool (0x24 bytes) holds its slots, a free list, an active list, the slot size and a vtable.

| Slot | Size | Vtable |
|---|---|---|
| Effect | 0x138 | `0x80350940` |
| Emitter | 0x158 | `0x80350968` |
| Particle manager | 0xC0 | `0x803509B8` |
| Particle | 0xE4 | `0x80350998` |

In all four, +0x14 is the activity link and +0x1C the vtable pointer.

`MemoryManager` virtuals: +0x10 `AllocEffect` `0x802D9F90`, +0x24 `AllocEmitter` `0x802D9E20`, +0x60 `AllocHeap`
`0x802D9380`.

`nw4r::ef::EffectSystem`: instance at `0x804170D4`, `ActivityList[16]` of 0x1C bytes each.
