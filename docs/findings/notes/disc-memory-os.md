# Disc loading, memory and OS functions

Addresses are P1 `main.dol`; US = P1 - 0x140 here, except `0x8008F1B0`, which is the same. Source: our own
disassembly unless marked.

## Loading a file

- `mDvd_command_c::waitDone` (`0x8016B630`): `while (!mDone) OSSleepThread(&queue);` with interrupts on.
  `done` (`0x8016B610`): `mDone = 1; OSWakeupThread(&queue);`. If the wake-up comes between the check and the sleep,
  the waiting thread never wakes up. A port that waits on the main thread should do both with interrupts off.
- `mDvd_toMainRam_c` (constructor `0x8016C030`): direction 0 becomes the default byte `0x80429760`, which is 1.
  `execute` (`0x8016C1B0`): direction 1 allocates from the start of the heap, anything else from the
  end. `MEMAllocFromExpHeapEx` (`0x801D45A0`) does the latter for a negative alignment.
- `dDvd::loader_c::request` (`0x8008F1B0`): when a load fails it throws the command away and returns null, and the
  next call starts over. A missing file is therefore tried again every frame, for ever.

In the repo these are the `mount_cmd_*`, `mount_queue_*`, `mount_arc_cmd_*` and `ddyl_slot_*` functions. The
`mount_arc_cmd_*` ones do not mount an archive; they load a file to main memory. `ddyl_*` mixes two things: the file
loader (`0x8008F1B0`, `0x8008F3F0`) and the effect helpers `dEf::*` (`0x8008F920..0x8008FCD0`).

## Cache

`DVDReadAbsAsyncPrio` (`0x801CEE00`) calls `DCInvalidateRange` on the target buffer before every read (automatic
invalidation flag `0x80429914` = 1). `DCInvalidateRange` (`0x801AC580`) also drops the last, partly covered 32-byte
line. So on a real Wii a read buffer must start on a 32-byte boundary and its allocation must be a multiple of 32,
or data next to it is lost. Emulators without a data cache do not show this.

## Alarms

The "JAI timer" functions in `audio::ax` are the OS alarms (OSAlarm.c):

| US | Function |
|---|---|
| `0x801AB280` | `__OSInitAlarm` |
| `0x801AB2E0` | `OSCreateAlarm` |
| `0x801AB2F0` | `InsertAlarm` |
| `0x801AB540` | `OSSetAlarm` |
| `0x801AB5B0` | `OSSetPeriodicAlarm` |
| `0x801AB640` | `OSCancelAlarm` |
| `0x801AB760` | `DecrementerExceptionCallback` |
| `0x801AB990` | `DecrementerExceptionHandler` |

The callback puts a periodic alarm back in the queue **before** it calls the handler, runs the handler with the
scheduler off and a temporary context, then reschedules.

## Rumble

`onRumbleEnable` (`0x800DCA80`) sets +0x55 = 1. `offRumbleEnable` (`0x800DCA90`) stops the motor of pad
`mPlayerNo` (+4) if it was on, then clears the flag. The "stop all rumble" loop over four players appears in
`dQuake_c` (`0x800D8B70`), three times in `dWarningManager_c` (`0x8010D9D0`, `0x8010DA80`, `0x8010DB30`) and in the
stage scene.
