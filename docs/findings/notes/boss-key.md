# Boss key: `daCastleBossKey_c` (d_basesNP)

Addresses are P1. For the address in NSMBWDecompilation subtract `0x16D680`. Source: our own disassembly, plus the
model file `key_boss_castle.arc`.

The model is `key_boss_castle`. Its origin is at the bottom of the key and it is 28 units tall, so `getCenter`
(`0x807D9DA0`) adds (0, 14, 0).

## States

| State | Init / execute | What happens |
|---|---|---|
| DemoWait | `0x807D9E40` / `0x807D9E60` | Hidden, waits for the boss demo |
| DemoFall | `0x807D9E70` / `0x807D9EF0` | Speed y -0.5, turns 0x400 per frame, effects `Wm_ob_keyfall` and `Wm_ob_keywait`, sound 0x2FE |
| DemoWaft | `0x807D9FD0` / `0x807DA020` | Floats: y = base - 10 * sin(phase), phase + 0x100 per frame; turns 0x400 per frame |
| DemoRise | `0x807DA110` / `0x807DA160` | Speed y 6.0, up to +1600 |
| DemoCatch | `0x807DA1C0` / `0x807DA310` | Pops up when touched: speed y 3.5, gravity -0.185, limit -6, turns 0x1B58 per frame. Hidden again once it falls below its start height |
| DemoFlaunt | `0x807DA3A0` / `0x807DA3F0` | In the player's hand (below) |
| DemoInvisible | `0x807DA4E0` / `0x807DA510` | Hidden at the end |

## Getting the key

1. Touch callback `0x807D9520`, only during DemoFall and DemoWaft: boss demo +0x454 = 1, +0x458 = the player; state
   DemoCatch; effect `Wm_ob_keyget01`, sound 0x2FF.
2. Castle boss demo step machine `0x807DBF70` (step +0x360, timer +0x3D0): waits 20 frames, then calls
   `setControlDemoCutscene` (P1 `0x80052290`) with 4 for the player who touched it and 2 for everyone else. The demo
   timer is 260 frames.
3. When the player's animation is 148 (`boss_key_get`), the key enters DemoFlaunt: scale 0.01, a 42-frame timer,
   then visible, growing by 0.1 per frame up to 1.0.
4. When that animation ends, `0x807D9DD0` starts the sparkle `Wm_ob_keyget02` and sound 0x300.

## Where the key is drawn in the hand

`draw` (`0x807D99A0`): the player's joint 11 matrix (normalized) x translation (27 or 25, 0.1, 0.3) x rotation
(0, 24, 90 degrees).

Constants in read-only data (section 4, offset 0x28A8): 27, 25, 0.1, 0.3, 90, 24, 0.01, 3.5, 0.185, 14, 1600, -6.
