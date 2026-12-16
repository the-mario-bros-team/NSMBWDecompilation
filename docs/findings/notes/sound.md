# Sound: players, pan, voices, memory

Addresses are US `main.dol`. For P1 add `0x140` (from `0x8010F104` on). Source: our own disassembly.

## Pan is the position on the screen

1. `dAudio::cvtSndObjctPos` gives the normalized screen position, -1 = left edge, +1 = right edge. In a level
   (`0x8006A3F0`): `2 * (x - camera centre) / width`. On the world map (`0x8006A5E0`) through
   `GetNormalizedProjectScreenPos`.
2. `NMSndObject<4>::calc` (`0x80046E00`) runs `Snd2DCalc::calc` (`0x8019ECE0`).
3. `0x8019EF90` sets pan (+0x70) to `clamp(x, -1, 1)`, or 0 when the console is set to mono.
4. The object calls `SetPan` on each of its playing sounds.

On the world map, `dWmSeManager_c::execute` (`0x801045A0`) does this again every frame for each walking player.

## Starting a player voice: `0x8019A970`

```
if (GetPlayingSoundCount(player) != 0 && this->vt[+0x1C](...)) return null;   // a sound is in the way (0x80197570)
handle = this->vt[+0x24](id, ...);                                            // startSound
pitch  = (mode (+0xB0) == 3) ? r2-0x529C : r2-0x52A8;
if (handle && handle->mpSound) handle->mpSound->SetPitch(pitch);              // 0x802674B0
return handle;
```

## Wii Remote speaker: `0x8019B220`

The sound's user parameter holds three volumes of 7 bits:

| Bits | Meaning |
|---|---|
| 24 to 30 | Volume in the Wii Remote |
| 16 to 22 | TV volume when it also plays in a remote |
| 8 to 14 | TV volume when it does not |

Remote mask: bit 0 = TV only, bits 1 to 4 = remotes 1 to 4.

## `SoundArchive::SoundInfo` (0x20 bytes)

| Offset | Field |
|---|---|
| 0x00 | File ID |
| 0x04 | Player ID |
| 0x08 | Actor player ID |
| 0x0C | Player priority |
| 0x10 | Volume |
| 0x14 | Remote filter |
| 0x18 | Pan mode |
| 0x1C | Pan curve |

## Where sounds are loaded from

- `detail_GetFileAddress` (`0x80278790`) asks the file manager, then the archive (vtable +0xC), then the table of
  loaded groups. The disc archive's own version (`0x802695F0`) returns null.
- `PrepareSeqImpl` (`0x80279510`) plays from memory if that address is not null; otherwise it streams from disc.
- Only one group, `GROUP_BOOT`, is ever loaded, at boot (`0x8019BBA0`). `SoundHeap::SaveState` runs after it, but
  `LoadState` (`0x8027A470`) is never called.
- `SoundHeap::Alloc` (`0x8027A330`): mutex at +4, frame heap at +0x1C; a block is the size rounded up to 32, plus 0x20.
