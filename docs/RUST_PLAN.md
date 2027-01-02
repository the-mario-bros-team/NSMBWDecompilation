# Rewriting NSMBW in Rust: the plan

The goal: New Super Mario Bros. Wii as native Rust, running with no emulated Wii, playing exactly like the original. Repo: the-mario-bros-team/NSMBWDecompilation (Rust reconstruction in `src/`, playable port in `crates/`).

Written 2026-11-25. Whoever works on this (Claude, Codex or anyone) does the phases in order, keeps the **Progress** table at the end true, and hands off through this file and the branch `rust-guest-memory`.

## Where it stands (measured 2026-11-25, repo at `246bc22`)

| | Done | Total |
|---|---|---|
| Functions written in Rust (`src/`) | 22,281 transcribed + 1,219 with real names | about 24,700 (Ghidra's 20,252 + 2,457 found later; **2,198 not written yet**) |
| Of those, ever run or checked against the game | 0 | all |
| Real data types | 19 structs | thousands of classes |
| Names the recomp's `MAP.txt` already knows, main program | 8,958 of the 9,195 still called `fn_<address>` | |
| REL functions (enemies, bosses, objects) | written against placeholder addresses (`0x80A00000` base) | 9,938, which need translating to real addresses before any name or check applies |

Name sources available here: the recomp's `MAP.txt` (16,064 names; 13,838 are C++ signatures, which also give each function's class and argument types), a separate symbol analysis (`symbols_E1_merged_v13.tsv`, 23,305 reviewed names), RootCubed's symbol list and hashes (they prove a guessed name). The community NSMBW-Decomp has no license: read it for understanding only, copy nothing (no names, field names or layouts). The same goes for any source whose license is unknown.

## The one rule

**Nothing counts as done until the running game proves it.** The port in `crates/` runs the original code, so it is the referee. Every Rust function that replaces an original one must give byte-identical guest memory over the 1-1 hash script (98 hashes, 13,194,609,027 instructions) and the all-courses scripts, plus a per-call lockstep check on its real inputs. Code that has never run doesn't get marked done, however good it looks. That's exactly what went wrong with the 20,000 functions written so far.

## Phase 0: make the Rust runnable inside the port (do this first)

Without it, nothing in Phase 1 can be checked.
1. `platform.rs` reads and writes guest memory (`guest_mem::Mem`, big-endian) instead of treating Wii addresses as PC pointers.
2. Provide guest-address calls through the port dispatcher, including mixed integer and floating-point registers, explicit EABI stack arguments, and temporary guest buffers.
3. Provide a verified path from ELF analysis addresses to a module, section, and offset, then resolve the location through the live guest module list.
4. A switch table: run the Rust body instead of the recompiled one for chosen addresses. Lockstep mode compares registers and touched memory after each call (PORT_PLAN 2.2's validator).
5. **Checks.** Run the seeded 1-1 replay with native `memcpy` and compare all 98 RAM hashes. Separately run `cargo test --profile quick -p hle-os synthetic_native_actor_matches_98_checkpoints -- --ignored`. The actor fixture generates its own boot files and requires one native dispatch, a matching CPU snapshot, and a matching RAM hash at every checkpoint.

The user approved this runtime verification scope on 2026-11-26. Track bulk migration of existing source calls and REL placeholders after Phase 0. Track original-title in-game actor parity separately.

## Phase 1: every function and data structure understood with real types

1. **Names.** Merge the sources above into one table: address → name, where it came from, proof. Main program first (8,958 names ready), then the RELs after Phase 0.3. Demangle the C++ signatures into class and argument types.
2. **Class list.** From the signatures, vtables, the sizes passed to `operator new`, and the actor profile table: every class, its size and its base class.
3. **Layouts.** For each class, field offsets and types from how its functions use them. Order: the base chain every actor shares (`fBase_c` → `dBase_c` → `dBaseActor_c` → `dActor_c` → `dActorState_c` → `dEn_c`), then the player, then enemies by how often courses use them, then bosses, world map, menus.
4. **Typed bodies.** Rewrite functions to use the types (`enemy.records[i]` instead of `actor + 0x6B4 + i * 0xA4`), still on guest memory. Every batch passes the gate.
5. **The missing 2,198 functions,** written directly in typed form.

## Phase 2: prove all of it

Extend the gate past 1-1: every course in all nine worlds (35 already have hash scripts), bosses, world maps, menus, 4 players. Then switch **all** game logic to Rust at once and play through. Milestone: the game's own code is 100% Rust; the Wii SDK and engine libraries still run recompiled.

## Phase 3: replace the Wii engine layers

One layer at a time, each checked by its own output (GX digests, audio hashes) and the gameplay hashes:
1. Math (PSMTX/PSVEC) and string and memory helpers in native Rust.
2. OS threads, alarms and heaps on host primitives.
3. Graphics: GX at the API level onto the port's renderers (as the recomp does), then NW4R models and layouts drawn natively.
4. Sound (AX, NW4R sound) onto a host mixer; disc and NAND onto files.

For graphics changes, capture a reference replay from a known-good build with
`--hash-every 100 --hash-gx`. Use the same seed, inputs, replay options and
duration for the candidate. Save stdout and pass the reference log as
`-GxBaseline` to [the seeded replay gate](../scripts/rust-gate.ps1).
The gate checks both RAM and GX at every recorded field.

To compare two saved logs without launching a replay:

```powershell
.\scripts\rust-gate.ps1 -BaselineLog reference.log -CandidateLog candidate.log -CompareGx
```

For graphics changes that alter the draw stream, run both builds with
`--headless --frames <count> --hash-every 100 --hash-efb` and the same renderer
on the same GPU.
The renderer runs every field and hashes native-resolution EFB color and depth
and the selected display copy (XFB) after each sampled field. It records
`none` before there is a display copy. Use `-CompareEfb -CompareXfb` on the saved
logs to compare RAM and both rendered checkpoints. The gate checks that both
logs identify the same renderer and GPU. The headless run keeps GPU readbacks
out of guest RAM.

The Vulkan 1.3 renderer requests SPIR-V 1.4 from Naga. That target permits
Naga's explicit local layout decorations. The Vulkan 1.1 renderer uses
SPIR-V 1.3. [Vulkan shader interface rules](https://docs.vulkan.org/spec/latest/chapters/interfaces.html#interfaces-resources-layout)

Native-resolution, non-MSAA `RGB8_Z24` texture copies apply the seven-tap
vertical filter for positive coefficient sums. The filter divides by 64,
truncates, wraps the result to nine bits, and saturates each channel to 255.
The copy then applies its gamma (1.0, 1.7, or 2.2) before packing `RGBA8`,
`RGB565`, and raw `R8`, `G8`, `B8`, `RG8`, and `GB8` components.
An SDK conversion-off `RGB5A3` copy from this EFB format packs opaque RGB555.
The authored fixture checks identity and 2.2 gamma in RAM and cached sampling.
[Wii GX texture copy format table](https://www.davidgf.net/downloads/gcwii/gx.pdf#page=98)
With both conversion bits set, `I4`, `I8`, `IA4`, and `IA8` apply fixed-point
luma even with a programmed single-line filter. `YUVA8` with the same
bits set also applies signed chroma conversion before ordinary RGBA8 tiling.
Native-resolution, non-MSAA `Z24` copies to `Z24X8`, `Z4`, `Z8M`, `Z8L`,
and `Z16L` apply the same stages to each depth byte before packing. `Z4`
takes the upper nibble after filtering and gamma. `Z16L` stores the low byte
followed by the middle byte in each IA8 texel.
All-zero weights produce black before conversion when BP writes cover
all seven coefficients. Checkpoints retain that write history. Reset
state, incomplete writes, and legacy checkpoints without the history
use the existing copy path when all stored weights read as zero.
The synthetic FIFO fixtures compare clamped source rows, packed RAM
writes, cached texture sampling, and EFB and XFB output on all three
renderers.

For sound changes, capture a reference with the frontend's `--wav` option.
Pass it to the replay gate as `-AudioBaseline`. The gate records a candidate
without opening an audio device and compares the finalized stereo PCM by
sample count and SHA-256. In saved-log mode, pass `-BaselineWav` and
`-CandidateWav` to compare the two captures alongside the replay logs.
Sweep captures record the finalized PCM frame count and payload SHA-256
in each replay log. Resume, same-input verification and explicit native AX
coverage checks require this receipt. Regenerate older sweep captures for
these checks. Ordinary hash comparisons still accept legacy log/WAV pairs.

### Phase 3 integration checkpoints

| Area | Implemented and exercised with synthetic fixtures | Integration gate |
|---|---|---|
| Math and memory | GX shares native affine math. The native switch table supports scalar and paired-single transforms, fused matrix concatenation for single matrices and arrays, matrix construction and updates, frustum and orthographic projection, paired vector add, subtract, scale, cross product, dot product and squared distance, and C memory and string operations including forward and reverse byte searches on eligible RAM. An explicit SDK map makes these replacements available to the frontend. The interpreter handles declined calls, including unavailable FPU state, integer quantization and overlapping matrix arrays. | Select guest call sites only after replay evidence confirms RAM eligibility, instruction order, return values and timing. |
| OS | Host alarms, heap spans, ready queues and bounded message queues have versioned standalone state. The System runner polls hardware and interrupts between slices. The opt-in E1 maps cover eligible context and interrupt operations, adaptive ring calls through the original guest wait and wake routines, alarm insertion and cancellation, and bounded scheduler and heap paths. Synthetic PowerPC comparisons exercise context restore, decrementer callbacks, blocking ring calls, and guest heap selection, resize and free. | Verify the main and isolated profiles on real callers, including thread contexts, wake and interrupt order, heap metadata, and seeded checkpoint compatibility. |
| Graphics | Host meshes, affine pane hierarchies and atlas batches match FIFO color and depth on Vulkan, Direct3D 11 and Direct3D 12. The shared U8 reader validates archive members and preserves raw names. The RLYT loader selects an exact layout path and resolves direct and indexed TPL textures under the supplied resource root. BRRES loads exact raw-named MDL0 v11 models with shared arrays and TEX0 v1/v3 with authored direct-color and C4, C8, or C14X2 mip chains. C14X2 mip dimensions must be powers of two. Eligible materials supply authored sampler settings and exact TEX0 and PLT0 names. Indexed samplers select one mip level per sample. The opaque and translucent draw plans submit in authored order with caller-provided pose, visibility and material state. The hardware FIFO port can insert draws at command boundaries and replace verified staged model and picture spans while preserving FIFO RAM, copy order and texture lifetime. The FIFO texture cache checks palette reloads within one field before reusing a texture. | Check GX digests for unchanged draw streams and sampled EFB and XFB output for changed draw streams. Verify models and layouts across live views. |
| Sound | Separate opt-in native AX routes handle eligible PCM8, PCM16 and ADPCM voices with linear conversion or no SRC, using the existing filters and main and auxiliary buses. Mailbox and AI DMA fixtures match RAM, parameter blocks, stereo PCM and interrupt deadlines through above-unity conversion, PCM loop intros and repeated wraps. The no-SRC path matches the port's interpreter and advances one sample while preserving the fractional position. The BRSTM reader stages DSP ADPCM, PCM8 and PCM16 blocks and publishes AX source fields in guest RAM. ADPCM rings preserve decoder history across wraps. ADPCM and PCM file loops can span every block from a selected start through the terminal block when caller scratch holds the complete loop. One-shots stop when AX reads the inclusive end sample. Device playback retains queued PCM across 32 and 48 kHz transitions, and WAV capture converts 48 kHz input to 32 kHz. DSP checkpoints preserve pending AX and DMA timing. | Verify the full sample stream and timing through voice loops, output buffers, effects and hardware SRC. |
| Storage | File-backed disc lookup validates FST directory parents and bounds, shares the extractor's Shift-JIS filename decoding, handles empty entries, nested aliases and gaps, and reports truncated partition metadata. IOS checks DVD buffers before publishing disc ID, read data, or partition metadata. ES serves the partition TMD, TMD views and ticket views from extracted or caller-provided metadata, as applicable. NAND directory IPC publishes complete names and counts. NAND stats and directory usage include staged writes, and Windows path aliases share staged bytes. Delete and rename reject open files and directories with open descendants. A PowerPC IPC fixture resumes a staged save through a checkpoint and moves and rereads it after close. A failed close preserves the previous file and leaves the descriptor available for retry. | Verify save, reread and load with the seeded replay. |

Phase 2's switched playthrough provides the guest-visible baseline for routing
each layer. Capture RAM, graphics and PCM references from that baseline before
evaluating changes across the course and scene sweep.

The file-backed DI starts with the extracted game partition open for direct
boot and for legacy machine checkpoints. Reset and close block decrypting
reads until the guest reopens the partition. OpenPartition returns the
extracted TMD. The SDK's ticket-view variant accepts the mounted partition's
cached TMD and ticket view. A guest IPC fixture checks close, checkpoint
restore, failed reopen, successful reopen and the resumed read.

The classic open command also checks a supplied full ticket against the
extracted ticket. Both open variants accept an optional certificate chain
matching the extracted bytes. Malformed vectors and mismatched metadata
leave the partition state and reply buffers untouched. Offline IPC tests
cover a changed signature with the same ticket view, a mirrored certificate
buffer, and a changed certificate chain. Replay fingerprints include
`cert.bin` when present.

Software eject opens the file-backed drive's virtual cover and closes its
partition. The cover register reports the live level, mask and change bit.
While the cover is open, reads of raw media report the medium error and
decrypting reads reject the closed partition. Cover-close requests wait for
reinsertion through the same IPC reply queue. To resume reading, the guest
resets the drive, reads the ID and reopens the partition. The PPC fixture
restores an open cover and a waiting request, then verifies the reply, error
words and resumed read.
[E1 stop-motor request](../src/runtime/dvd.rs#L3510-L3542)
[Dolphin drive eject command](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/HW/DVD/DVDInterface.cpp#L1048-L1070)

The hardware DICVR and IOS cover query share the cover level, mask and
change latch. Guest word writes can enable the masked latch or acknowledge
it by writing bit 2. The PowerPC fixture checks the DI cause and external
interrupt after restoring a latched edge, then acknowledges it through
both the register and IOS.
[Dolphin DICVR word writes](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/HW/DVD/DVDInterface.cpp#L534-L545)
[Dolphin DI processor interrupt](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/HW/DVD/DVDInterface.cpp#L585-L594)

DISR and `DVDLowGetStatusRegister` report the same transfer, device-error
and break interrupt masks. IOS reset re-enables the transfer and device-error
masks and preserves the break mask. File-backed transfers complete through
the IOS reply queue. The PowerPC fixture checks mirrored word writes,
independent cover interrupt delivery, and the older checkpoint defaults.
[Dolphin DISR mask fields](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/HW/DVD/DVDInterface.h#L188-L201)
[Dolphin IOS reset masks](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/DI/DI.cpp#L778-L790)

Partition reads use the same validated FST installed at boot.
`Disc::replace` updates that mounted table, adds the replacement payload,
and preserves access to the original payload at its previous offset.

Image extraction preserves the raw Wii system area in `disc-system.bin`.
When present, DI uses it for disc ID and unencrypted system-area reads, and
checks open requests against the data partition selected by extraction.
Sweep capture includes the system area in the disc fingerprint. Existing
folders without it use their partition header for the disc ID and the
legacy backing bytes within the system area. On both mount types,
`DVDLowUnencryptedRead` admits requests within the system area or one of
two retail capacity-check windows. The capacity checks report a drive
error. Unencrypted reads require a 32-byte-aligned destination and byte
count. `DVDLowReadDiskID` requires a 32-byte-aligned destination.
PPC fixtures check the last valid system block, capacity-window errors,
and preservation of DMA memory and drive state on rejected requests
across restore. A fixture also reads four decrypted bytes at an unaligned
guest address.

New extracts also store the decrypted game partition length as a big-endian
64-bit value in `partition-size.bin`. Reads of sparse gaps inside that span
still return zero. A decrypting read past the span reports block out of
bounds and preserves the output buffer. The mount validates mapped file
spans and extends the virtual end when a nonempty replacement is appended
beyond the extracted extent. Legacy folders may omit the size file, and
sweep fingerprints include it when present. Offline IPC checks cover the
last valid read, rejected reads across and beyond the end, and a pending
range error after checkpoint restore.

The file-backed drive keeps its last transfer value, immediate reply and
pending error through checkpoints. A failed host read leaves the guest
buffer intact and reports an unrecovered read at `DVDLowRequestError`.
`DVDLowSeek` accepts the SDK's immediate request and clears the preceding
drive error while preserving the last transfer length and immediate word.
Reads continue to use their explicit offsets in the mounted extraction.
The PPC fixture checks malformed requests, untouched output buffers, and
restore both before and after the seek.

`DVDLowSetMaximumRotation` accepts modes 0–2 and reports drive error
`0x052400` for mode 3. This immediate command preserves the previous
transfer length and immediate result. The guest fixture checks the
request through IPC and restores a pending rotation error.
[Wii DI rotation command observations](https://wiibrew.org/wiki//dev/di#0xDD_DVDLowSetMaximumRotation)

Guest word accesses to DIIMMBUF share the immediate value returned by
`DVDLowGetImmBuf`. After `DVDLowRequestError` publishes the rotation error,
the guest fixture reads the register, writes through its mirror and checks
the same value through IOS. A checkpoint restores the original result.
[Dolphin immediate register MMIO](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/HW/DVD/DVDInterface.cpp#L578-L579)
[Dolphin IOS immediate query](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/DI/DI.cpp#L241-L245)

IOS checks the complete 32-byte disc command before dispatch. Unknown IOCTLs
return a security error. `DVDLowSetSpinupFlag` returns a bad-argument error,
and a well-formed `DVDLowUnmaskStatusInterrupts` completes without changing
the masks. The PowerPC fixture verifies untouched output bytes and reads the
pending rotation error after trying these commands.
[Dolphin IOS command length](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/DI/DI.cpp#L134-L141)
[Spinup flag rejection](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/DI/DI.cpp#L208-L210) ·
[Unmask status reply](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/DI/DI.cpp#L256-L260) ·
[Unknown command reply](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/DI/DI.cpp#L523-L525)

Unknown vectored commands return a bad-argument error. The PowerPC fixture
verifies that the TMD and ES buffers retain their sentinels, a closed partition
still rejects reads, and an opened partition still serves decrypted reads.
[Dolphin default vectored result](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/DI/DI.cpp#L679-L688) ·
[Unknown vectored reply](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/DI/DI.cpp#L743-L748)

The retail drive rejects the three DVD metadata requests with error
`0x052000`. The physical and disc-key requests record the 2 KiB DMA length
and leave the validated DMA buffer intact. The copyright request copies the
previous immediate word to a validated output buffer. The guest fixture checks
the reply, the reported length, the copied word and the later error query.
[Dolphin IOS DVD metadata dispatch](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/DI/DI.cpp#L211-L236) ·
[Dolphin retail drive rejection](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/HW/DVD/DVDInterface.cpp#L825-L844) ·
[Dolphin immediate reply copy](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/DI/DI.cpp#L637-L644)

Hardware traces are still needed for physical seek latency and the reset
lifetime of the IOS cache for the Wii disc-ID follow-up header read.
The optional `bca.bin` in the extracted disc directory supplies the
64-byte record returned by `DVDLowReadDiskBca`. A missing record produces
a drive error. Sweep capture includes the record in the disc fingerprint.
The virtual cover starts closed. Its interrupt mask survives checkpoints,
and `DVDLowNotifyReset` clears the mask and closes the partition.

The file-backed NAND validates packed and SDK-padded attribute IPC records
before writing a reply. File and directory creation require an existing
immediate parent and preserve existing nodes. Create, delete, and rename
reject paths ending in `/` before updating the namespace or metadata.
NAND attributes persist in an index alongside the host NAND folder. The
index follows renamed subtrees, prunes deleted nodes and recovers pending
namespace operations after an IOS process stops. Boot settles pending
operations before generating missing system files. Files without stored
attributes use the previous defaults.
Create records retain authored modes and flags with the port's default
owner and group. Set records store all attribute fields. This metadata uses
the same host-disk lifetime as committed save bytes.

Guest PowerPC IPC fixtures verify the open-file `ISFS_GetFileStats` record
through a machine checkpoint. The two words report the shared staged file
size and each descriptor's own cursor. Mirrored output spans that overlap
the IPC reply header return an error before publishing either word.
File reads also check their actual transfer span against the reply header.
A rejected read preserves the output prefix and the descriptor's cursor,
so the caller can retry at the same file position.
`ISFS_Open` requires a NUL within the first 64 bytes, in guest RAM.
It reports an existing directory as an invalid file target and
returns access denied if the host identifies a regular save but refuses
to open it. The PowerPC fixture checks all three error cases, including a
missing path and a Windows sharing violation. After retrying the open it
verifies the original bytes, descriptor reuse, and the checkpointed cursor.
The E1 no-buffer `/dev/fs` shutdown request (`0x0D`) receives a normal IPC
acknowledgement. The fixture repeats it after restore, reads the staged
bytes through the open descriptor, and checks that close commits them.
IOS provides the `/tmp` parent for SDK scratch files. A PPC fixture creates
`/tmp/sys`, restores a staged scratch write, and checks the committed bytes
and attributes after a same-basename move. The seeded storage gate needs
the title-selected save path, the committed bytes, and the guest reread
result after loading the save.

The Wii system-management Reset and Power buttons complete an armed STM
request through the Hollywood IPC reply queue. The active-low PI reset
level changes with the Reset input and is preserved across checkpoints.
The authored PPC fixture checks both event words, rearming, release reply
order, and a queued Reset reply after restore.
[E1 event callback](../src/runtime/os.rs#L8874)
[Dolphin STM button dispatch](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/STM/STM.cpp#L109-L131)

STM standby (`0x2003`) and idle (`0x2004`) validate the SDK's request
buffers and stop guest execution when Hollywood posts the IPC reply.
Pending replies and stopped consoles survive checkpoint restoration.
The frontend then runs its normal exit and recording cleanup.
[E1 shutdown wrapper](../src/runtime/os.rs#L4370-L4401)
[libogc standby and idle wrappers](https://github.com/devkitPro/libogc/blob/master/libogc/stm.c#L176-L222)

NAND directory queries require a NUL in the 64-byte path and independent
physical spans for the packed names, returned count, and IPC reply. The SDK
can still share its input entry limit and returned count as one word.

With a matching mounted TMD and active title assignment in `sys/uid.sys`,
ISFS uses the UID and TMD group for new entries and namespace permissions.
Listing checks the directory's read mode. Create, remove and rename check
the affected parents' write modes. Attribute queries check the parent's
read mode, and only the owner can update attributes without changing the
UID. Legacy extractions without that identity retain their previous
behavior. The PPC fixture exercises owner precedence, group and other
permissions, and preservation of paths and output buffers on denial.
[Dolphin active-title identity](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/ES/ES.cpp#L237-L251)
[Dolphin FS permissions](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/FS/HostBackend/FS.cpp#L119-L130)

An existing UID table gains an assignment when a matching mounted title
has no entry. Allocation uses the next UID after the highest table value.
An empty existing table reserves the first PPC UID for the System Menu.
The NAND lock covers validation and atomic persistence, so two mounts
assign distinct UIDs and remounts reuse them. Partial, ambiguous, or
exhausted tables are preserved.
[Dolphin UID table allocation](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/ES/Formats.cpp#L601-L619)
[Dolphin UID persistence](https://github.com/dolphin-emu/dolphin/blob/ab643b93f698f8d5b26b491db6e408d83edf33b1/Source/Core/Core/IOS/ES/Formats.cpp#L628-L659)

ES device ID and consumption requests validate their fixed vector layouts
before publishing the device ID or zero-entry count. The fixture checks the
four-byte results and preservation of the limits buffer on acceptance.
[libogc device ID wrapper](https://github.com/devkitPro/libogc/blob/master/libogc/es.c#L847-L857)
[Dolphin consumption handler](https://github.com/dolphin-emu/dolphin/blob/master/Source/Core/Core/IOS/ES/ES.cpp#L686-L696)

ES installed title queries read `title.tmd` from the title's NAND content
directory. The size and data queries support both raw metadata and the TMD
view, which omits signatures and content hashes. The IPC fixture exercises
all four commands and checks that malformed vectors, missing files, and
metadata for a different title leave the output intact.
[libogc TMD view wrappers](https://github.com/devkitPro/libogc/blob/master/libogc/es.c#L388-L410)
[libogc stored TMD wrappers](https://github.com/devkitPro/libogc/blob/master/libogc/es.c#L467-L490)
[Dolphin stored TMD handlers](https://github.com/dolphin-emu/dolphin/blob/master/Source/Core/Core/IOS/ES/TitleInformation.cpp#L148-L188)

The ES title content count and list reflect readable files present in
the mounted NAND. Local content uses the TMD's content ID. Shared
content resolves the TMD's SHA-1 key through `shared1/content.map`.
The separate shared queries count regular `.app` files and enumerate
hashes from complete map records. The IPC fixture checks TMD order,
limits on returned records, missing files, and unwritten buffer bytes.
[libogc title content wrappers](https://github.com/devkitPro/libogc/blob/master/libogc/es.c#L363-L386)
[Dolphin installed content scan](https://github.com/dolphin-emu/dolphin/blob/master/Source/Core/Core/IOS/ES/NandUtils.cpp#L162-L194)
[Dolphin shared content queries](https://github.com/dolphin-emu/dolphin/blob/master/Source/Core/Core/IOS/ES/TitleInformation.cpp#L213-L241)

ES title inventory counts and lists title directories under `/title` and
ticket entries under `/ticket`. Each half of the title ID comes from an
eight-digit hexadecimal name. Lists follow the mounted NAND directory
order at both levels, using recorded newest-first insertion order and
lexical order for imported entries. Each returned ID is a big-endian
64-bit value. The IPC fixture checks independent inventories, absent
roots, limits, tracked directory order and unused output bytes.
[libogc title inventory wrappers](https://github.com/devkitPro/libogc/blob/master/libogc/es.c#L288-L334)
[Dolphin NAND title discovery](https://github.com/dolphin-emu/dolphin/blob/master/Source/Core/Core/IOS/ES/NandUtils.cpp#L68-L159)

ES can open, read, seek and close local or shared content for the active
title on the mounted NAND. The open request resolves the content index
through the active TMD and uses the content ID or shared hash to find its
file. The IOS checkpoint preserves each bound file path and byte cursor,
even when its metadata changes after open. Content shares the FS
descriptor limit and participates in the NAND delete and rename guards.
Reads see bytes published by an ordinary FS close. The IPC fixture checks
both storage locations, short reads at EOF, seek bounds, descriptor
exhaustion and reuse.
[libogc ES content wrappers](https://github.com/devkitPro/libogc/blob/master/libogc/es.c#L754-L785)
[Dolphin active-title content operations](https://github.com/dolphin-emu/dolphin/blob/master/Source/Core/Core/IOS/ES/TitleContents.cpp#L67-L170)

The Wii Remote's USB v0 transport validates the control, bulk and interrupt
vector layouts and declared lengths before processing packets or holding a
receive request. E1's long-bulk request uses its 32-bit length through the
same ACL path. The fixture checks a reset command, the interrupt reply,
empty valid transfers, and malformed requests while an event is pending.
[libogc USB v0 wrappers](https://github.com/devkitPro/libogc/blob/master/libogc/usb.c#L394-L486)

Selecting a native draw in the original title requires a trace of the mounted
archive and the exact guest FIFO and display-list span, together with the live
pose, visibility, projection, material and texture bindings. Select a complete
command boundary before the associated EFB copy. Verify both EFB color and
depth and each affected XFB against the captured draw sequence. The seeded
course and scene sweep then compares those results with the switched Phase 2
RAM and PCM baseline. Synthetic fixtures establish the submission behavior
before a real asset or call site is selected.

The MDL0 v11 planner supports authored `DrawOpa` and `DrawXlu` passes. Select
the pass only when the corresponding E1 depth-sort flag is clear. The
caller supplies pose, visibility, raster and TEV state and resolves each
material's sampler. The threaded translucent fixture checks blend order
with two overlapping materials and compares EFB color and depth and XFB
copies before and after the pass. Depth-sorted passes use the guest path.

Rigid MDL0 v11 objects can carry multiple VAT0 triangle lists and strips.
The reader checks facepoint and triangle totals across the primitive packets
and preserves strip winding and independent UV indices. The renderer fixture
checks culling, an overlapping UV seam, EFB color and depth, and both XFB
copies against FIFO.
Explicit rigid-model submission also accepts VAT0 quads and triangle fans.
Its threaded FIFO fixture checks a nonplanar quad's diagonal, fan winding,
backface culling and malformed counts, including both XFB copies. Staged
replacement keeps its existing list and strip eligibility.
Indexed XYZ and ST arrays may use signed or unsigned 8- and 16-bit fixed-point
values when their formats and fractions match the shape's VAT0. Fractional
byte arrays require VAT A byte dequantization, also checked for staged strips.
Threaded fixtures compare native and indexed draws against independently
authored float FIFO, including both XFB copies.
Explicit rigid draws can use indexed XYZ normals in S8.6, S16.14 or F32.
The caller supplies XF matrices and light state. The CPU XF path preserves
normal seams and matches lit FIFO color, depth and XFB copies. One direct
TEXMAP0 stage also supports a 2×4 TEXCOORD0 transform of the raw normal.
A separate normal matrix controls lighting, as documented in the
[Wii GX guide §7.1–7.2](https://pokeacer.xyz/wii/pdf/GX.pdf#page=65).
An authored FIFO fixture supplies explicit ST and checks the selected
texels, full EFB color and depth, and both XFB copies. NBT, other texgen
modes and dual transforms still use the guest path.
Rigid objects can carry independent indices and array bindings for up to eight
consecutive ST coordinates. Native meshes retain texture seams when positions
are shared. Threaded fixtures sample TEX1, TEX4 and TEX7 and compare EFB color,
depth and both XFB copies with FIFO, including guest fallback. Staged strips
check every active texture field across all three VAT words.
Rigid objects can use tightly packed RGB8, RGBX8, RGBA4 and RGBA8 COLOR0
arrays with 8- or 16-bit indices. Native draws also accept COLOR1 alongside
COLOR0, with independent array IDs, index widths and VAT0 formats. Native
meshes preserve color and alpha across shared positions and texture
coordinates. The threaded fixtures compare opaque RGB, blended output from
both raster channels, EFB depth and both XFB copies against FIFO.
[MDL0 color array bindings](https://github.com/riidefi/RiiStudio/blob/435477ed7d9f2396639dda3153e6250446d5cd23/source/brres/lib/brres-sys/src/librii/g3d/io/PolygonIO.cpp#L668-L673)
Setup-aware replacement checks the exact visible primitive packets and both
active color VAT0 formats when a draw uses COLOR1, including equal-width
substitutions. Pure staged COLOR1, direct color attributes and other color
formats use the guest path.

An explicitly selected staged replacement can preserve direct vertex and
raster setup and separate pre-primitive display lists. Each captured list
must match live RAM and contain either supported setup or complete triangle
lists. GX applies the retained writes before subsequent guest FIFO commands.
Stale payloads, aliased FIFO writes, and unsupported commands leave the
original FIFO available. The setup-aware route accepts VAT0 strips when
every primitive packet in the span matches the authored visible MDL0
objects in draw order. It checks the live indexed formats and generated
triangle total before committing.

The authored mip fixture compares model materials against FIFO draws at
three levels of detail. The loader checks every block-padded level and
validates indexed levels against the selected palette before upload.
MDL0 mip samplers accept authored LOD bias in multiples of 1/32 from −2 to 2.
The FIFO comparison pins the levels selected for positive and negative bias.
Selected MDL0 v11 materials can also bind two authored sampler records in
TEXMAP0/TEXMAP1 order with matching TLUT IDs and normalized ST0/ST1 sizes.
The caller supplies TEV and raster state. Both resources are checked before
allocating either texture. The threaded FIFO fixture uses one indexed image
with distinct named palettes and wrap modes, compares EFB color, depth and
both XFB copies, and verifies that both textures retire after output recycle.
The PAT0 v4 sampler path binds raw-named material tracks to TEXMAP0 and
TEXMAP1, including sparse records that target only the second slot. Each
slot holds constant selections or samples the last key at or before the
caller-supplied frame, holding the endpoint outside the key range. Untargeted
slots keep their base binding. Texture swaps use the selected TEX0's dimensions
and mip range while preserving authored wrap, filter and bias. Palette-only
swaps retain the image and mip range. Named direct and indexed selections use
the existing texture lease. Indexed between-level filtering stays in the guest
path. The threaded FIFO tests compare texture and TLUT loads, EFB color and
depth, and XFB across independent key boundaries and mip levels. Invalid
second-slot references or incompatible mip settings allocate no texture IDs.
Playback policy and live call-site selection stay with the caller.
[NW4R PAT0 sampling](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/g3d/res/g3d_resanmtexpat.cpp#L15-L110)
[NW4R sampler application](https://github.com/zeldaret/ss/blob/818e818b56af7584c2f9b8274f68a2ff664605e3/src/nw4r/g3d/g3d_anmtexpat.cpp#L472-L527)
The opt-in MDL0 v11 pixel-state reader accepts complete authored alpha
compare, depth, blend and destination-alpha records. It takes the caller's
pending BP mask and preserves dither and RGB/alpha write settings under the
SDK blend mask. The threaded comparison pins rejected alpha, occluded and
written depth, destination alpha, and RGB write suppression through XFB.
The caller supplies the other material and scene state. Suppressed or
incomplete lists, nonstandard masks, and logic blending use the guest path.
MDL0 v11 materials can also supply the initial signed C0–C2 and byte
K0–K3 TEV registers. PREV and omitted register groups retain caller state.
The reader checks register order, repeated high writes and padding. A partial
incoming BP mask needs the guest's raw shared BP register state. The threaded
fixture checks signed offsets, konst RGB and inherited konst alpha through two
caller-supplied stages against FIFO color, depth and XFB readbacks.
The CLR0 v4 reader applies raw-named constant or per-frame tracks to the
authored C0–C2 and K0–K3 registers before draw submission. It clamps to the
endpoints and uses the SDK's signed Q15 byte interpolation. The result is
the sampled RGBA ORed with the preserved bits from the authored register.
The SDK starts absent targets at opaque black and narrows targeted signed
colors to bytes. Untargeted signed registers retain their original words.
The threaded fixture checks a fractional alpha rejection, EFB color and
depth, XFB, and guest FIFO fallback after a malformed clip. A separate
raster-only path samples CLR0, CLR1, AMB0 and AMB1 into the authored material's
enabled XF color writes. It multiplies channel 0 ambient by the supplied
scene ambient and leaves channel 1 ambient in authored precision. The caller
supplies playback policy and effective XF channel controls, lights and count.
A lit rigid-mesh fixture compares EFB color, depth and XFB against independent
FIFO at the endpoints and a fractional frame, and checks that a malformed
clip or mismatched channel count leaves the original path available.
The combined material reader samples all eleven targets in one checked pass.
It validates both authored color blocks, then requires matching XF channel
count and a full incoming BP mask before publishing either set of colors.
The mixed-track fixture combines lit raster RGB, ordinary TEV color and keyed
konst alpha, checks the rejected-alpha depth and XFB against independent FIFO,
and exercises rollback on malformed late keys or incompatible draw state.
The standalone raster and TEV readers still require clips targeting only
their own registers.
[NW4R CLR0 decoding](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/g3d/res/g3d_resanmclr.cpp#L6-L32),
[color interpolation](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/g3d/res/g3d_resanm.cpp#L86-L105),
[material application](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/g3d/g3d_anmclr.cpp#L467-L570),
[MDL0 channel records](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/include/nw4r/g3d/res/g3d_resmat.h#L275-L295),
and [XF channel writes](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/g3d/g3d_state.cpp#L1480-L1591).
The opt-in MDL0 v11 TEV program reader links each named material to its
shader dictionary entry. It accepts one through sixteen direct stages with one or
two normalized texture-coordinate slots matched to their maps. It applies
authored swap tables, konst selectors, stage order and color/alpha combiners.
COLOR1 can feed a direct stage when the material declares two raster channels
and the caller provides both. The threaded two-color fixture pins the RGB
contribution and blend alpha, rejects a stale equal-width COLOR1 VAT,
and compares explicit submission, setup-aware replacement and guest fallback
against FIFO EFB color, depth and both XFB copies.
[MDL0 material channel count writer](https://github.com/riidefi/RiiStudio/blob/435477ed7d9f2396639dda3153e6250446d5cd23/source/brres/lib/brres-sys/src/librii/g3d/io/MatIO.hpp#L86-L107)
The threaded two-stage fixture compares reversed map order, a red/blue
texture swap, EFB color and depth, and both XFB copies against FIFO.
The five- and sixteen-stage fixtures exercise the odd terminal slot, all
eight stage pairs, and a final texture lookup with separate color and alpha
accumulation. The reader checks each pair's BP registers and zero padding.
[MDL0 TEV stage-pair writer](https://github.com/riidefi/RiiStudio/blob/a9883a9afa9886decb01c01479befac9dd78d7fc/source/brres/lib/brres-sys/src/librii/g3d/io/TevIO.cpp#L65-L132)
Authored RGB combiners support greater-than and equal comparisons on R8,
packed GR16 and BGR24, and each component independently in RGB8 mode.
A threaded FIFO fixture pins distinct masks for all eight operations and
compares full EFB color and depth and both XFB copies. The two-stage R8 GT
fixture also checks clamping into C0 before the next stage reads it. See the
[Wii GX guide §9.5.1](https://pokeacer.xyz/wii/pdf/GX.pdf#page=108).
Authored alpha combiners accept the eight corresponding compare encodings.
R8, GR16 and BGR24 use the same stage's RGB A/B inputs, while A8 uses
alpha A/B. Every mode uses alpha C/D. The threaded FIFO fixture pins
opaque survivors, rejected depth, and the before/after XFB bytes.
[GX hardware operand probe](https://github.com/dolphin-emu/hwtests/blob/44407aa5f4b111c80611f88f0809c1cad2047416/gxtest/tev.cpp#L163-L212)
Indirect stages and other coordinate mappings use the guest path. The caller
supplies register values, raster state and pose.
An opt-in MDL0 v11 static pose reader evaluates a single-root `NodeTree`
in CALC order with standard or Maya scaling and bounded XYZ rotation in degrees.
It checks parent links and matrix-slot mappings, composes authored scale,
rotation and translation with the caller's view, and preserves separate
visibility and bind nodes. An authored node's rotation also applies when no
CHR0 track is bound to that node.
The threaded FIFO fixture checks a parented draw with reordered node and matrix
IDs, EFB color and depth, and two XFB copies. A second fixture rotates the
parent and child about different axes with nonuniform scale and pins the
resolved matrices, varying depth, and XFB pixels. Contradictory flags and
out-of-range angles are rejected. Billboards, node mixing and matrix
duplication need caller-resolved poses.
[NW4R authored node transforms](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/g3d/res/g3d_resnode.cpp#L71-L126)
[NW4R CALC and missing-track fallback](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/g3d/g3d_calcworld.cpp#L54-L110)
The opt-in CHR0 v5 reader binds named scale, XYZ rotation and translation
tracks to this same tree. It evaluates finite constants and FVS32, FVS48 and
FVS96 Hermite curves with power-of-two key intervals. FVS48 supports signed
fixed-point key times at 1/32-frame precision within the clip. Both packed
formats decode unsigned values with fused scale and bias and use signed slopes.
Uniform scale uses a single authored component. Rotations use the SDK's
256-sample sine and cosine lookup and fractional interpolation within the
unsigned 16-bit index range. Each node applies its local scale after rotation.
Maya segment-scale compensation retains the immediate parent's scale on the
child offset and cancels that scale from the child basis. A bound CHR0 track
supplies its own compensation flag. Unbound nodes use the authored MDL0 flag.
The threaded fixture compares transforms, compensation, and both packed
curve formats against independent FIFO at keyed and interpolated frames,
checking EFB color, depth and XFB. Callers supply the frame. Softimage scaling,
other curve encodings and playback policy remain guest or caller responsibilities.
The VIS0 v4 reader binds constant and bit-packed visibility tracks to
exact raw node names in an MDL0 v11 model from the same or a separate BRRES
archive. Callers supply an in-range integer frame and current visibility.
Unbound nodes retain their values. A threaded fixture toggles a rigid draw
across a 32-bit track boundary and compares EFB color, depth and XFB to FIFO.
Playback policy and timing remain caller-owned.
The opt-in SRT0 v5 reader binds TEX0 or two TEX0/TEX1 scale, rotation and
translation tracks to an exact raw-named MDL0 v11 material. Maya, XSI and 3ds Max modes
use their authored flag-selected matrices and preserve each mode's pivot
and translation order. The reader supports finite constants and bounded
FVS96 Hermite keys. The caller supplies playback frames, an identity
pre-matrices and corresponding unnormalized dual post slots for one or two
direct ST generators. The eligible material authors ordinary identity effects.
Scene-dependent effects, unknown modes and offsets with different fused
and separate results are declined. Rotation uses the bounded indexed
sine and cosine path shared with CHR0. The rigid mesh fixtures pin raw
XF matrices, texture coordinates, EFB color and depth and XFB against
independent GX dual-post FIFO at both endpoints and a nonlinear interior
sample. The two-slot route validates both XF selectors before writing either
matrix. Sparse tracks preserve a caller-loaded static matrix only if its
raw words match the authored MDL0 matrix and the clip uses the same material
mode or that untouched matrix is authored as identity. The two-map RGB565
fixture checks alternate active slots, malformed second tracks, and XF and
draw rollback on remapping.
[SRT0 v5 writer](https://github.com/riidefi/RiiStudio/blob/c5a7cd8d5e06c39d277d80f8c8514e3c44621836/source/brres/lib/brres-sys/src/librii/g3d/io/AnimIO.cpp#L123-L237),
[NW4R track binding](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/g3d/g3d_anmtexsrt.cpp#L445-L459),
[Maya matrix builders](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/g3d/dcc/g3d_maya.cpp#L8-L110),
[XSI matrix builders](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/g3d/dcc/g3d_xsi.cpp#L8-L107),
[3ds Max matrix builders](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/g3d/dcc/g3d_3dsmax.cpp#L8-L106),
[NW4R degree-to-index conversion](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/include/nw4r/math/math_triangular.h#L65-L71),
and [GX dual matrix upload](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/g3d/g3d_state.cpp#L1500-L1553).
The layout loader also accepts authored direct, CI4 and CI8 TPL mip chains
with zero bias and edge LOD disabled. A threaded RLYT fixture matches FIFO
color and depth across three pinned levels on Vulkan and Direct3D 11 and 12.
RLYT pictures with independent corner colors or UVs use the GX quad winding
and authored byte alpha. The comparison fixture covers the quad diagonal and
opacity inherited through a non-influencing pane.
An explicit caller can replace one staged literal RLYT quad through the HW
FIFO port after proving picture, viewport, texture and guest draw equivalence.
The complete linked queue must match the expected bytes and drained offset.
The live VAT0 decoder requires one triangle-list packet with six direct XYZ f32
and RGBA8 facepoints, optional direct ST0 f32, and NOPs to the burst boundary.
Success publishes the original FIFO RAM bytes and keeps host textures alive
through output consumption. Incomplete commands, stale bytes or VAT, and
spans with PE or copy commands fall back to the guest FIFO. The inline and
threaded fixtures check RAM, FIFO offsets, PE events and copy ordering, and the
renderer fixture compares full EFB color and depth and both XFB copies.
RLYT v8 windows support content-only panes, one default frame, four
individually authored strips, and eight individually authored corners and
edges. The eight-frame border uses the top-left and bottom-right TEXMAP0
dimensions. Each edge uses its own TEXMAP0 dimensions and authored flip
with the UV anchor of the preceding corner in clockwise paint order.
The frame table requires disjoint records, supported textured materials,
and window dimensions large enough for the authored border. FIFO fixtures
check expanded content, independent frame materials and UV orientations,
joins, scissor, EFB color and depth, and XFB bytes. The generic geometry is
cross-checked against [NW4R DrawFrame8 and GetFrameSize](https://github.com/doldecomp/ogws/blob/e5a4d369011062fe243aa63f6c2e2853854c395d/src/nw4r/lyt/lyt_window.cpp#L535-L649)
and [a second NW4R implementation](https://github.com/zeldaret/ss/blob/26af4db82da23364961ebb440efba88846240731/src/nw4r/lyt/lyt_window.cpp#L471-L583).
RLYT `bnd1` panes pass transforms, opacity and visibility to their children.
The pane itself emits no draw or scissor.
An explicit native layout submission can sample a named U8 member containing
one big-endian BRLAN v8 `pai1` clip. Pane `RLPA` Hermite tracks can replace
local X/Y translation, Z rotation and signed X/Y scale. Untracked components
retain their authored values. With animated rotation or scale, the pane
scales locally, rotates with the shared NW4R sine/cosine lookup, then translates
and inherits the parent's transform. Rotation outside the supported lookup
range and 3D tracks decline. Targets 8 and 9 can replace width and height for
an ordinary `pic1` or a `wnd1` with four strips, including the default single
frame that expands to four strips. Each sampled dimension must be finite and
nonnegative. Geometry moves around the authored base position while the
pane transform and child placement retain their SRT behavior. A zero-area
picture emits no quad and its children still draw. Resized windows apply the
existing border minimum and content inflation checks before drawing. Size
tracks on groups, content-only windows and eight-frame windows decline.
The FIFO fixture checks sparse sizes, a hidden sample, independently
textured strips and a late size narrower than the border. See the
[E1 pane size write](../src/resource/archive.rs#L63749),
[E1 four-strip extents](../src/resource/archive.rs#L29129),
[NW4R pane fields](https://github.com/doldecomp/ogws/blob/e5a4d369011062fe243aa63f6c2e2853854c395d/include/nw4r/lyt/lyt_pane.h#L247-L250),
[quad anchor calculation](https://github.com/doldecomp/ogws/blob/e5a4d369011062fe243aa63f6c2e2853854c395d/src/nw4r/lyt/lyt_pane.cpp#L397-L435),
and [NW4R DrawFrame4](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/lyt/lyt_window.cpp#L363-L398).
The `RLVI` step tracks control subtree visibility. The `RLVC` Hermite targets add one half and quantize to saturated
unsigned bytes. Target 16 supplies pane alpha through authored inheritance
flags. Targets 0–15 patch authored RGBA channels in resource order before
the GX corner reorder and byte alpha modulation. They apply to ordinary
pictures and the content quad of a four-strip window. The border, children
and siblings retain their own colors. Corner targets on groups, content-only
windows and eight-frame windows decline. Two pinned NW4R implementations
agree on the [window corner setter and content draw](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/lyt/lyt_window.cpp#L283-L329)
and the [content-only vertex color write](https://github.com/doldecomp/ogws/blob/e5a4d369011062fe243aa63f6c2e2853854c395d/src/nw4r/lyt/lyt_window.cpp#L350-L362).
The [E1 window setter](../src/render/gx_band.rs#L33720) identifies the content
byte array. The reconstructed [E1 base wrapper](../src/render/gx_band.rs#L33631)
reverses the index-16 dispatch relative to pinned NW4R. Exact E1 parity
still requires raw verification of that branch. Pane binding uses NW4R's
16-byte name comparison. A clip can also bind one `RLTS` material by its
20-byte name, provided exactly one picture uses its authored TEX0 2x4
matrix-30 recipe. Slot 0 Hermite tracks replace S/T translation and scale
while retaining the authored cardinal rotation and untracked components.
The matrix scales and rotates about the texture center before translating.
A clip can instead bind one named picture material's TEXMAP0 with an
`RLTP` step track. Its unsigned 16-bit keys select exact filenames under
`timg` in the same U8 archive. Loading preflights the complete filename table
and requires same-size, single-level direct TPL images. The layout and all
replacement images share one texture lease. Submission changes only the
selected picture's image and retains the authored material sampler and SRT.
This follows [NW4R pattern lookup](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/lyt/lyt_animation.cpp#L157-L170)
and [image replacement](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/lyt/lyt_texMap.cpp#L112-L137).
A named `RLMC` Hermite track can animate the selected picture's authored,
active MAT color channels (0–3), signed C1 TEV register (8–11), and unsigned
K0–K3 konst channels (16–31) used by the authored one-stage combiner.
Only channels read by its RGB vector or RGB/alpha scalar selector can
change. The evaluator adds one half before truncating, saturates MAT and
konst channels to bytes, and declines signed samples outside the S11 interval.
Untracked channels retain their authored values. MAT alpha still passes
through inherited byte opacity. This follows [NW4R material-color sampling](https://github.com/doldecomp/ogws/blob/e5a4d369011062fe243aa63f6c2e2853854c395d/src/nw4r/lyt/lyt_animation.cpp#L195-L215)
and [material channel selection](https://github.com/doldecomp/ogws/blob/e5a4d369011062fe243aa63f6c2e2853854c395d/src/nw4r/lyt/lyt_material.cpp#L659-L728).
C0 and C2 tracks remain outside this path. The konst fixture varies K2 blue
and K3 green alpha alongside signed C1, checks the separate banks at shared
BP addresses, and verifies alpha rejection and rollback for inactive targets.
Shared material instances and window material targets decline. The caller
selects the absolute frame for the full tree. Curves clamp at their endpoints and
use the near-key tolerance. Only strictly ordered keys and unambiguous pane
bindings are accepted. Other material tracks, shared/grouped binding, and
automatic loop playback remain outside this path. Draws use the same
FIFO insertion and texture leases as static RLYT. The independently authored
FIFO fixtures check nested motion, sparse pose components, signed scale,
keyed rotation, subtree visibility, inherited opacity and corner colors
through alpha tests, and sampled texture matrices against XF uploads.
The window color fixture checks animated RGB and inherited alpha on
different content corners, with the border, child and sibling pinned.
The color fixture sets the inheritance flag on both the root (alpha 128)
and window (alpha 255). When an intermediate pane has influence disabled,
RLYT passes the incoming ancestor factor to its descendants, including
uniform pictures. A separate FIFO fixture pins window alpha 48 and child
vertex alpha 78 for a root at 128, a non-influencing window at 96, and
child pane and source alpha at 201. Alpha tests at 78 and 79 distinguish
the two byte truncations from continuous opacity multiplication.
See [NW4R pane propagation](https://github.com/doldecomp/ogws/blob/e5a4d369011062fe243aa63f6c2e2853854c395d/src/nw4r/lyt/lyt_pane.cpp#L241-L261)
and [vertex alpha modulation](https://github.com/doldecomp/ogws/blob/e5a4d369011062fe243aa63f6c2e2853854c395d/src/nw4r/lyt/lyt_common.cpp#L116-L128).
The pattern fixture checks the near-key boundary, terminal clamp, a same-base
sibling, sampler retention, and a malformed late replacement without uploads.
The material-color fixture checks signed C1 words, animated MAT RGB and
inherited alpha, and a same-texture sibling through the authored alpha test.
The fixtures compare EFB color and depth and XFB output. See the
[NW4R resource structs](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/include/nw4r/lyt/lyt_resources.h#L260-L319)
[NW4R curve evaluation and pane targets](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/lyt/lyt_animation.cpp#L16-L120),
[NW4R picture color elements](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/lyt/lyt_picture.cpp#L88-L106),
[NW4R quad emission and alpha modulation](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/lyt/lyt_common.cpp#L123-L170),
[NW4R pane matrix order and alpha propagation](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/lyt/lyt_pane.cpp#L233-L288),
[NW4R texture SRT animation target](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/lyt/lyt_animation.cpp#L138-L153),
[NW4R centered texture matrix construction](https://github.com/zeldaret/ss/blob/9c3c480b245295475919a8192e9cafd37f5d84f2/src/nw4r/lyt/lyt_material.cpp#L28-L52),
and [Gekko quantized store rules](https://datasheets.chipdb.org/IBM/PowerPC/Gekko/gekko_user_manual.pdf#page=111).
The texture-modulate layout path uses both authored alpha comparisons
and their logical operator after TEV modulation. The renderer fixture
checks the four operators, cutoff values, depth and the final XFB.
The single-texture layout path also accepts a static cardinal texture
transform. The fixture checks rotation, signed scale and translation
against FIFO XF matrix uploads on clipped window strips and content.
An explicit single-texture TEV stage can add signed C1 to RGB after texture
and vertex modulation. Alpha uses texture and vertex modulation. The
threaded TPL fixture compares signed color, saturation, alpha rejection,
scissor, EFB color and depth, and XFB bytes against independently encoded FIFO.
An authored two-stage sequence can first add signed C1 to texture RGB and
clamp it, then modulate the resulting RGB and texture alpha by raster RGBA.
The fixture compares the ordered stages against FIFO and distinguishes them
from modulation followed by the same offset. Other two-stage sequences and
implicit TEV programs still use the guest path.
The supported single-stage materials use all four authored RGBA swap tables
and independent raster and texture selectors. A threaded layout fixture
compares swapped RGB and alpha with FIFO, including depth after alpha
rejection and XFB bytes. The single-texture modulation stage also supports
authored konst inputs for either RGB or alpha, including fixed fractions,
selected components, and full register RGB. A threaded fixture compares the
independent selectors, alpha filtering, EFB color and depth, and XFB against
FIFO. Reserved selectors, other stage formats, and indirect-texture formats
still use the guest path.
RLYT materials with one explicit stage can omit channel control, swap tables,
alpha compare and blend independently. They use vertex raster color, the SDK
swap tables, always-pass alpha and source-alpha blending for omitted blocks.
The fixture compares the default green-channel swap and an authored alpha
test in a shorter record against FIFO.
Supported RLYT materials also use authored blend factors, disabled blending,
or reverse subtract. Logic modes still use the guest path because renderer
logic-operation support depends on the device. The threaded fixture compares
layers over an existing destination with FIFO and checks EFB color and depth
and the resulting XFB.
Explicit RLYT materials can select unlit RGB and alpha independently from
vertex color or the authored material register. An omitted register defaults
to white. The selected alpha is scaled by effective pane opacity in byte
space. Nested window fixtures use independent FIFO XF source selection for
contents and frames, including both mixed directions. They compare EFB color,
depth and XFB with inherited opacity, zero-alpha depth writes, and zero-alpha
rejection.
[NW4R channel setup](https://github.com/doldecomp/ogws/blob/e5a4d369011062fe243aa63f6c2e2853854c395d/src/nw4r/lyt/lyt_material.cpp#L807-L844)
The textureless layout path accepts one explicit TEV stage with no texture
maps or coordinate generators. It adds signed C1 to vertex RGB, multiplies
vertex alpha by A1 and applies the authored alpha comparison and blend.
Eligible pictures can omit UVs and an entirely textureless layout needs no
TXL1 or TPL resources. Window frames require a texture for their dimensions.
The threaded FIFO comparison checks signed color, inherited opacity,
scissor, EFB color and depth, and XFB bytes on all three renderers.
Hardware can submit a prepared U8 layout after draining prior FIFO work and
EFB pokes. A partial gather, incomplete GX command or unsupported material
leaves the guest draw available. Archive layout handles, port-owned MDL0
samplers and queued GX outputs keep their referenced textures alive. GX
retires their IDs after the handle and the last referencing output are
released.

Use `--gx-trace <new-file> <first>:<count> <pc,pc,...>` with `--interpreter`
or `--sdk-hooks` to locate the guest command span. For example, the following
local run captures two fields starting at field 320 and watches two example
addresses. Use the call and return addresses from the executable under test.

```powershell
.\target\release\nsmbw-port.exe --game .\game --headless --interpreter --frames 322 --gx-trace .\render.gxtrace 320:2 0x80010000,0x80010004
```

The `pc` records contain the guest cycle, instruction count, LR, r3–r10 and
FIFO positions when execution reaches the address. `written` counts
guest bytes, including a partial gather. `drained` counts complete bursts
already processed by the hardware. Each `burst` contains 32 raw bytes and
their offset in the same stream. A field records the bursts it drains,
which can contain bytes written in the preceding field. A burst with
`linked=0` goes to RAM and may hold display-list data. When a `CALL_DL`
completes, the trace records the exact RAM bytes read by GX, including lists
built by ordinary RAM writes. `fifo_end` is the raw offset after the last
command byte. The trace identifies unavailable RAM and nested calls the
decoder skips. Use decoder state to verify other command boundaries, since
a command can span bursts. Offsets restart after a checkpoint restore.
Each `indexed-xf` record identifies the source RAM word and its XF address
at execution, including loads contained in a display list. Unmapped words
are marked individually, and `fifo_end` identifies the enclosing command.
Add `--gx-trace-ram 0x80010000:r3:0:96` to record the 96 bytes pointed to
by r3 at the first watched address in the example. Each option selects a
watched PC, a register r0 through r31, a signed decimal byte offset and a
length from 1 to 65535 bytes. The corresponding `ram` records follow each
PC event. They include the effective address and byte contents, or
`state=unavailable` for a range outside a single mapped RAM bank.
For E1 opaque rendering, watch `ScnRoot::DrawOpa` at `0x802592e0` and
use `--gx-trace-ram 0x802592e0:r3:232:12` to capture the receiver's
scene slot, draw parameter and mode. The slot chooses a virtual draw
target. Trace that target and its return before associating a FIFO span
with a specific authored model.
Each `begin` record identifies its offset sequence with
`epoch`, including after a restore between fields. `abort` marks a field
where guest execution failed. The trace reports watched addresses reached by the
interpreter and preserves any draw-drop, EFB poke and host draw events in the
captured fields. The two-field System fixture compares inline and threaded
host submission and guest fallback with FIFO-only GX output and interrupts.

Native BRSTM seek uses authored ADPC history to resume at a specific sample.
When the file has no ADPC chunk, a first-block seek decodes the packed prefix
from that channel's HEAD history. Later seeks still require ADPC history.
An authored stream verifies the resulting AX state, stereo DMA samples and
event timing. A missing later-block history leaves guest RAM intact.
The mailbox and AI DMA fixture verifies a seek at a nonaligned loop marker,
the following refill, and a seek within the short final block. Ordinary
refills preserve live AX decoder history. The caller schedules publication
of each source block.
Two adjacent DSP ADPCM blocks in one channel can prefill a contiguous AX
source window. AX keeps its live predictor through the new frame header,
including when it reaches the join partway through an output block.
Stereo publication validates both channels and their AX parameter blocks
before committing a refill, including a two-block prefill. Authored stereo
fixtures check separate predictor histories, exact DMA PCM and a short
final block. The opt-in ring publisher also copies the authored final-block
padding to guest RAM, as the E1 copy does. AX still stops at the playable
end address.
The ring publisher also covers later channel pairs and a final singleton
in an odd active-channel prefix with the full file stride.
For DSP ADPCM `LoopAtMarker`, `ThroughTerminal(first)` stages a contiguous
window from the selected block through the terminal block. Each full block
ends on a DSP frame boundary, so AX reads the next predictor header and
carries decoder history across each join. The complete file loop must fit in
the window. `Seek` names a sample relative to the first staged block.
`SeekInWindow` names an absolute file sample in any staged block and uses
that block's ADPC history. Both use HEAD for block zero if ADPC is absent
and preserve the caller's SRC seed and end policy. AX reloads the file's
HEAD loop context at each wrap. A linked mailbox and AI fixture checks
middle- and terminal-block seek PCM, interrupt timing and atomic rejection.
An E1 binding would need the guest's selected start sample and qualified
ring window from the observed `LoadHeader` and AX publication sequence.
`BrstmPcm16` stages one selected channel's big-endian PCM16 block and AX
source state as a one-shot. Full and terminal blocks preserve the authored
padding in RAM. The inclusive word-addressed end keeps padding outside
playback. The mailbox fixture checks signed PCM, the stop position and
DSP and AI interrupt timing, including a retry after destination validation.
The PCM16 stream modes begin a live window, refill it after AX wraps, and
finish on the terminal block. Refills preserve live decoder history, SRC
phase and caller-owned voice state. The caller observes the wrap and owns
voice scheduling. The fixture checks two complete windows, stale-window
rejection and identical terminal PCM and interrupts after DSP restore.
`BrstmPcm8` uses these same window checks with signed byte samples and
byte-addressed AX cursors. The authored mailbox and AI fixture verifies
a full-block wrap, the playable bytes of a padded terminal block, stale
window rejection, and exact PCM and interrupt timing.
PCM8 and PCM16 rings also support atomic batches of linked voices. The
batch checks padded sample buffers and parameter blocks before publishing.
The mailbox and AI fixture verifies that a stale voice or aliased buffer
leaves both voices unchanged, then checks stereo samples and interrupts
after a valid retry. An odd active prefix can end with a single voice.
For an authored PCM8 or PCM16 file loop, `LoopAtMarker` requires the
complete loop to fit in the staged window. `publish_ax_ring_batch_span`
accepts the terminal block alone, its preceding pair, or
`ThroughTerminal(first)` for an explicit run ending at the terminal block.
PCM channels are copied directly from the file's interleave. The playable
blocks join without padding between them. Playback starts at the window's
first sample and wraps from the inclusive end to the file's loop marker.
The caller selects whether AX carries its last two accelerator samples
or reloads supplied history words. Linked-voice fixtures check signed
stereo PCM and IRQ timing through multiple joins and wraps, and rejection
without writes when the loop is incomplete or a padded range fails checks.
`publish_ax_ring_batch_seek` can instead start each voice at a caller-selected
file sample inside that voice's staged PCM window. The caller supplies the
four SRC history samples and Q16 phase. The inclusive end and selected loop
or stop address still describe the staged window. Linked mailbox and AI
fixtures verify signed direct and interpolated playback on either side of a
block join. An out-of-window seek or seek combined with refill or finish
rejects the entire batch before publication.

The AX command mixer handles DPL2's packed feedback input, four-channel
aux returns and both output feedback planes. A three-block mailbox fixture
checks stereo DMA, aux data, voice parameters and interrupt deadlines.
DPL1 combines its feedback plane with opposite signs in the left and right
buses. A mailbox regression checks that mode alongside stereo and DPL2.
Stereo and DPL2 final PCM use the full signed 16-bit range. A PowerPC
mailbox fixture checks both rails and neighboring samples in guest RAM
and AI DMA after checkpoint restore. The standalone stereo mixer uses the
same final clip and matches the overlapping-voice AX fixture.
AX setup reads the guest studio records and applies signed depop ramps to
the main and auxiliary buses before processing voices.
Ordinary auxiliary returns use the same 32-bit wrapping addition in Debug
and Quick. The PPC fixture checks both wrap directions, full-width
surround feedback and exact stereo PCM after checkpoint restore.
Running voices clear depop contributions for inactive routes. A mailbox
fixture mutes a voice and removes it through the guest studio handoff,
checking that the muted channel stays silent through all 96 AI samples.
Paired ramp flags enable both stereo channels, and the surround ramp
enables its own channel. The main and Remote biquads use nearest-even
rounding for signed Q14 tap sums. Mailbox fixtures verify exact stereo
PCM, aux and surround output, and gain, depop and filter history writeback.
The main and Remote low-pass filters use an unsigned Q15 input coefficient,
a signed Q15 feedback coefficient and the full signed 16-bit history range.
A PowerPC mailbox and AI DMA fixture checks every sample with negative
feedback and verifies positive-feedback continuation from saved history
after restoring a machine checkpoint.
The AX mailbox copies the word span declared by the command-list header.
Partial commands are ignored. DSP checkpoints preserve the span during
both stages of submission and accept earlier checkpoint formats.
When AX writes stereo PCM, it queues output-complete mail (`0xDCD10004`)
before the list's scheduled yield (`0xDCD10002`). The PowerPC fixture
checks the written PCM, both mailbox IRQs and the AI DMA deadline after
restoring with the output-complete mail pending.
AX auxiliary returns use signed 32-bit wraparound when adding to the main
buses. The PowerPC fixture crosses both arithmetic limits and checks stereo
PCM, surround feedback, and the same interrupt timing across restore.
A same-task continuation closes the previous yield's task decision and
keeps the current mix for the next command list. DSP checkpoints retain
the twelve main and auxiliary mix planes. Older checkpoints start with
silent planes. An authored PowerPC output-only list checked exact stereo
DMA, surround and auxiliary feedback, and IRQ deadlines after a fresh
restore and a rewind into a machine with a later mix.
A retired task can return to ROM while AI DMA continues. A queued successor
starts with a fresh AX mix when both DRAM transfer records are zero.
Saved-DRAM task switches use
the existing HLE fallback. PowerPC fixtures check the mailbox replies,
PCM and IRQ deadlines, and checkpoints taken during task handoff.

AI DMA latches the first address and length on the rising PLAY write.
Writes that follow prepare a later transfer. The blocks-left register
reports zero-based 32-byte bursts remaining on the active transfer.
The guest fixture checks immediate readback, descriptor rewrites before
the first hardware advance, checkpoint resume, PCM and IRQ deadlines.
Clearing PLAY submits the captured PCM at the transfer's latched rate and
cancels unread bursts. The stop fixture checks the exact prefix through a
checkpoint and the PCM and completion timing of a fresh transfer.
The AI streaming counter follows the selected 32 or 48 kHz rate. A live
rate change preserves completed samples and starts a fresh fractional
interval. At a timer match, AI latches its status and raises PI cause
`0x20` when enabled. Guest PPC fixtures check the rate change, interrupt
masks and acknowledgement, counter wrap, and checkpoint resume at the
existing hardware poll cadence.
The Wii Remote AX output command writes four 18-sample planes. To exercise
active voices, supply a local 4096-byte big-endian DSP coefficient image
with `--ax-remote-dsp-coefficients <file>`. Use the same image when restoring a
checkpoint. The mailbox fixtures check phase, low-pass and biquad history,
routing, ring output and ordinary AI timing with authored coefficients.
Remote depop writes four main tails followed by four aux tails to the
voice parameter block. The guest publishes those tails as interleaved
main and aux studio records. A PowerPC fixture checks all eight tail
values and the decay on each speaker after checkpoint restore.
Lists with unrecognized remote filter flags use the prior path. The sweep
accepts `-AxRemoteDspCoefficients` and fingerprints the image. Compare with
`-RequireNativeAxRemoteSrcCoverage` to verify at least one case used the route.

`--native-ax-direct-src2` selects direct accelerator reads for eligible
PCM8, PCM16, and ADPCM voices with SRC disabled. Use the same flag on
checkpoint restore. The port reports the number of voice blocks rendered
by this route. PowerPC fixtures verify exact stereo PCM, cursor, fractional
phase, and input history for both SRC2 options across checkpoints.

`--native-ax-fixed-src1` selects signed Q16 interpolation after advancing
the source cursor for eligible linear SRC voices. Use the same flag on
checkpoint restore. The port reports the number of voice blocks rendered
by the route. The PowerPC fixture verifies fractional and above-unity
source steps, negative interpolation, PCM and parameter-block history.

For main AX polyphase SRC, supply a local 4096-byte big-endian DSP image
with `--ax-main-dsp-coefficients <file>` or use `-AxMainDspCoefficients`
in a sweep. This option selects the main route independently of the Wii
Remote image. Supply the same main image when resuming a checkpoint.
The guest fixtures check all three coefficient banks, source cursor and
history across restore, and fallback for unsupported selectors or ratios.
The slow-rate fixture checks the Q16 carry before filtering and the same
coefficient row and input history on every output at a zero step. These
fixtures use authored coefficients. The free replacement DSP image contains
independently generated coefficients. See the
[Dolphin free DSP ROM notes](https://github.com/dolphin-emu/dolphin/blob/master/docs/DSP/free_dsp_rom/dsp_rom_readme.txt).
Keep the image provenance with any stock-audio comparison. The sweep
fingerprints the image. Compare with
`-RequireNativeAxPolyphaseSrcCoverage` to require actual main-route blocks.
The 32 kHz stereo WAV covers the main AI output. One 96 kHz timeline
schedules a frame every three ticks across 32 and 48 kHz DMA segments,
up to the end of the capture. A fractional output in a segment's last
frame holds that frame when the rate changes or the capture ends.
Authored fixtures check exact PCM and RIFF sizes across split writes.
Verify Wii Remote output and each filter mode against matched guest ring
and parameter-block captures.
The AX compressor reads its attack and release gains from guest RAM. The DSP
checkpoint preserves release position and can load earlier checkpoint formats.
The mailbox fixture checks attack, retrigger, signed scaling, release,
unavailable gain rows and resuming midway through release.

For the E1 stream path, trace `StrmPlayer::LoadHeader` (`0x8027d660`),
`StrmPlayer::LoadStreamData` (`0x8027d960`) and `__AXServiceVPB`
(`0x801a25c0`) from a seed before a streamed music transition. Capture RAM
and PCM through the first refill and loop to verify the per-channel guest
buffer copy and subsequent AX parameter publication.
At `LoadStreamData` entry, `r3` identifies the player and `r4` the
FileStream. Capture the channel count and first ring pointer with
`--gx-trace-ram 0x8027d960:r3:2064:16`, then inspect each selected
channel's copy and flush. The guest loop batches up to two channels in
one read. At `__AXServiceVPB`, capture the source index and dirty bits
with `--gx-trace-ram 0x801a25c0:r3:24:8` and the DSP table pointer with
`--gx-trace-ram 0x801a25c0:r13:-20600:4`. Trace the matching file seek,
payload and guest ring writes before enabling a live publication path.
The E1 read verifier matches a completed two-channel FileStream read
against the mounted FST extent and both guest ring copies. The System
fixture connects that check to real guest IPC, PowerPC stores, AX PCM
and AI interrupt timing. An AX check follows both E1 voice owners through
full parameter-block copies or the exact `0x8400` address and decoder
publication for running PCM8/PCM16 voices. The partial case checks the
retained DSP state and the CPU's running-state readback. Both paths check
flags-zero readback after DSP and reject moved ring slots or stale
scheduler generations.

`System::queue_e1_stereo_ring_copy` lets an interpreter caller supply one
binding with the mounted BRSTM bytes, live FileStream, expected slot and
read length, and both source VPBs. `run_field` observes the matching
FileStream virtual read and validates its return before qualifying the
first ring memcpy. The guest executes the surrounding scheduler, cache
flushes and AX publication. The System fixture includes a matching-looking
copy before the read, then verifies that only the two copies after the
successful guest DI read are accounted. CPU state, padded ring bytes,
AX readback and stereo PCM match the interpreted run. A mono file can
queue one channel through `System::queue_e1_mono_ring_copy`.
The player must still own the captured FileStream at `+0x808` when the
binding queues, observes the read and accounts a copy. The publication and
readback checks keep that pointer and the mounted DVD descriptor identity.
The file cursor can move between those checks as other reads proceed. The
PPC fixture rebinds the player to a second descriptor for the same extent
and verifies that the old queued copies stay with the guest.
The opt-in also retires a matching queued or armed trial when either
interpreter runner reaches the reviewed E1 `StrmPlayer::Stop` or
`StrmPlayer::Prepare` entry. Decoded blocks stop at those entries. The
guest performs teardown and preparation, and another player's calls
leave the trial intact. The authored mounted fixture reuses the same
FileStream, VPBs and ring addresses, verifies guest copies and flushes
with zero stale native copies, then explicitly rebinds for two accounted
copies.
The same binding accepts DSP ADPCM, signed PCM8, and big-endian PCM16
BRSTM data. It checks the live NW4R format and interprets active AX cursors
in the codec's address units when qualifying the full padded copy span.
Authored mounted-file fixtures verify stereo PCM and interrupt timing for
both PCM formats and guest fallback when an active cursor occupies the slot.
The PCM publication witness requires the SDK's gain and zero coefficient
taps. Full-copy and readback checks revalidate the player format and channel
counts. The flags-zero readback checks the unchanged DSP stream and loop
configuration while allowing live decoder history to advance. The caller
observes the guest AX service and owns the playback timing.

For an active channel prefix, the caller can retain each completed read
and its ring copies with `System::capture_e1_ax_ring_batch` before staging
is reused. `System::capture_e1_active_ax_publication` checks the
ordered batches against the mounted file, slot, generation, and live
voice owners before guest AX service. An authored four-channel PCM16
file with three active voices checks the pair plus singleton, the full
file block stride, unchanged inactive ring, exact stereo AI samples and
interrupt timing, and the final CPU readback.
The mounted PCM16 start witness also checks a nonzero sample seek into an
ordered prefill. An authored PPC handoff maps sample 27 to file row 1,
sample 11, then publishes CUR at that sample and LOOP and END around four
verified physical slots. The fixture checks exact PCM and AI IRQs across
three slot joins, and rejects a wrong cursor, an END in the unloaded fifth
slot, or missing, stale or reordered rows. This covers the address handoff
and the guest AX service copy.
The mounted stereo ADPCM start witness covers a nonzero block-aligned
seek into the same prefill. PPC reads the selected ADPC row through DI,
copies its YN pair into each voice's decoder state, and takes the
predictor from the first packed frame. The authored row-1/sample-56
fixture checks inclusive nibble bounds, exact PCM and IRQs across two
slot joins, and refusal of a wrong row, predictor, or nonzero
within-block offset.
The mounted stereo PCM16 pause witness captures the clean CPU and DSP
parameter blocks from a verified prefill. It checks the E1 pause flags,
the `0x104` run-state and envelope update, and the guest depop request
before service. The PPC fixture checks one signed depop ramp, a silent
period, and exact resumed PCM and IRQs from the frozen cursor, SRC phase,
and decoder history. Changed ownership, ring bytes, or preimages invalidate
the witness.
The running mounted stereo PCM16 pitch witness checks the post-conversion
Q16 ratio and steady envelope in the E1 `0x20100` update. The PPC fixture
changes the ratio at a nonzero SRC phase, verifies that service retains the
cursor and interpolation taps without depop, and checks exact stereo PCM
and AI interrupts over both periods. Full SRC-reset flags, mismatched ratios,
and stale decoder state decline this witness.
The mounted stereo PCM16 envelope witness checks the running `0x100`
publication against the guest AxVoice gain and signed delta. The PPC fixture
derives opposite ramps from the owner targets, verifies that AX service
changes only the envelope, and checks exact PCM, AI interrupts and gain
readback over the 96-sample ramp. Pending owner flags, a mixed `0x200`
update, depop, or stale SRC state invalidate the witness.
The mounted stereo PCM16 main mix witness checks E1's `0x00800112`
publication with remote output disabled. It takes the guest-converted
main L/R targets, checks the owner endpoints and signed mixer deltas, and
preserves the live SRC and decoder state. The authored PPC fixture checks
exact stereo PCM, AI interrupts and separate CPU/DSP mixer state after a
96-sample pan ramp.
The same `0x00800112` publication witness covers main and AUX A L/R
with surround, AUX B/C and remote disabled. An authored PPC fixture verifies
signed AX command `0x05` send planes and their bounds, processes the first
send in a separate guest return buffer, and checks exact dry-plus-wet
stereo PCM and AI interrupts with the existing return opt-in. Stock effect
selection and guest bank cadence still need separate evidence.
For a running stereo PCM loop, the witnessed E1 `0x3800` publication
checks the live cursor in the retained terminal slot and the block-aligned
file loop start in the retained successor slot. AX service publishes the
loop flag and addresses while returning the live cursor and running state.
The PPC fixture preserves SRC and decoder state through the first wrap and
checks stereo PCM, AI timing, and stale-slot decline.
When `UpdatePlayingBlockIndex` schedules this update one block early, the
three-slot witness also checks the playing row and column, the live cursor
in that slot, and the contiguous transition into the terminal slot. The
authored PPC fixture crosses both that transition and the first wrap.
The three-slot ADPCM witness checks the mounted HEAD loop predictor and
both history words against the guest player and VPBs. Its `0x43908`
publication also sets the voice type to normal and writes the envelope,
while preserving the live decoder and SRC state until the first wrap.
The authored PPC fixture checks that AX jumps to the first data nibble
in the successor slot, reloads the HEAD state, and produces the expected
stereo samples, AI interrupt, and flags-zero readback.
The same preemptive witness accepts ordered active-prefix batches for
all three rows. An authored four-channel file plays a pair and singleton
with distinct ADPCM loop predictors and histories. PPC selects each
channel's mounted HEAD record, and both AI periods check exact signed PCM
and flags-zero readback. An inconsistent HEAD, coefficient, or retained
batch invalidates the witness.
For the return to streaming at the physical ring wrap, the witness pairs
that file-loop publication with the mounted slot-zero refill and the
loader's pending per-channel predictor update. It checks the guest's
`0x43908` publication of the full ring bounds and stream voice type. AX
uses the refilled predictor at the next wrap and carries both live history
samples into the new slot. The four-slot PPC fixture checks the samples,
AI interrupts, flags-zero readback, and refusal of stale refill evidence.
For three active channels in a four-channel file, the caller retains the
pair and singleton copy receipts before the guest publishes pending
predictors. The verifier checks the complete slot-zero row against the
pending predictors, then checks stream rearm after the guest consumes the
flag. The PPC fixture covers the full last physical slot and the new
slot zero, with exact mixed PCM, IRQs, decoder history, and flags-zero
readback across three AI periods.
The opt-in native ADPCM paths also handle the forward file wrap and later
DMA blocks beyond the old END. Preflight checks the exact frame fetches
through the inclusive END and in the successor independently, including
any eagerly fetched predictor header. Authored mailbox and AI DMA fixtures
cover all six SRC preparations across separate RAM banks. The four-slot
PPC fixture uses Fixed SRC1 for both voices in all three DMA periods.
Native PCM8 and PCM16 also follow a forward loop over separately checked
sample spans. A streaming voice carries both latest samples across END,
while a normal voice starts the successor from its loop histories. The
mounted E1 PCM fixture uses the same `0x3800` update and checks two DMA
periods in a four-slot ring, with the second starting beyond the old END.
The active-prefix PCM witness accepts ordered batches for all three retained
rows. A four-channel PCM16 fixture plays a pair and singleton across the
prior row, terminal row and forward successor. It checks signed stereo PCM
at Fixed SRC1, AX and AI timing, flags-zero readback, and rejection of
incomplete, reordered, differently owned or stale batches.
For a nonlooping stream, the terminal `0x3800` witness checks the
retained preceding and terminal slots, the inclusive playable end, and
the initialized AX manager zero buffer. The authored PPC fixture checks
terminal PCM and following silence for PCM8, PCM16, and ADPCM, with
DSP and AI IRQ timing. The status-0 completion callback becomes eligible
after flags-zero readback reports the halted cursor in the zero buffer.
The active-prefix witness accepts mono and ordered pair/singleton batches
for both slots. Authored PCM16 playback covers mono and three active
channels in a four-channel file, including the full file stride, exact
mixed PCM, and one status-0 callback per track. Changed owners, mixed
generations, or overwritten prior-slot bytes invalidate the witness.
The existing native SRC opt-ins also handle canonical streaming
one-shots. They fetch through the inclusive END and keep synthesized
SRC zeros out of decoder history. The mounted fixture checks legacy
SRC2's two seeded samples and Direct SRC2's immediate fetch separately,
with the same halted cursor, IRQ timing, and guest completion in both.

For a local seeded E1 trial, supply `--load-state <seed>` and
`--e1-stream-binding <binding.toml>`. The flag selects the interpreter and
introduces one captured binding. Capture the seed with the FileStream and
source voices present, before the intended refill. Set `seed_field` and
`seed_cycles` to the checkpoint values and `partition_file_start` to the DVDFileInfo start
converted from words to bytes. Set `brstm` to the local BRSTM snapshot,
relative to the binding file. Use the captured LoadStreamData `r3`, `r4`,
`r5`, `r7` and `r8` for `player`, `file_stream`, `read_offset`,
`bytes_per_channel` and `slot`. Set `bytes_read` to the observed FileStream
return and `source_vpbs` to the one or two CPU VPB addresses in file-channel
order. TOML integers accept hexadecimal guest addresses.

After restoring the seed, the frontend checks the field and cycle, the
live FileStream descriptor, and the complete BRSTM bytes at the mounted
FST extent. The binding waits for the matching guest read and copy calls.
A declined binding leaves the interpreter running and reports the reason.
The `E1 stream binding` exit line counts the scoped committed calls and
bytes. A zero count means the run has no accounted copy for this binding.

For an authored parity sweep, use the same seeded scene and checkpoint in
both runs. Add `-E1StreamBinding <binding.toml> -E1StreamCase <scene>`
to the candidate's `-CaptureParity -Scenes` invocation. The sweep
fingerprints the exact TOML and its resolved BRSTM bytes as candidate setup.
Capture and resume require the same identity and the complete committed
call and byte counts. Run `nsmbw-port --inspect-e1-stream-binding <binding.toml>`
to read the SHA-256 and the expected counts, then compare with
`-ExpectedE1StreamBinding <scene>:<sha256>:<calls>:<bytes>`. This
requires equal replay inputs and finalized PCM and an unbound reference.

For verified interpreter call sites, pass `--sdk-hooks <file>` to a local run,
or pass `-SdkHooks <file>` to the seeded replay or course sweep. List one
aligned cached guest address and operation per line, with optional `#`
comments. An optional `disc-version E1` header checks the actual boot-disc
revision before starting the game. The frontend runs the interpreter for
that session. Accounted mode is the default for the map.
`NSMBW_RUST_BODIES=1` selects lockstep and
`NSMBW_RUST_BODIES_VALIDATE` controls the budget. Check the `native body` line
for each mapped address to see which calls were exercised.

The [E1 SDK map](../scripts/phase3-sdk-e1.txt) binds OS and paired-single
operations to the reviewed USA revision 1 addresses. It enables
`accounted-budget per-entry`, so frequently called SDK functions leave an
independent validation budget for the other mapped sites.
Mapped RAM and math routines stay in PPC if the original would reach a
hardware poll before the accounted call could return.

The optional `strcpy` and `strstr` entries cover E1 `0x802e1938` and
`0x802e1c88`. The former copies through the NUL across validated
nonoverlapping RAM, and the latter returns the first match before the
haystack's NUL. The substring search also follows E1's null-needle
behavior. The SDK fixture compares guest CPU state, cycles and RAM for
cached aliases, a terminator at the RAM boundary, overlapping copy
fallback and a copy interrupted by a poll.

The optional wide-character SDK entries read big-endian 16-bit units.
`wcslen`, `wcscpy`, `wcsncpy`, `wcscmp` and `wcschr` stop at the
wide NUL, with `wcsncpy` padding to its element count and `wcscmp`
returning the full unsigned-unit difference. `wmemchr` and `wmemcpy`
use the supplied element count across embedded zero units. The accounted
`wmemcpy` path checks the E1 wrapper and its byte-copy tail, and keeps
watched or independently registered copies on the normal dispatch path.
The wide-character SDK entries use the guest path in direct mode.
The SDK fixture checks aliased RAM, separate surrogate units, the raw
`wmemchr` needle, zero-count calls and a watched byte-copy entry.

The `mbtowc-noconv` and `wctomb-noconv` entries cover the E1 locale
callbacks at `0x802ded94` and `0x802dede0`. They widen a byte to a
big-endian halfword or write its low byte, with the original null and
length results. The SDK fixture executes the guest's indirect lookup
through the live locale table and checks two native callbacks and a
guest-selected replacement.

The optional `mbstowcs` and `wcstombs` wrappers use the built-in one-byte
callbacks when the live table selects them. The checked paths preserve the
E1 length and terminator rules, including the input scan for a null wide
destination and the wide-NUL check at the byte output bound. They validate
the caller's output even when it lives on the stack. Overlapping RAM or a
different locale callback runs through the original guest call. The PPC
fixture covers both widths, exact bounds, short buffers, switched callbacks
and mirrored overlap.

The optional `atoi` entry at E1 `0x802e2108` follows the live character
classes for leading whitespace and decimal digits. It clamps at the signed
32-bit bounds and writes `ERANGE` only on overflow. Eligible calls validate
the original parser, character callback, return value and errno word. The
authored PPC fixture checks both signs, unsigned accumulation overflow,
changed character classes and the stop at the first non-digit.

The available operations are `memcpy`, `memmove`, `memset`, `memcmp`, `memchr`, `memrchr`,
`strlen`, `strnlen`, `strcmp`, `strncmp`, `strcpy`, `strncpy`, `strcat`, `strncat`,
`strchr`, `strrchr`, `strstr`, `wmemcpy`, `wmemchr`, `wcslen`, `wcscpy`,
`wcsncpy`, `wcscmp`, `wcschr`, `mbstowcs`, `wcstombs`, `atoi`,
`mtx-point`, `mtx-paired-point`, `mtx-direction`,
`mtx-compose`, `mtx-identity`, `mtx-copy`, `mtx-translation`,
`mtx-translation-apply`, `mtx-scale`, `mtx-scale-apply`, `mtx-paired-concat`,
`mtx-paired-concat-array`, `mtx-inverse`, `mtx-inverse-transpose`, `mtx-quaternion`,
`mtx-frustum`, `mtx-perspective`, `mtx-ortho`, `mtx-light-frustum`,
`mtx-light-perspective`, `mtx-light-ortho`, `mtx-look-at`, `mtx-rot-trig`, `mtx-rot-axis`,
`vec-add`, `vec-sub`, `vec-scale`, `vec-cross`,
`vec-normalize`, `vec-magnitude`, `vec-dot`, `vec-square-distance`, `vec-half-angle`,
`gx-pos-matrix`, `gx-normal-matrix`, `gx-texture-matrix`,
`gx-set-projection`, `gx-set-projectionv`, `gx-get-projectionv`, `gx-flush-projection`,
`gx-set-viewport`, `gx-set-viewport-jitter`, `gx-flush-viewport`,
`gx-set-scissor`, `gx-get-scissor`, `gx-set-scissor-box-offset`,
`gx-set-clip-mode`, `gx-set-matrix-index`,
`gx-set-color-update`, `gx-set-alpha-update`, `gx-set-z-mode`, `gx-set-z-comp-loc`,
`gx-set-dither`, `gx-set-dst-alpha`, `gx-set-blend-mode`, `gx-set-field-mask`,
`gx-set-pixel-format`, `gx-set-field-mode`, `gx-flush-texture-state`, `gx-invalidate-tex-all`,
`gx-init-tlut-obj`, `gx-init-tlut-region`, `gx-init-tex-cache-region`,
`gx-set-tex-region-callback`, `gx-set-tlut-region-callback`,
`gx-texobj-set-wrap`, `gx-texobj-set-tlut`, `gx-texobj-set-filter`, `gx-texobj-set-lod`,
`gx-texobj-get-lod-all`, `gx-texobj-set-user-data`,
`gx-texobj-get-all`, `gx-texobj-get-width`, `gx-texobj-get-height`, `gx-texobj-get-format`,
`gx-texobj-get-wrap-s`, `gx-texobj-get-wrap-t`, `gx-texobj-get-mipmap`,
`gx-texobj-get-tlut`, `gx-texobj-get-user-data`,
`alarm-create`,
`alarm-set-user-data`, `alarm-get-user-data`,
`alarm-cancel`, `alarm-cancel-internal`, `alarm-insert`, `alarm-set-one-shot`, `alarm-set-periodic`,
`clock-read-time-base`, `clock-get-system-time`,
`thread-queue-init`, `thread-wake`, `condition-init`, `condition-signal`, `condition-wait-release`,
`thread-sleep`, `thread-yield`, `thread-select-forced`, `thread-create`,
`thread-exit`, `thread-cancel`, `thread-cancel-suspended`, `thread-cancel-ready`, `thread-cancel-waiting`,
`thread-cancel-running`, `thread-cancel-running-detached`,
`thread-cancel-queued-detached`,
`thread-join`, `thread-detach`, `thread-suspend`,
`thread-resume`,
`thread-priority`,
`scheduler-disable`, `scheduler-enable`, `thread-switch-callback`,
`mutex-init`, `mutex-lock`, `mutex-try-lock`, `mutex-unlock`, `mutex-unlock-all`,
`context-clear`, `context-init`, `context-save`, `context-install-owner`,
`context-load`,
`context-get-current`, `thread-get-current`, `thread-get-priority`,
`thread-is-terminated`, `interrupt-disable`,
`interrupt-enable`, `interrupt-restore`,
`heap-set-current`, `heap-set-alloc-mode`, `heap-set-group-id`,
`heap-block-size`, `heap-free-bytes`,
`heap-allocatable-bytes`, `heap-adjust`, `heap-resize`, `heap-exp-resize-locked-shrink`,
`heap-exp-free`, `heap-exp-free-locked`,
`heap-exp-recycle`, `heap-exp-create`, `heap-exp-carve-detach`,
`heap-frame-restore`, `heap-frame-adjust`, `heap-frame-init-prefix`,
`heap-frame-create`, `heap-frame-finalize-tail`,
`heap-frame-alloc`,
`heap-frame-free`, `heap-frame-allocatable-bytes`, `heap-frame-record`,
`heap-remove-list-object`, `heap-append-list-object`, `heap-list-init`,
`unit-heap-create`, `unit-heap-alloc`,
`unit-heap-free`, `unit-heap-free-count`, `message-init`,
`message-send`, `message-receive`, `message-receive-wake`,
`message-send-wake`, `message-send-adaptive`, and `message-receive-adaptive`.

The paired-single matrix entries write 48 bytes at the destination on a
four-byte boundary. Identity, translation and scale take the destination in
r3. Copy and the two apply operations take source and destination in r3 and
r4. Translation and scale factors use the scalar lanes of f1–f3.
For matching paired-single copy and identity instructions, accounted mode
reproduces the floating-point scratch registers and instruction counts
without replaying the full body. The System fixture compares destination
bytes, CPU state and timing against PowerPC, including mirrored addresses,
nonfinite copy operands and a hardware-poll boundary.
A matched copy also accepts shifted RAM aliases. A later load reads any
overlapping words already written by an earlier pair. The fixture checks
two forward shifts, one backward shift, and the preserved raw float bits.
[libogc copy schedule](https://github.com/devkitPro/libogc/blob/635e9e02878dbdc11a5077089e973df33a93fea5/libogc/gu_psasm.S#L103-L118)
Matching translation and scale instructions use their live SDA2 constants
and the scalar lanes of f1–f3. They preserve the scratch FPRs and the
truncated store bits, including signed zero and NaN payloads. An alternate
store order is checked through the existing shadow path.
Matching `mtx-scale-apply` and `mtx-translation-apply` schedules preserve
the paired loads, stores and scratch registers, including shifted RAM
aliases. Scaling can observe an earlier store in its final source pair.
Translation reads every source pair before its first store. The System
fixture checks both schedules against PowerPC, including register state,
cycles, signed zero and NaN bits.
[libogc apply routines](https://github.com/devkitPro/libogc/blob/635e9e02878dbdc11a5077089e973df33a93fea5/libogc/gu_psasm.S#L273-L297) ·
[translation schedule](https://github.com/devkitPro/libogc/blob/635e9e02878dbdc11a5077089e973df33a93fea5/libogc/gu_psasm.S#L342-L363)
`mtx-paired-point` accounts matching float paired-single point transforms
with row-at-a-time or pipelined coefficient loads. The System fixture
compares final FPRs, cycles and RAM with PowerPC. Mirrored destinations
verify which loads see the preceding output stores.
The pipelined schedule is documented in
[libogc's paired-single implementation](https://github.com/devkitPro/libogc/blob/635e9e02878dbdc11a5077089e973df33a93fea5/libogc/gu_psasm.S#L615-L637).
`mtx-inverse` matches the paired-single body before accounting either
return. It takes source and destination in r3 and r4 and returns 0 for a
zero determinant or 1 after storing the inverse. It uses the interpreter's
reciprocal estimate and the same fused refinement. The fixture checks CPU
state, both return paths, shifted RAM aliases, and altered code.
`mtx-inverse-transpose` matches the separate 200-byte paired-single body.
It reads the linear coefficients only and writes the inverse-transpose
with a zero translation column. The PowerPC fixture covers unused
nonfinite translation values and a source ending at the RAM boundary.
`mtx-quaternion` builds a 3x4 rotation matrix at r3 from four components
at r4. It checks the paired-single body with its loaded scratch-register
assignments and reads the constant addressed through r2. The System
fixture covers two register allocations, non-unit inputs, shifted RAM
aliases, the return poll boundary, and PPC fallback for a zero norm.
Paired concatenation takes the left matrix, right matrix and destination in
r3–r5. The array form takes the right array in r4, the destination array in
r5 and its matrix count in r6. Its destination must be disjoint from both
sources.
The frustum and orthographic builders take the aligned 64-byte destination
in r3 and the top, bottom, left, right, near and far planes in f1–f6. They
check the E1 constants addressed through r2 and preserve single-precision
rounding at each step. Degenerate planes, nonfinite results, and destinations
overlapping the constants use the original path.
`mtx-perspective` leaves the prologue and E1 tangent call in PowerPC. At
the verified instruction after the call, it takes the live tangent result
and the preserved aspect and depth values, then checks the original
scalar store sequence before committing the native matrix. The entry's
accounted budget covers the replacement. The System fixture checks a
guest timebase read and RAM side effect inside the tangent call, a
changed suffix, a watched instruction, and the return polling boundary.
`mtx-light-perspective` uses the same live tangent return and checked
store path, with the preserved aspect, two scales, and two offsets.
Its twelve words form a 3x4 texture-projection matrix. The System fixture
checks mirrored RAM addresses, a destination ending exactly at the RAM
boundary, and preservation of the word after the matrix when present.
`mtx-light-frustum` at `0x801c0f20` and `mtx-light-ortho` at `0x801c10d0`
take the top, bottom, left and right planes in f1–f4. Frustum then takes
the near plane, both texture scales and both offsets in f5–f9. Ortho takes
the scales and offsets in f5–f8. The accounted path checks the addressed
constants and all RAM writes against PowerPC. The System fixture exercises
fused and split offset operations, degenerate planes, mirrored RAM and a
destination with room for exactly twelve floats.
`mtx-look-at` at `0x801c0da0` follows the two normalization and two cross
product calls at their original guest sites. The matched tail uses the
live eye and the right, up and view vectors. It checks each matrix word
against the original store with single-rounded products and (x + y) + z
addition. The System fixture checks that the helper calls can overwrite
their argument registers and that observed, changed or overlapping
tails use PPC.
The axis rotation entry takes its aligned 48-byte destination in r3, the
axis character in r4, and the caller's sine and cosine in f1 and f2. It
checks the E1 constants through r2 and uses the float GQR0 store path.
The System fixture checks all three axes, signed zero, and PPC fallback
for quantized stores or changed constants.
`mtx-rot-axis` at `0x801c0aa0` takes the matrix destination in r3, the axis
vector in r4 and the sine and cosine in f1 and f2. The E1 caller's two
trigonometric calls stay in PowerPC. The native builder uses the same
axis normalization and the paired store arithmetic of the SDK, including
the two fused off-diagonal terms. The fixture covers guest observations
inside both trig calls, overlapping buffers and an exact 48-byte output
at the end of a RAM bank.
`gx-set-projection` and `gx-set-projectionv` stage the E1 GX projection
type and six coefficient words and set the projection dirty bit.
`gx-get-projectionv` reads the same record using the live SDA type markers.
The separate `gx-flush-projection` sends the six coefficients followed by
the raw type word to XF `0x1020` through the hardware gather pipe.
The fixture checks staged state, dirty-bit neighbors, overlapping
readback, the unmodified FIFO before flush, and the linked XF result.
`gx-set-viewport` and `gx-set-viewport-jitter` stage six viewport words
and set the viewport dirty bit. The jitter setter uses the live SDA half
value for field zero. `gx-flush-viewport` uses the staged depth scale and
offset with the live SDA viewport bias, preserving individual single-precision
operations. It checks all six scalar words against the guest stream before
publishing the XF packet at `0x101a`. The fixture checks both field paths,
scalar store truncation, signed zero, dirty-bit guards, and linked FIFO bursts.
`gx-set-scissor` updates both cached BP rectangle words, preserving their
reserved bits, and publishes them in order. `gx-set-scissor-box-offset`
publishes BP register `0x59`. Both verify the guest RAM and FIFO writes
before committing them through the gather pipe and clearing the two-byte
marker. `gx-get-scissor` reads the cached words with signed coordinates
and inclusive dimensions. The fixture checks mirrored output aliases,
a watched writer, marker neighbors, and BP commands crossing a FIFO burst.
`gx-set-clip-mode` publishes the raw mode to XF `0x1005`.
`gx-set-matrix-index` selects the cached value at `+0x80` or `+0x84` and
publishes it to matching CP and XF registers in that order. Both set the
two-byte GX marker to one. The fixture checks the original branch's
retired cycles, both register pairs, marker guards, and the linked FIFO
state across three gathers.
The E1 color-update, alpha-update, Z-mode, Z-compare-location, dither and
destination-alpha setters update their own fields in the four cached pixel
registers. Each verifies the cached word write, its BP packet and the
two-byte GX marker clear in guest order. The PPC fixture preserves
unrelated fields and compares FIFO bytes across gathers. It also covers a
watched entry and a mismatching guest packet that stays in PPC.
`gx-set-blend-mode` preserves the cached pixel control bits and publishes
the blend factors, logic operation and mode bits to BP before updating the
cached word. `gx-set-field-mask` sends the two field bits to BP `0x44`.
Both check the final GX marker write. The fixture checks all four blend
modes, raw input masking, the two individual field bits and three FIFO
gathers. It shows that a reordered blend body stays in PPC even when its
final values match. The renderer applies BP `0x44` to native EFB scanlines
for FIFO and inserted host draws. Both fields use the existing full scissor.
A single-field draw uses row scissors so masked rows receive neither color
nor depth. Field rows whose edges collapse at reduced resolution are skipped
to avoid blending the same pixel twice. New GX checkpoints retain the mask.
Older GX checkpoints keep both fields enabled, and DFF replays use the recorded
BP word. The field scissors also limit rasterized depth-before-alpha writes.
`gx-set-pixel-format` reads the live E1 format table, updates the PE cache,
and publishes the new PE word only when changed. The changed path also
updates the cached anti-alias bit and marks general mode dirty. A raw
table entry of four selects the extra Y-family BP update, including when
the PE word is unchanged. The PPC fixture covers these paths, a modified
table entry, an out-of-range fallback, and an observed indexed load.
`gx-flush-texture-state` publishes the live cached texture state and clears
the GX marker. `gx-set-field-mode` and `gx-invalidate-tex-all` verify both
original calls to it, the BP packet sequence, the caller linkage stores, and
the return PC before committing any writes. The fixture also checks that a
traced helper still runs in PPC and that nested SDK entries do not duplicate
the FIFO writes.
The explicit `gx-texobj-*` entries cover E1 texture-object fields in RAM.
The filter setter checks the live SDA selector and both masked word writes.
Bulk readback preserves the original word, halfword, and byte store order,
including when output pointers overlap. When an output aliases an unread
object field, PPC preserves the interleaved read. The fixture also covers
an object at the end of a RAM bank, mirrored addresses, and a watch between
the two filter stores.
[libogc texture-object field accessors](https://github.com/devkitPro/libogc/blob/e1705d1d6242286048dd59f5aa8abcbbce6fee29/libogc/gx.c#L3134-L3160)
`gx-texobj-set-lod` verifies the E1 clamp branches and single-precision
quantization against the live SDA2 constants and filter selector. It
checks both filter-word writes and the final LOD word while staging the
caller-disjoint stack frame. The authored PowerPC fixture compares the
scratch spill bytes, rounded fields, mirrored buffers, CPU state and
timing. A changed store or an SDA2 constant alias into the texture words
runs through the original guest route.
[GX LOD field packing](https://github.com/devkitPro/libogc/blob/e1705d1d6242286048dd59f5aa8abcbbce6fee29/libogc/gx.c#L3105-L3127)
`gx-texobj-get-lod-all` checks the inverse filter table, signed bias,
LOD scales, and the standard integer-to-double conversion constants.
It reads the ninth argument from the caller's stack and stages the
callee's conversion spills. The fixture checks all eight outputs, including
the order of overlapping outputs, changed conversion constants, and an
output alias into the source object.
[GX LOD readback signature](https://github.com/encounter/aurora/pull/294/files)
The E1 palette and cache constructors check the palette format, source
address and entry count, the TLUT TMEM region word, and the ordered even
and odd cache writes. The cache fixture covers the uncached odd bank, a
modified store, and a poll between writes that resumes in guest code.
An authored guest emitter submits the resulting palette descriptor words
as BP commands `0x64` and `0x65` and checks the FIFO bytes.
[libogc palette object packing](https://github.com/devkitPro/libogc/blob/e1705d1d6242286048dd59f5aa8abcbbce6fee29/libogc/gx.c#L3211-L3220)
The two region callback setters load the E1 GX state through SDA2, write
only the selected callback word and return its previous value. The
PowerPC fixture invokes both installed callbacks and checks a null
exchange near the slice deadline and a modified store using guest code.
[libogc callback exchange](https://github.com/devkitPro/libogc/blob/e1705d1d6242286048dd59f5aa8abcbbce6fee29/libogc/gx.c#L3483-L3506)
An isolated map entry `0x801c7550 gx-load-tlut-tail` can account for the
descriptor stores after the second texture-state flush. Callback dispatch,
both flush calls and all four BP writes use the normal guest path. The
loaded PPC must match the callback and flush structure, ordered descriptor
stores and a safe integer epilogue at the live return boundary.
The fixture verifies the callback's palette ID and nondefault region,
the original FIFO bytes crossing a gather burst and the resulting CI4
texture. Aliased descriptors, changed stores, reads of a staged write and
insufficient slice budget use PPC.
An isolated `0x801c7350 gx-load-texobj-preloaded-tail` entry checks the
common state tail of the direct and indexed texture paths. The wrapper and
palette callbacks execute in PPC, as do the six or seven BP writes. The
tail publishes the selected map's current image and mode words, sets the
related dirty bit and acknowledges the upload. The authored fixture
compares both packet sequences, direct and indexed texels, and the final
state. A palette callback changes an object word after its FIFO write to
check that publication reads the live object at the join. Changed stores,
aliased state and object RAM, and an imminent slice poll stay in PPC.
[GX texture state publication](https://github.com/devkitPro/libogc/blob/e1705d1d6242286048dd59f5aa8abcbbce6fee29/libogc/gx.c#L3222-L3264)
The isolated entry `0x801c6d90 gx-init-texobj-tile-tail` checks the loaded
constructor's common integer tile tail. The original code zeroes the object
and sets the image, mip LOD and format-specific fields. The checked tail
sets the validity bit and the padded tile count, then enters the original
register restore helper. C14X2's private load-class handling stays in PPC.
The companion `0x801c6fa0 gx-init-texobj-ci-tail` keeps the original base
call and ninth-argument read. It publishes the TLUT word and clears the
direct-color flag while preserving the remaining descriptor bytes.
The fixture checks full descriptors with direct, mipmapped, compressed and
indexed input, and compares changed stores, stack aliasing and the early
poll path with PPC.
[Wii SDK constructor and indexed wrapper](https://github.com/doldecomp/mkw/blob/8b9b5ee653da28663e498039e52f5d19f929a011/lib/rvl/gx/gxTexture.c#L180-L350)
`gx-set-alpha-compare` submits the two compare functions, references, and
combine operation to BP `0xF3`. `gx-set-z-texture` follows the guest format
branches and checks the `0xF4` bias packet, then the `0xF5` format and
operation packet. Each clears the GX marker after the FIFO writes. The PPC
fixture compares the masked arguments, format selection, wrapped FIFO bytes,
and CPU state. A body that acknowledges before the packet stays in PPC.
The four TEV color and alpha setters update the cache for stages 0 through
15. They verify the original arithmetic or comparison operation path, BP
packet, cached word write, and marker clear. The PPC fixture checks both
ends of the stage range, raw argument masking, signed operation selection,
the preserved alpha swap bits, and fallback when cache and FIFO writes are
reordered.
Regular and signed ten-bit TEV colors verify the R/A BP packet and all
three B/G writes. Constant colors check one packet for each pair with the
constant selector set. The PowerPC fixture checks wrapped FIFO bytes, signed
field bits, and guest fallback for a reordered marker write.
The konst selectors preserve the other five-bit fields in each paired
stage word. Swap mode preserves the rest of the stage alpha word, and
the swap table publishes its first word before updating and emitting the
second. The PowerPC fixture compares both stage parities, the end stages,
shared words, and fallback for reordered table writes.
`gx-set-tev-order` covers the documented E1 stages 0 through 3 with
channel-table inputs 0 through 3 and the null channel. It verifies the
raw texture-map cache, coordinate-enable bits, paired BP word and marker,
and the final dirty write. The PowerPC fixture checks disabled and null
textures, raw selector masking, and a reordered dirty-write fallback.
`gx-set-ind-tex-coord-scale` verifies the selected packed scale word and
its BP command. `gx-set-ind-tex-order` checks null operand substitution,
the selected stage field, and dirty bits before clearing the marker.
Out-of-range selectors follow the original default paths. The PowerPC
fixture checks all four slots and both defaults across wrapped gathers.
`gx-set-tev-indirect` verifies the packed indirect command from its
registers and two EABI stack slots. The fixture enters the same packer
through the original PowerPC `GXSetTevDirect` wrapper, comparing stack
linkage, exact BP bytes, and marker writes. An out-of-range stage and a
changed write order follow the guest path.
`gx-set-fog-range-adj` verifies the five optional coefficient packets
and the final center and enable word before clearing the GX marker.
The PowerPC fixture verifies the disabled path with an unmapped table,
halfword-aligned coefficient reads, raw nonzero flag handling, and wrapped
FIFO order.
`gx-set-line-width` and `gx-set-point-size` update their respective size
and texture offset fields in the shared BP `0x22` word, including when the
guest reloads the cache before sending it. `gx-enable-tex-offsets` updates
the line and point flags in a selected texture-coordinate word. The PPC
fixture preserves the field-mode bit and other cache fields, checks wrapped
FIFO bytes, and follows the original guest path for an invalid coordinate.
The texture-generator count, cull mode, channel count, indirect-stage count
and TEV-stage count setters verify the general-mode cache write followed by
its dirty-flag write. The fixture compares the exact flags and masked fields,
checks that the FIFO stays pending until a guest consumer publishes the
cached word, and keeps reordered bodies in PPC.
`gx-set-chan-amb-color` and `gx-set-chan-mat-color` check the dirty flag
write before the cached RGBA update. The PPC fixture checks the RGB-only,
alpha-only, and full-color selectors for both channels. It also checks
guest fallback for an unknown selector, a physically aliased source, or a
setter with reordered writes.
`gx-set-chan-ctrl` checks light-mask, diffuse and attenuation fields
before writing the selected control word and dirty flag. Combined color and
alpha selectors check the second control word and the second dirty write
in guest order. The PowerPC fixture verifies masked inputs, both combined
selectors, and fallback when the first writes are reordered.
`gx-load-light-imm` selects the XF light slot from the highest set bit,
checks the three reserved words, packed color, and twelve coefficients,
then writes the GX light marker. The FIFO fixture compares wrapped packets
and checks guest fallback for a quantized store or mirrored marker alias.
The light-object initializers populate attenuation, position, direction,
and packed color through the original ordered stores. The synthetic
PowerPC fixture checks truncating `stfs` conversion, signed zero after
direction negation, untouched fields, and the XF packet from the finished
object. A reordered attenuation body follows the guest path.
`gx-init-light-dist-attn` follows the range checks using the live SDA
constants and verifies the three distance coefficients before publishing
them. The PowerPC fixture compares all three modes, inactive range and mode
inputs, a changed scale constant, and reordered-store fallback.
`gx-pos-matrix` at `0x801c9940` submits all twelve matrix words as an XF load.
`gx-normal-matrix` at `0x801c99c0` submits the nine rotation words from the
same 3x4 source layout. Both routes verify the guest instruction sequence
and submit the original byte and word order through the hardware gather pipe.
The System fixture compares FIFO wrap, pending bursts, linked XF state and
unlinked display-list bytes. Quantized stores, observed instructions and a
hardware poll inside the upload leave the call in PPC.
`gx-texture-matrix` at `0x801c9a80` supports the SDK's 3x4 and 2x4 forms
and the regular and post-transform XF address ranges. The accounted
verifier follows the original forward branches, checks the packet before
submission, and uses the instruction count of the path taken to check the
hardware poll boundary. The fixture compares full FIFO bytes and decoded
XF state for both shapes in both ranges, including an early return.
The cross product takes two vectors in r3 and r4 and writes r5. The
matched leaf computes both lanes of f0–f10 and stages the two stores after
reading all input lanes. The comparison checks fused operations, signed
zero, overlapping RAM aliases, and the complete CPU state.
The matched add, subtract and scale leaves stage the X/Y store before the
Z load. When that store overlaps a source Z through a RAM alias, the native
path uses the newly stored value, matching the paired PowerPC instruction
order and final scratch registers.
`vec-normalize` at `0x801c1470` and `vec-magnitude` at `0x801c14c0`
use the SDK's rounded paired sum and one fused Newton–Raphson correction
with the interpreter's reciprocal square-root approximation. Normalization
writes three words to r4, and magnitude returns the vector length in f1.
Magnitude takes the original zero branch. The System fixture compares the exact vector and
scalar bits, CPU state and cycles. It also covers overlapping RAM,
quantized storage and changed constants.
The matched native paths derive the scratch FPRs from the instruction words.
The fixture exercises two register assignments, aliased normalization output,
and the shorter magnitude return through the original zero comparison and branch.
The dot product and squared distance take two vectors in r3 and r4 and
return a scalar in f1. The accounted path validates its single-precision
bits and preserves the guest's paired lane, other registers, and cycles.
When either instruction sequence matches, the host computes the paired
scratch registers f2–f5 and runs the original paired sum and return. The
squared-distance path rounds each subtraction before the products.
Nonfinite operands or intermediate results use the existing path.
`vec-half-angle` at E1 `0x801c1570` negates and normalizes its inputs,
adds the unit vectors and compares their squared length against the live
SDA2 cutoff. It normalizes the sum only above that cutoff. An explicit SDK
map bounds the comparison to the wrapper and its three vector callees,
checks the destination even on the caller's stack, and preserves the guest
stack, CPU and cycles. The authored PPC fixture checks opposite vectors,
the changed cutoff, mirrored input/output and a caller-local result.
[OGWS vector implementation](https://github.com/doldecomp/ogws/blob/e5a4d369011062fe243aa63f6c2e2853854c395d/src/revolution/MTX/vec.c#L193-L214)

The forward and reverse byte searches return the matching address in the
caller's RAM alias. They use accounted or lockstep mode. A nonempty range
outside a single RAM bank falls back to PPC, as do accounted calls with a
trace point inside the routine or at its return.
For the matched E1 instruction sequence, accounted mode searches the
guest RAM slice within the remaining hardware-poll budget. It accounts
for the skipped instructions and runs the original compare or countdown
and return tail to preserve condition flags. Other eligible layouts use
the shadow comparison. An observed device access runs on live PPC.
The string searches stop at the NUL terminator and can return its address.
The opt-in E1 `strncmp` at `0x802e1bd0` returns the first unsigned byte
difference or zero at the shared terminator or bound. Zero length reads
neither address. The accounted fixture compares register and condition
state, RAM, and cycles through both returns and at a RAM bank boundary.
The bounded copy writes the requested width, zero-padding after a source
terminator. Its two accessed RAM spans must be physically disjoint across
all mirrors. The append routines write the new terminator at the end of
the append, reading no source bytes when the bound is zero. The bytes
read from the source must be physically disjoint from the write span.
These entries use accounted or lockstep mode.

Alarm creation and thread queue initialization take the aligned record in
r3. The hooks check the current guest initializer before zeroing the first
two words. They use accounted or lockstep mode and leave PPC in control of
scheduling.

`condition-init` covers the E1 `OSInitCond` branch at `0x801b3140`
to the two-word queue clear at `0x801b4b20`. It checks the live branch
and target instructions and accounts for both in their original order.
An earlier branch poll, an independently mapped or watched target,
or changed instructions retain the guest branch. The offline fixture
checks that a decrementer interrupt at the branch and a RAM watch on
target entry both see the queue's two words before they are cleared.
Bundled maps omit this operation pending seeded E1 evidence.

An isolated `thread-wake` mapping at E1 `0x801b5d80` verifies the bounded
`OSWakeupThread` queue splice up to the original scheduler branch. The
System fixture checks FIFO wake order within a priority, a suspended
waiter and entry into the guest scheduler. Keep the nested interrupt
helper on the guest path when measuring this mapping.

The isolated [E1 scheduler map](../scripts/phase3-sdk-e1-scheduler.txt)
also maps `condition-signal` at `0x801b3230`. It verifies the exact
`OSSignalCond` branch into `OSWakeupThread`, then uses the checked wake
path up to its original guest scheduler call. The synthetic caller
publishes work and passes its condition queue at task offset `0x6c`.
A decrementer can arrive between the signal branch and the wakeup
entry. Changed thunks, watched or separately mapped wakeup entries,
malformed queues and earlier polls continue in PPC.

The scheduler map covers the mutex-release prefix of `OSWaitCond`
with `condition-wait-release` at `0x801b3150`. For an owned mutex and an
empty condition queue, it checks the saved recursion load, the ordered
unlink and owner clear, and any verified inherited-priority correction.
It retires the original call to `OSDisableScheduler`. PPC holds the
scheduler, wakes mutex waiters, sleeps on the condition, reacquires the
mutex and restores recursion. The synthetic worker and producer exercise
the sleep and wakeup through guest code. The fixture checks the released
mutex at entry to the scheduler hold and interrupt delivery before release.

The scheduler map also selects `thread-sleep` at E1 `0x801b5c90`.
For an unsuspended running thread and a reciprocal priority-ordered wait
queue, the hook verifies the waiting state, queue pointer, insertion
links and reschedule hint up to the original guest selection call. Equal
priorities retain FIFO order. Invalid or observed paths and earlier polls
use PPC. The synthetic System fixture checks empty, head, middle and
tail insertion, an interrupt before publication, and a producer wakeup
that resumes the sleeping thread through guest code.

The scheduler map selects `thread-yield` at E1 `0x801b50f0`. It checks
the stack writes and interrupt mask, then retires the original
`SelectThread(1)` call. PPC selects and restores the next context or
returns if the scheduler is held. The synthetic System fixture proves
the forced equal-priority handoff through the guest context restore,
and the original interrupt state on return. Changed arguments to the
selector, observed instructions and earlier polls use PPC.

`thread-select-forced` is available in explicit SDK maps at E1
`0x801b4ea0`. It checks the unlocked scheduler, the raw current-context
and current-thread identity, and the incumbent's RUNNING state with
interrupts masked. It verifies ordered READY publication and FIFO append
to the incumbent's nonempty priority queue, then retires the original
`OSSaveContext` call. Guest PowerPC saves the incumbent, selects the next
thread, calls the switch callback and restores the peer. The offline
System fixture checks the equal-priority handoff and the fallback at a
held scheduler, mismatched context pointer, reordered write, watched
instruction or early decrementer poll. Seeded E1 eligibility remains
to be measured.

`thread-create` covers the checked E1 `OSCreateThread` prefix at
`0x801b5130`. It verifies the suspended READY record, ordered priority
and queue stores, and two zero words on the new aligned stack. It retires
the original call to `OSInitContext` with the three raw guest arguments.
PowerPC finishes the context and active-list publication. The offline
fixture observes the record at the initializer's entry and starts the
child through `rfi` to check its argument and stack. Invalid priority,
reordered stores, a watch inside the prefix, and a decrementer at the
handoff use PPC. The operation requires an explicit SDK map.

`thread-cancel` selects the guarded E1 `OSCancelThread` branches at
`0x801b5490` from the live target state, detached bit and signed suspend
count. It uses the same current-thread, queue, active-list, alarm and
instruction checks as the branch-specific operations below. The unified
operation also handles a suspended WAITING target on a checked mutex
queue. The guest skips owner reprioritization in this case and preserves
the mutex owner, recursion count and thread's mutex pointer.
The synthetic comparison uses one map entry and one loaded PowerPC body
for ten forms of cancellation, including a real guest context handoff.

The same entry handles unsuspended mutex waiters with either detach
state when the owner is the current RUNNING thread, belongs to a
checked READY queue, or is unsuspended and waits on a separate checked
mutex held by the current thread. It verifies reciprocal queue and
owned-mutex links, the priority helper's ordered reads, and the raw
TCBs shared with a detached target's active list. A READY owner with a
changed priority also requires a consistent destination queue and bitmap.

The original `SetEffectivePriority` call receives the raw owner and
computed priority. PowerPC reorders a WAITING owner behind equal
priorities and propagates the change through the raw returned owner.
PowerPC also handles READY queue updates, target cleanup and context
selection. When priority stays the same, the verified detached path can
publish the active-list unlink and DEAD state before guest cleanup. The
offline comparisons exercise both attach states, FIFO order, guest
`rfi` after demotion, and masked polls before the handoff and between
the guest priority updates. Ambiguous links or queue bits, altered call
operands, observed nested helpers, and earlier polls use PPC. The
operation requires an explicit SDK map.

On a nonempty internal alarm queue, the unified route checks the entire
reciprocal list and follows the original nested walk. A matching raw
owner and internal tag hand off at the first original `OSCancelAlarm`
call. PowerPC removes the matched alarms, rearms the decrementer when
needed, and finishes thread cleanup and selection. A no-match walk
returns to the checked thread path. The offline fixture checks two
matching alarms, the surviving callback, and fallback for a malformed
tail, modified owner load, or masked poll. The branch-specific entries
still require an empty internal alarm queue.

For a cancellation replay, use a dedicated map with the outer
`thread-cancel` entry. Its verifier follows the original interrupt,
internal alarm and context-clear calls. Mapping any of those nested
entries separately causes the outer call to fall through to PPC.
Capture the live cancellation forms separately because the sweep records
SDK coverage by address across all forms at this entry.

`thread-cancel-suspended` covers E1 `OSCancelThread` at `0x801b5490`
for a suspended, joinable READY thread and an empty internal alarm list.
It checks the masked alarm walk, context clear and MORIBUND publication,
then retires the original call to guest mutex cleanup. The offline fixture
checks FPU ownership, the preserved return word and the guest joiner wake.
A nonempty alarm list, changed store, watched PC or earlier poll uses PPC.
The operation requires an explicit SDK map.

`thread-cancel-ready` covers the linked, unsuspended READY branch of
`OSCancelThread` with an empty internal alarm list. It validates the
original call to `UnsetRun` and its ordered queue and bitmap stores
before reusing the context-clear and guest cleanup handoff. The offline
fixture checks sole and middle removals, an unrelated ready bit, and a
masked poll at the unlink call with the original links still visible.
A watched helper, reordered stores, or other unlink shapes use PPC.
The operation requires an explicit SDK map.

`thread-cancel-waiting` covers a joinable `OSCancelThread` target on a
reciprocal nonmutex wait queue with an empty internal alarm list. It
checks the ordered writes to the queue or neighboring links, then clears
the target's queue pointer and verifies the context-clear and cleanup
handoff. Mutex waiters, missing queue membership, changed instructions
and earlier polls use PPC. The offline fixture checks mirrored links,
sole and middle removal, a suspended waiter, and a masked decrementer
poll before the first unlink store. The operation requires an explicit
SDK map.

`thread-cancel-running` covers `OSCancelThread` for the current,
joinable RUNNING thread with no suspend count, queue, or internal alarms.
The current-thread word must match the raw argument. It verifies the
reschedule hint write at `r13 - 0x4f7c` before context clear and hands off
at the original guest mutex cleanup call. PowerPC handles joiner wake and
selection. The synthetic comparison observes the hint at cleanup and
executes a guest `rfi` to the awakened joiner's stack and code. A mismatched
current thread, changed or watched store, or earlier poll uses PPC.
The operation requires an explicit SDK map.

`thread-cancel-running-detached` covers detached self-cancellation on the
same entry. The current thread must be RUNNING and unsuspended, with no
queue or internal alarm and an empty join queue. After verifying the
reschedule hint and context clear, it checks the reciprocal active list and
the ordered successor, tail, predecessor, head, and state-0 writes. It
preserves the return value and retires the original guest cleanup call.
The synthetic comparison checks a sole node and a mirrored middle node,
including a guest `rfi` to the surviving peer and a masked decrementer poll
between reciprocal stores. Malformed links, changed stores and earlier
polls use PPC. The operation requires an explicit SDK map.

`thread-cancel-queued-detached` handles a detached target other than the
current thread. It verifies the original `UnsetRun` call for an
unsuspended READY target or the inline nonmutex WAITING unlink. A READY
target with a positive suspend count and zero queue pointer bypasses
`UnsetRun` and preserves the run queues and bitmap. All three paths
verify context clear, active-list removal and state 0 before retiring the
original guest cleanup call. The join queue and internal alarm list must
be empty. The scheduler and active lists can share TCBs referenced by the
same raw address. The synthetic comparisons preserve mirrored link words
and the return-value field, check the run bitmap, and observe masked
decrementer polls before queue mutation or after the suspended bypass,
and again before active-list mutation. Malformed links, mutex waiters,
inconsistent aliases, reordered stores and watched instructions use PPC.
The operation requires an explicit SDK map.

The scheduler map selects `thread-join` at E1 `0x801b5670`. For an
attached live target with an empty join queue, it verifies the masked
thread metadata reads and retires the original call to `OSSleepThread`.
System dispatches sleep separately. Guest code resumes the waiting
join and checks the active list, collects the exit value and unlinks the
finished thread. The synthetic fixture checks independent join and sleep
credits, a detached target, an interrupt before masking and a watched
sleep instruction after the handoff.

For a finished joinable target, the same entry verifies the optional
return-value copy, ordered active-list unlink and state 0 publication.
It checks the interrupt restore and return value of 1. The synthetic
fixture covers a live caller in the active list, a null output, aliased
output fallback, and a masked poll after copying the value and before
unlinking the target.

The scheduler map selects `thread-exit` at E1 `0x801b53a0` for a running
thread. It verifies the masked current-thread read and `OSClearContext`.
An attached exit publishes state 8 and the exit value. A detached exit
validates the reciprocal active list, checks its ordered unlink and
publishes state 0 while preserving the return-value field. Both paths
retire the guest call to `__OSUnlockAllMutex`. The guest releases mutexes,
wakes the join queue and selects the next thread. The synthetic comparison
covers the original joiner frame and sole, head, middle and tail detached
exits. It checks an observed context-clear instruction, malformed active
links and a masked poll partway through the detached unlink.

The scheduler map also selects `thread-detach` at E1 `0x801b57c0`.
It checks the masked attribute update. For a finished target with an
empty join queue, it also verifies the ordered active-list unlink and
state 0 write. It retires the original call to `OSWakeupThread` for guest
wakeup, scheduling and interrupt restore. The synthetic System comparison
checks a live joiner handoff, sole and middle finished targets, a malformed
backlink, and a masked poll after the attribute update before unlinking.
Inconsistent queues or links, unverified instructions, observers and
earlier polls use PPC.

The scheduler map selects `thread-suspend` at E1 `0x801b5b00`. A first
self-suspend checks the current TCB, verifies the masked suspend count,
reschedule hint and ready-state writes, and retires the original
scheduler call. A first hold on an eligible ready thread verifies
the masked count increment and original run-queue removal. It preserves
the target state, clears that priority bit only if the queue empties,
and takes the original scheduler call if a hint was pending. A first hold
on an eligible non-mutex waiter verifies its unlink, priority-32 update
and append to the same wait queue, then applies the same hint policy.
An additional hold checks the masked count increment and previous-count
return through the original interrupt restore. It leaves the thread
state, queues and reschedule hint unchanged. The System comparisons
cover a peer context resuming the boot caller, mirrored queued targets,
guest observation of the repaired ready queue, and masked decrementer
polls during queue mutation. Owned or awaited mutexes on the waiting
path, unsupported counts or links, physical helper overlap, observed
paths and earlier polls use PPC.

An isolated `thread-resume` mapping at E1 `0x801b5860` checks nested
suspend-count decrements and the final readmission of an eligible ready
thread. For a live thread already at zero, it preserves the two masked
stores that write -1 and clamp back to zero. It returns the prior count
without consuming a pending reschedule hint. The System fixture checks
both write generations and a decrementer poll that observes -1 before
PowerPC completes the clamp. The mapping can also release the last hold
on a priority-32 waiter at the tail of a reciprocal non-mutex queue if
the target owns no mutexes. It
verifies the masked unlink, effective-priority calculation, and
reinsertion behind peers of equal priority. It takes the original PPC
scheduler call if a hint was pending. The System comparisons check a
real `OSLoadContext` restore, the prior-count return with the scheduler
locked, and a guest suspend, resume and wake sequence that consumes the
reordered wait queue. Inconsistent links, altered priority calculation
and earlier polls use PPC.

An isolated `thread-priority` mapping at E1 `0x801b4ca0` checks the
ready-thread branch of `SetEffectivePriority`. It verifies the source
unlink and destination FIFO append. The public guest wrapper still
handles inheritance and calls the scheduler.
For an unsuspended waiter on a validated mutex queue, the same mapping
accepts a different priority from 0 through 31. It checks the ordered
unlink, priority store and reinsertion behind equal-priority waiters.
It verifies the raw mutex-owner return so guest PowerPC can follow the
inheritance chain. The offline comparisons cover promotion, a sole
waiter, middle and tail demotions, and an accounted demotion called by
`thread-cancel`. Equal or out-of-range priorities, watched instructions,
altered owner loads, and a masked poll inside the relink use PPC. The
bundled profiles omit this entry pending live E1 verification.

`scheduler-disable` at E1 `0x801b4b70` increments the live hold word at
`r13 - 0x4f80`. `scheduler-enable` at `0x801b4bb0` decrements it. Both
return the prior 32-bit word in r3 and preserve its wrapping arithmetic.
They verify the original interrupt mask and restore helpers. Any pending
reschedule stays with the guest scheduler. Watched helper instructions,
inconsistent code and earlier hardware polls execute in PPC. The System
fixture checks nested holds through a guest dispatch gate and a poll
during interrupt restoration.

`mutex-init` at E1 `0x801b2e20` verifies the nested queue initializer,
then clears the owner and count words at offsets 8 and 12 in that order.
The original queue-head and queue-tail stores precede these writes.
The two owned-list links at offsets 16 and 20 retain their bytes.
Watched helper instructions, altered stores and hardware polls stay in
PPC. The System fixture initializes dirty RAM before try-lock, lock and
unlock.
`mutex-lock` at E1 `0x801b2e60` acquires an unowned mutex or increments its
recursive count for the running thread. It validates the guest owner's list
and preserves its raw links when the caller uses a RAM mirror.
For a mutex owned by a ready thread with an empty wait queue, it checks
the masked owner read, publication of the waiter's mutex pointer, and
the priority read before handing off at the original `__OSPromoteThread`
call. Guest code updates the owner's priority, blocks and wakes the waiter,
then retries acquisition and restores the interrupt mask. The synthetic
caller checks promotion, admission, and acquisition after the original
waiter stack resumes. Altered call targets or raw arguments, unsupported
queues and an earlier decrementer poll use PPC.
`mutex-try-lock` at `0x801b3080` accounts the nonblocking SDK call. It
returns 1 on free or recursive acquisition and 0 for a mutex held by
another validated thread. The busy path preserves the mutex and wait
queue. The hook verifies the PowerPC result and restores the caller's
interrupt level before committing.
`mutex-unlock` at `0x801b2f40` handles recursive decrements on an empty wait
queue and final release with up to 32 validated waiters. Final release
checks the ordered, reciprocal wait queue and each blocked thread's mutex
pointer. It unlinks the mutex and checks the original effective-priority
helper when inheritance must be recomputed. The route hands off at the
original `OSWakeupThread` call. Guest PPC admits waiters, handles any
reschedule, and restores the interrupt mask. The mutex hooks verify the
PowerPC interrupt and current-thread helpers. Use an isolated map so the
nested helpers can run as part of the verified route. Inconsistent records,
watched helper instructions and earlier hardware polls stay in PPC. The
synthetic System fixtures check mirrored links, restored priority,
FIFO ready admission, and the guest scheduler handoff.

`mutex-unlock-all` is available in explicit SDK maps at E1 `0x801b3010`
for the first owned mutex of an exiting thread with interrupts already
masked. The hook checks the reciprocal list and first mutex's wait queue.
It verifies the ordered unlink, recursion and owner clears, and the raw
mutex argument to `OSWakeupThread` before retiring that call. The guest
wakes waiters and releases any later mutexes through the original loop.
Empty or malformed lists, a changed wake argument or store order, and
earlier hardware polls use PPC. A synthetic exit caller checks the sole
mutex and two-mutex paths, ready admission, mirrored links, and a pending
decrementer held until the caller enables interrupts. Live eligibility of
the wake argument remains a seeded E1 check.

Accounted alarm cancellation handles inactive alarms and can unlink middle,
tail, sole and head entries. It checks the original store order and interrupt
helpers before applying the live splice. Head removal can rearm the successor
after verifying the clock sample and DEC write. Unrecognized helpers and
calls that reach an earlier hardware poll use PPC. The
[E1 alarm map](../scripts/phase3-sdk-e1-alarm.txt) lets the outer routine
account for its interrupt leaves as part of the call.

`alarm-cancel-internal` recognizes the masked queue walk at `0x801aba90`.
It checks the prefetched next link, the internal tag and the raw owner word.
On a match it hands the original cancellation call to the normal guest
dispatcher. A no-match scan returns through the verified interrupt restore.
The offline System fixture covers mixed tags, multiple matches, a surviving
decrementer callback, and PPC fallback at an earlier poll or a changed load.
Eligibility on the seeded E1 workload remains to be measured.

`alarm-set-user-data` and `alarm-get-user-data` cover E1
`OSSetAlarmUserData` and `OSGetAlarmUserData` at `0x801aba70` and
`0x801aba80`. They verify the exact two-instruction leaves and access
the raw word at alarm `+0x28`. A guest setter and a decrementer callback
exchange the word through different RAM mirrors in the offline fixture.
The fixture also checks a poll at the setter's return, a watched getter,
patched offsets, and the original guest fault outside RAM. Both entries
require explicit SDK mappings.

The isolated E1 map's `alarm-insert` entry checks one-shot and periodic queue
splices under masked interrupts. Equal deadlines retain insertion order. A
new head checks the original clock sample and DEC write. A System fixture
checks head, middle and tail insertion, missed-period alignment and two
consecutive periodic DEC callbacks with the guest's reinsertion path.
For the title replay, verify periodic insertion, reinsertion and callback
order in a scene that exercises all three. The SDK coverage report counts
each mapped address, including calls that take the one-shot branch.

The isolated map's `alarm-set-one-shot` entry checks the public
`OSSetAlarm` wrapper at `0x801ab540`. It verifies the interrupt mask, both
period clears and the absolute deadline from the original clock sample and
relative duration. It retires the original call to `InsertAlarm` with the
verified guest registers. The normal dispatcher then runs the insertion and
the guest wrapper restores interrupts. A synthetic System comparison checks
an actual one-shot DEC callback, a poll with interrupts masked before the
clock call, and tracing at the guest clock entry.

`alarm-set-periodic` checks the E1 `OSSetPeriodicAlarm` wrapper at
`0x801ab5b0`. It verifies the cached OS time conversion, including the
carry between words, and the original period and start stores. It retires
the guest call to `InsertAlarm` with zero deadline words so the insertion
can rephase against its own live clock sample. Synthetic PowerPC verifies
that setup delivers two consecutive callbacks and that an earlier masked
poll sees the period before the start conversion and queue update.
A fresh System restored after the first callback matches the uninterrupted
run's queue links, next callback and post-callback cycle count.

`clock-read-time-base` maps the raw E1 `OSGetTime` leaf at
`0x801b5f80` in an explicit SDK map. It samples the CPU timebase at
the three original instruction cycles, preserving register and read
counter effects through the low-word rollover retry. The offline
fixture checks coherent and rollover reads, an interrupted compare
branch, and PPC fallback for a watched retry or altered operand.
Bundled profile eligibility remains a seeded E1 check.

`clock-get-system-time` covers E1 `__OSGetSystemTime` at `0x801b5fb0`.
It reuses the alarm clock verifier to check interrupt mask and restore,
the raw timebase retry and both cached offset words before returning the
wrapping sum. The offline fixture checks entry EE on and off, carry out of
the low word, and a decrementer delivered after the restoring BLR.
Changed offset reads, watched helpers and earlier hardware polls use PPC.
This operation is available through explicit SDK maps.

Saved-context clearing takes the context pointer in r3. It verifies the current
PPC instruction sequence, clears the mode and state flags, and releases FPU
ownership when the raw guest pointers match. The current-pointer queries read
the respective guest OS slots after verifying the PPC load instructions.
`context-init` takes the context pointer, initial PC and stack pointer in
r3–r5. It verifies the initializer and the actual tail branch to the supported
`OSClearContext` body before writing the saved state.
`context-save` takes the saved context in r3 and checks the live
`OSSaveContext` instructions. It writes the saved register image from the
entry CPU, including the raw LR. Accounted execution preserves the live
PowerPC return state and the original cycle count. Calls that would reach a
hardware poll or whose return is observed by another hook run in PPC.
`context-install-owner` covers the raw FPU-owner match in E1
`OSSetCurrentContext` at `0x801acd40`. It verifies the physical and
raw context publications and sets FP in the saved SRR1 without changing
the live MSR. The authored scheduler fixture executes this install after
the switch callback and then restores the peer with the guest's `rfi`.
Foreign owners, changed operands, watched instructions and calls split by
a hardware poll use PPC. Bundled profile eligibility remains a seeded E1
check.
`context-load` takes the saved context in r3. In accounted mode it restores
verified cooperative contexts through the terminal PowerPC `rfi` and
dispatches the resumed address through the normal interpreter loop. Exception
contexts, restartable sequences and calls crossing hardware deadlines or
watched PCs use the guest routine. A two-task fixture checks both transfers,
including the hook dispatch at the restored PC and a decrementer interrupt
partway through a call that stays in PPC.

The interrupt SDK entries preserve the previous EE bit, the live register
effects and the original instruction count. The dispatcher retains the
return-branch poll, so enabling EE with a pending decrementer can deliver
the interrupt before the next caller instruction. A restore that would
poll at an internal branch stays in PPC.

The isolated [E1 scheduler map](../scripts/phase3-sdk-e1-scheduler.txt)
selects `thread-switch-callback` at `0x801b4820` for
`OSSetSwitchThreadCallback`. It verifies the masked exchange at
`r13 - 0x6150` and preserves the original interrupt restoration.
Passing zero installs the default stub. The setter returns zero if the
previous callback was that stub. The isolated map leaves the nested
interrupt helpers available for verification.
Instrumented paths, separately mapped interrupt helpers, invalid
callback pointers and earlier polls use PPC. The synthetic stream
initializer saves the old pointer, exercises both installed callbacks
from guest code, and observes a decrementer on return from mask restore.

`thread-get-priority` maps E1 `OSGetThreadPriority` at `0x801b5f70`.
It reads the raw base-priority word at offset `0x2d4` through the thread
pointer in r3 and verifies the live load and return instructions.
The dispatcher uses PPC for changed code, unreadable or non-RAM fields,
observed interior or return PCs, and a poll at the return branch. The System fixture forwards the
word into r8 using the documented startup thread-creation calling
sequence.

The opt-in E1 SDK map selects `thread-is-terminated` at `0x801b4b40`.
It returns 1 for a state halfword of 0 or 8 at thread offset `0x2c8`,
and 0 for all other states. Accounted mode verifies the live read-only
PowerPC path and preserves its scratch-register and condition-field
effects and elapsed cycles. Unexpected reads, unsupported instructions,
observed PCs and earlier polls use PPC. The synthetic stream caller exercises the branch
that skips detach and cancel, and delivers a decrementer interrupt
between the query's comparisons and return.

The current-heap selector takes the new handle in r3 and returns the
previous one. It recognizes the current PPC leaf and resolves its
small-data-area word using the live r13 value. The expandable-heap size hook
checks the current PPC leaf and returns the word 12 bytes before the block
pointer in r3.

The isolated [E1 heap map](../scripts/phase3-sdk-e1-heap.txt) selects
`heap-set-alloc-mode` at `0x801d4940` and `heap-set-group-id` at
`0x801d49a0`. The mode setter exchanges bit 0 of the halfword at
`heap + 0x4e`. The group setter exchanges the halfword at
`heap + 0x4c`. Accounted mode verifies the loaded mask, read, write and
restore sequence, then returns the previous setting. The synthetic
System comparison checks both initial interrupt states and decrementer
delivery before masking and after the store. The isolated map lets
accounted execution verify the original interrupt helpers. Observed
helpers execute through normal PPC dispatch.

`heap-free-bytes` maps the E1 expandable-heap query at `0x801d47e0` in
accounted mode. It verifies the live list loop and returns the wrapping
sum of the raw size words at offset 4 in up to 128 free-block headers.
Headers can be sparse or use RAM mirrors. The hook checks that they fit
inside the arena and that the forward and backward links agree.
Locked heaps, inconsistent links, instrumented code and earlier hardware
polls run in PPC.

The opt-in E1 SDK map selects `heap-allocatable-bytes` at `0x801d4860`
for `MEMGetAllocatableSizeForExpHeapEx`. The query takes the absolute
power-of-two alignment from r4 and returns the largest payload remaining
after alignment. It checks up to 128 reciprocal free headers and observes
the loaded PPC flag, head, size and next-link reads before committing only
the original frame stores and register state. Locked heaps, unsupported
alignments or instruction paths, invalid arena spans and earlier polls
use PPC. The System comparison enters through the documented archive
heap wrapper's load and tail branch.

The opt-in E1 SDK map selects `heap-adjust` at `0x801d4aa0`
for `MEMAdjustExpHeap`. When the last free block reaches the arena end,
it unlinks that block, publishes the new end and returns the new end
minus the heap base. Other well-formed unlocked tails return zero.
The hook verifies up to 128 reciprocal, ordered free records, checks
the original metadata stores in order and commits the original PPC
register state, frame writes and timing. Locked heaps, malformed or
unverified paths, observed instructions and earlier polls stay in PPC.
The synthetic archive caller compares the unchanged, fully trimmed,
and partially unlinked states, including interrupt delivery during a trim.

The isolated E1 heap map selects `heap-resize` at `0x801d4510` for
both verified directions of unlocked `MEMResizeForMBlockExpHeap`.
After rounding the request to four bytes, the hook checks used-list
membership, reciprocal free links and the original register-save helper.
Shrink writes the temporary size and retires the original call to
`RecycleRegion_` with the released span on the guest stack. A 4-, 8-,
or 12-byte tail uses the verified call at `0x801d46ac` on an unlocked
heap with a nonzero requested size. The explicit `heap-exp-recycle`
route checks the saved allocation and stack range at that call. An
adjacent right free record makes room for a merged header. With a
gap, the helper returns zero without changing the free list and the
guest restores and returns the original size. The differential fixture
compares all three short tails and stops at the recycler entry on a
decrementer interrupt with the temporary size still visible.
On a zero-fill heap, recycling writes free-list metadata and preserves the
rest of the released payload.
Growth unlinks the adjoining free record. When the remainder can hold a
free-block header, the hook verifies the guest's ordered header and link
writes and returns the aligned request. Otherwise, it returns the size
including the entire free record. With zero-fill enabled, a verified
unpadded growth retires the original call to guest `memset` with the exact
acquired span after the links are updated. The guest then restores its
registers and returns. If the unlocked grow attempt finds no adjoining
free record or finds one too short, the hook verifies the unsuccessful
walk and the second lock-flag read. It returns zero through the original
register restore without writing heap memory. An unchanged rounded size
returns through the same guest restore after reading only the allocation
size. That path accepts a locked heap because it reaches neither lock
helper. Changing requests on locked heaps, unsupported padding or
metadata, and earlier hardware polls use PPC. The synthetic System
comparison grows and shrinks the same allocation, checks failed growth
and unchanged sizes against tracked heap bytes, and observes allocator
state at real decrementer interrupts.

`heap-exp-resize-locked-shrink` selects the E1 `MEMResizeForMBlockExpHeap`
join at the return from the original `OSLockMutex` call. Register it at
`0x801d4510` in an explicit SDK map after loading its code. The hook verifies
the running current thread, raw mutex owner and positive hold count. It
uses the size read after the lock, checks the two stack range words and
the new nonzero block size, and retires the original call at `0x801d46ac`.
The guest acquires the lock, calls the recycler, restores the old size
when recycling refuses, releases the mutex, and returns. The authored
lock changes the old size before returning. The fixture verifies both
right-neighbor coalescing and the original size after refusal, with
decrementer interrupts at the lock return and recycler entry.
Changed calls, observed instructions, inconsistent ownership, and
earlier polls use PPC. Seeded E1 replay still needs to verify the loaded join.

The opt-in `heap-exp-alloc-front` operation maps E1 `0x801d4060` inside
`MEMAllocFromExpHeap`. On an unlocked heap with the allocation mode bit
clear, it checks the ordered free records and chooses the smallest fit
after accounting for alignment. An exact fit ends the scan early, and
a miss returns zero. The route takes aligned requests and power-of-two
alignments from 4 to 128 bytes. It verifies the original frame and
selection reads, then retires the original call to guest `0x801d3e30`
with its five arguments. The guest applies split, group and fill
semantics. The System fixture compares an aligned allocation, an exact
fit and a miss through the original wrapper, including the locked,
malformed, modified-call and earlier-poll fallbacks.

The complementary opt-in `heap-exp-alloc-tail` operation maps E1
`0x801d4140`, reached by the same wrapper with negative alignment.
It starts at the free-list tail and follows previous links in the same
guest address view. It rounds the candidate address down from the
payload end minus the requested size, keeps the nearest tail candidate
on size ties, and passes direction 1 to the original guest carve. The
System fixture checks a left free remainder, an exact fit, a miss and a
decrementer poll before the carve publishes metadata. Alternate link
views and unverified carve arguments use PPC.

`heap-exp-carve-detach` selects the two free-list unlink stores in E1
`AllocUsedBlockFromFreeBlock_` at `0x801d3e30`. The explicit map discovers
the return from the original GPR saver. It checks the original selector
call, the unlocked heap, and the selected free record and its reciprocal
links in one raw address view. It verifies both loaded stores in order
and resumes immediately after the second store. Guest code handles the
split, fill, group field, used-list insertion, and return. The authored
System runs the mapped front selector and covers sole, middle, and
mirrored detaches, with an independent guest free and recycler receipt.
A decrementer interrupt sees the first link changed and the reciprocal
link still intact. Invalid neighbors, changed stores, and observers use
PPC. The exact E1 group-field load address, width, and mask remain
unverified. Those instructions stay within the original guest carve.

`heap-exp-create` selects the E1 `MEMCreateExpHeapEx` publication after the
original call to `MEMiInitHeapHead`. Register the wrapper at `0x801d4380` in
an explicit SDK map after loading its code. PowerPC retains range rejection,
shared-list insertion, locking, and the wrapper return. The accounted join
checks the live descriptor and the exact guest loads and ordered stores.
It clears the group and allocation-mode halfwords, seeds the first `FR`
header at `heap + 0x50`, and sets both free-list endpoints while clearing
the used-list endpoints. The first block's size is the initialized arena
limit minus the byte address after that 16-byte header.
The payload keeps its prior bytes. The authored E1 call path tests
misaligned input, a mirrored minimum-size heap and a rejected short span.
One decrementer interrupt sees the linked descriptor before its free record
is published. A slice limit within the straight-line stores leaves the
decrementer delivery to the next original branch.
Modified instructions, observers, and earlier slice limits use PPC.
Seeded E1 replay still needs to confirm the loaded path.

The isolated E1 heap map also selects `heap-exp-free` at `0x801d4710`.
For an unlocked EXPH allocation, the hook checks the live used and free
lists, verifies both used-list unlink stores and checks the reclaimed
span including its recorded alignment padding. It retires the original
call to `RecycleRegion_` with the live list and stack pointers. Guest
recycling coalesces the neighboring free blocks. The synthetic System
comparison covers head, middle, tail and sole used records, and observes
the detached state before recycling at a decrementer interrupt. Locked
heaps, null blocks, invalid metadata and earlier polls use PPC.

`heap-exp-free-locked` selects the E1 `MEMFreeToExpHeap` join at the
return from the original `OSLockMutex` call. Register it at `0x801d4710`
in an explicit SDK map after loading its code. The hook requires the
lock flag and an exact match between the raw current-thread and mutex
owner words, with a positive hold count. It verifies the loaded reads,
used-list splice and reclaimed range pair, then retires the original
branch to `RecycleRegion_`. PowerPC still acquires the mutex, recycles the
range, unlocks and returns. The authored path checks sole, head, middle,
and tail removals, mirrored descriptors, observers and changed calls. Decrementer
checks land on the lock return with the list intact and on the recycler
entry with the unlink and stack pair visible under the mutex. Invalid
ownership, counts or topology, and earlier polls use PPC. Seeded E1
replay still needs to verify the loaded path.

`heap-exp-recycle` maps the E1 expandable-heap free-region helper
`RecycleRegion_` at `0x801d4210` in accounted mode. The guest free and
shrink wrappers supply the free-list pair in r3 and a pointer to the
reclaimed start and end words in r4. The route checks up to 128 ordered,
reciprocal free records in one arena address view, merges either adjacent
region, and publishes the merged header and links. It checks the loaded
PowerPC path against those planned writes and retains the original stack
writes, register effects and elapsed cycles.

For a locked heap, admission requires the loaded direct call at
`0x801d47a4` in `MEMFreeToExpHeap` or `0x801d46ac` in
`MEMResizeForMBlockExpHeap`, the original caller frame and stack range,
and matching raw current-thread and mutex owner words with a positive
hold count. The verifier protects the full current thread record.
At the shrink call it matches the shortened live block and both range
words against the saved request and the old size carried from the
post-lock load to the rollback store. The same coalescing proof handles
both callers. PowerPC retains rollback, unlock, and the wrapper return.
The differential fixtures cover a mirrored locked shrink, short refusal,
and exact 16-byte insertion with the shrink wrapper in PPC. They also
check the original lock at an interior recycler interrupt and verify
fallback for invalid ownership, a malformed range, or a watched write.
The E1 title gate still needs to exercise the loaded helper.

The isolated E1 heap map selects `heap-frame-restore` at `0x801d4f60`
for the unlocked `MEMFreeByStateToFrmHeap` path. The hook checks up to 128
saved records in the frame heap's RAM arena, including mirrored pointers.
A zero tag selects the newest record. With a nonzero tag, it selects the
first matching record. It checks both lock-flag reads, the mutex call targets
and ordered writes to the front, back and saved-list head. A miss returns zero and
preserves those fields. The synthetic archive-style caller compares head,
tagged and missing restores with PowerPC. It checks locked heaps, malformed
records, altered memory operations and a decrementer poll before publication
through the original routine. The seeded E1 gate still needs to exercise the
loaded operation from the archive and stream callers.

`heap-frame-adjust` supports the unlocked E1 `MEMAdjustFrmHeap` at
`0x801d5020` in an explicit SDK map. It trims the arena end and back to the
current front and returns the front's byte offset from the heap descriptor.
The saved-list head and existing records keep their values. When the raw
arena end and back words differ, it returns zero before moving either edge.
Physical RAM aliases can therefore still take the miss branch. The
synthetic PowerPC comparison checks the caller's returned window size and
sink arguments, the ordered metadata stores and a pending decrementer before
publication. Locked heaps, malformed bounds, modified memory operations and
earlier polls use PPC. The bundled profiles omit this entry pending evidence
of the loaded branch in a seeded run.

`heap-list-init` selects E1 `MEMInitList` at `0x801d55c0` in an explicit SDK
map. The hook checks the loaded six-instruction leaf and a disjoint 12-byte RAM
header. It zeros the head, tail, and 16-bit count, then writes the low 16 bits of
the supplied link offset. The original zero-load and BLR supply scratch and
return state. Changed instructions, watched locations, and earlier polls use
PPC. The synthetic constructor exercises the first root initialization and
mirrored child initialization together with the mapped append. Its guest latch
keeps later constructors from reinitializing a populated root.
Seeded E1 replay still needs to confirm the loaded initializer.

`heap-append-list-object` selects E1 `MEMAppendListObject` at `0x801d55e0` in an
explicit SDK map. It checks the selected list's count, reciprocal links, and
physical separation from the new object. The hook checks link offset four and
admits a resulting list of at most 128 members. It compares loaded PPC against
the new links, the head or previous tail's link, the tail, and the 16-bit count,
then preserves the actual order of the two independent null stores for an empty
list. The original constructor and initializer still select the root or child
list, hold and release the heap mutex, and publish the frame-heap cursors.

The authored constructor path covers empty and nonempty root and child lists,
raw mirrored pointers, both empty-branch null orders, and fallback for a
duplicate object, inconsistent count, patched store, and watched instruction.
A masked decrementer poll before the splice shows the guest mutex held with the
list and frame cursors still untouched. Seeded E1 replay still needs to exercise
the loaded chain.
[SDK list implementation](https://raw.githubusercontent.com/doldecomp/ogws/master/src/revolution/MEM/mem_list.c)

`heap-remove-list-object` selects the shared E1 `MEMRemoveListObject` leaf at
`0x801d5650` in an explicit SDK map. It verifies membership and reciprocal
links for up to 128 RAM objects whose link offset is four. It compares the
loaded PPC's ordered neighbor or endpoint writes, two cleared links, and the
decrement of the 16-bit count. The hook preserves the raw pointer values from
the selected object's links, including RAM mirrors. The guest finalizer still
owns mutex acquisition, root or child list selection, mutex release, and the
subsequent clearing of the heap magic.

The authored PowerPC destroy path covers sole, head, middle, tail, and child
removal. It verifies that a masked decrementer poll before the first splice
leaves the list intact under the guest lock, and that unlock sees the updated
count before the guest clears the heap magic. Malformed topology, altered
stores, watched instructions, and earlier polls use PPC.
Seeded E1 replay still needs to exercise the loaded chain.
[SDK list implementation](https://raw.githubusercontent.com/doldecomp/ogws/master/src/revolution/MEM/mem_list.c)

`heap-frame-init-prefix` selects the FRMH portion of E1 `MEMiInitHeapHead` at
`0x801d39c0` in an explicit SDK map. The hook checks the caller frame and
`_savegpr_27` stores, the heap magic and raw bounds, and the 32-bit option word
containing the low eight bits of the input. It retires the loaded BL with
`(heap + 0x0c, 4)` in the guest argument registers. Normal dispatch takes over
at the original `MEMInitList`, ahead of the guest root latch, mutex calls, and
parent lookup. The authored lifecycle exercises the mapped list initializer and
append downstream. It compares the loaded flags store, verifies caller-frame
contents, and covers mirrored arena/stack overlap, watched register saves, and
a decrementer poll at the original saver BL before the descriptor writes.
Seeded E1 replay still needs to confirm the loaded prefix.

`heap-frame-create` selects the publication after E1 `MEMCreateFrmHeapEx`
calls `MEMiInitHeapHead`. Register the wrapper at `0x801d4b80` in an explicit
SDK map after its code is loaded. PowerPC keeps the range rejection, the shared
list and mutex work, and the wrapper return. The hook verifies the return join
and the initialized raw bounds, then copies the front and back words and
clears the saved-state head in the loaded instruction order. The differential
fixture checks misaligned and mirrored input, the minimum-size heap, rejected
ranges, an incompatible initializer or altered tail, an interior watcher, and
a decrementer poll after list insertion but before any cursor publication.
Seeded E1 verification still needs to exercise the loaded wrapper and helper.
[OGWS frame-heap constructor](https://raw.githubusercontent.com/doldecomp/ogws/master/src/revolution/MEM/mem_frameHeap.c)

`heap-frame-finalize-tail` selects the FRMH invalidation after E1
`MEMiFinalizeHeap` returns from the original mutex unlock. Register the
finalizer at `0x801d3b80` in an explicit SDK map after its code is loaded.
The hook checks the loaded list-removal and unlock calls, saved heap
register and frame, and the zero-load and magic store before the guest
`_restgpr_27` handoff. The guest still chooses the list, calls the removal
routine, releases the heap mutex, restores the frame, and returns the raw
pointer through `MEMDestroyFrmHeap`. The authored path includes mirrored root and child
records and a decrementer interrupt at the unlock's original BLR, with
the removed links cleared and the FRMH magic still live. The resumed join
clears that word. Changed instructions, observations, and earlier polls
use PPC. Seeded E1 verification still needs to exercise the loaded chain.

`heap-frame-alloc` supports E1 `MEMAllocFromFrmHeapEx` at `0x801d4c40`
in an explicit SDK map for unlocked frame heaps with zero fill disabled.
Positive alignment selects the front and negative alignment selects the
back. The route checks power-of-two alignment from 4 to 128 bytes, rounds
the request to four bytes, and keeps zero-size requests as four bytes. A
successful allocation updates its selected cursor and leaves the payload
for the guest caller. An exhausted span returns zero with the cursors
unchanged. The synthetic archive caller exercises a `0x14`-byte allocation
with alignment 4 and writes the returned node. It also checks a mirrored
arena, reverse exact fit and misses, locked and zero-fill fallbacks, a
modified cursor store and a decrementer poll before publication. The
bundled profiles omit the entry pending evidence from the loaded guest
routine.

`heap-frame-free` selects unlocked E1 `MEMFreeToFrmHeap` at `0x801d4d60` in an
explicit SDK map. Bit 0 resets the front and clears the saved-state head.
Bit 1 resets the back and updates the saved back pointer of each retained
record. When both bits are set, the front reset clears the list before the
tail pass. Other mask bits have no effect. The hook checks the original
lock branches and the loaded PPC's ordered reads and stores, including the
raw RAM mirror words.

The authored PPC comparison covers front, tail, both, and zero masks,
an empty or retained list, and rollback after a tail reset. A locked heap,
malformed retained records, changed stores, a watched instruction or an
earlier decrementer poll leave execution with PPC. Seeded E1 verification
still needs to confirm the loaded routine and caller coverage.

`heap-frame-allocatable-bytes` selects E1 `MEMGetAllocatableSizeForFrmHeapEx`
at `0x801d4e00` in an explicit SDK map. It uses the magnitude of a signed
power-of-two alignment to round the raw front word up, then returns the raw
back word minus that position, clamped at zero. Physical RAM checks admit
valid mirrored cursors without changing the arithmetic on their raw words.
The hook verifies the original interrupt-disable helper, the masked loads of
front and back, and the original interrupt-restore helper with its saved
token. Heap options have no effect on the query, and only the guest caller's
stack is written. The synthetic comparison covers aliases, alignment and an
exhausted window, and checks that a pending decrementer is delivered after
the original restore when a poll splits the call. Unsupported alignments,
changed or watched code, unexpected metadata and earlier polls use PPC.
Seeded E1 verification still needs to confirm the loaded routine.

`heap-frame-record` selects unlocked E1 `MEMRecordStateForFrmHeap` at
`0x801d4e80` with fill disabled. The record begins at the four-byte-aligned
front, the new front is 16 bytes later, and the saved front preserves
the original raw pointer before alignment. The reference implementation
and distinct registers in the local E1 excerpts corroborate this layout.
[OGWS frame-heap implementation](https://github.com/doldecomp/ogws/blob/master/src/revolution/MEM/mem_frameHeap.c#L172-L199)

The hook checks the loaded PPC save helper, ordered writes to the front,
record and list head, and the return value before the original restore
handoff.
The offline comparison checks exact fit, an exhausted arena, raw mirror
and padding bytes, a following 0x14-byte guest allocation, a guest
rollback, and fallback for changed code, watched instructions and a
decrementer poll. The operation requires an explicit SDK map pending
loaded E1 replay verification.

`unit-heap-create` selects the free-chain publication in E1
`MEMCreateUnitHeapEx` at `0x801d5180` after the original call to
`MEMiInitHeapHead`. Register it through an explicit SDK map after loading
its code. PowerPC validates the caller's bounds, initializes and links the
heap, and returns the raw descriptor. The hook checks the live `UNTH`
header, the loaded stride register, and up to 128 complete aligned
blocks. It verifies the ordered head, stride, and next-link stores through
the final null link. The authored PowerPC fixture covers one block and a
mirrored nine-block heap that takes the eight-link group. A guest allocation
and free recover the same chain. Decrementer interrupts observe the
initializer return before any chain store and the group boundary before
the final null link. Invalid spans, changed stores, observers, and earlier
polls use PPC. Seeded E1 replay still needs to verify the loaded path.

`unit-heap-free` maps E1 `MEMFreeToUnitHeap` at `0x801d53b0`. It takes
the heap and block in r3 and r4. The hook verifies the original stack and
free-list writes. Calls that use the heap mutex, have watched instructions
or returns, or hit an earlier hardware poll run in PPC.

`unit-heap-alloc` maps E1 `MEMAllocFromUnitHeap` at `0x801d5310` in
accounted mode. It takes the heap in r3, verifies a RAM free list of up to
1,024 chunks, and returns the original head address or zero for an empty
heap. If the zero-fill flag is set, the hook commits the pop and continues
at the original guest `memset` call. Locked heaps, invalid links, unsupported
instructions and earlier hardware polls use PPC. The opt-in E1 map
selects both allocation and free. The System fixture runs their archive
callers, including the allocator's signed alignment and unsigned size
checks. It compares the watched free stores and checks the heap and
chunk at a decrementer interrupt during the original zero fill.

The opt-in E1 SDK map selects `unit-heap-free-count` at `0x801d5420`
for `MEMCountFreeBlockForUnitHeap`. The adapter counts up to 1,024
distinct physical unit blocks, including links through RAM mirrors.
It verifies the loaded PowerPC read of the flags and head, every
next-pointer read and the returned count. Only the original frame stores,
register state and elapsed cycles are committed. Locked heaps, malformed
or cyclic lists, observed instructions and earlier polls stay in PPC.
The synthetic comparison uses the archive unit heap's load and tail
branch and observes the count at a decrementer interrupt during the walk.

Message initialization takes the descriptor, ring pointer and positive
capacity in r3–r5. The ring and descriptor must be aligned and disjoint.
`message-send` and `message-receive` take the queue, word or output
pointer, and nonblocking flags in r3 through r5. These mappings use
accounted or lockstep mode. Calls that may schedule a guest task or reach
a hardware slice boundary continue on the guest path.

`message-receive-wake` maps E1 `OSReceiveMessage` at `0x801b24c0` in
accounted mode. It verifies a populated nonblocking ring read with a
consistent queue of blocked senders. It checks the optional output store
and ring counter updates before handing off at the original
`OSWakeupThread` call. Guest PPC admits senders, schedules any runnable
thread and restores interrupts. Malformed queues, empty or blocking
calls, and earlier hardware polls use PPC. The System fixture covers
ring wrap, FIFO scheduling, and a discard with only suspended senders.

`message-send-wake` maps E1 `OSSendMessage` at `0x801b23f0` in
accounted mode for a nonblocking send with room and a consistent receive
wait queue. It verifies the slot store at `(first + used) % capacity`
followed by the used-count store. The original `OSWakeupThread` call
admits receivers and schedules runnable threads. The remaining guest send
path restores the caller's interrupt state when it returns. Full rings,
malformed queues, blocking calls and earlier hardware polls use PPC.

The opt-in E1 SDK map selects `message-send-adaptive` and
`message-receive-adaptive`. In accounted mode, each entry uses the
returning ring route when its no-wait guards pass, or uses the checked
wake route when the target queue has a head or tail. With the blocking
flag set, the adaptive send accepts a full ring and the adaptive receive
accepts an empty ring. They verify the masked ring reads before retiring
the original `OSSleepThread` call with the corresponding queue pointer.
Guest code waits, retries the transfer, wakes peers and restores
interrupts. The System fixtures verify both directions across ring wrap,
including receive with an output word or a null discard. Aliased output,
malformed links, changed instructions, observers and earlier hardware
polls use PPC. Routes at each address share its entry budget. Lockstep
checks eligible no-wait calls and executes waits in PPC. Direct mode uses
PPC.

Use [the course and scene sweep](../scripts/rust-sweep.ps1) with `-CaptureParity`
to write a log and stereo WAV for each case under `<Out>\parity`. The log
records hashes of the extracted disc inputs, seed, controls, checkpoint and
relevant guest environment. The sweep rehashes the extraction across each
capture and before publishing a newly created map checkpoint. A retry starts
the map checkpoint from a fresh copy of the seed NAND.
It also identifies the executable and selected
native routes so the sweep can reject stale captures on resume. Give the
reference and candidate separate output directories and select the builds
with `-Exe`. For map cases, pass the reference's `parity-map.state` to the
candidate with `-MapState`. Captures treat that checkpoint as an input and
reject a scene that would overwrite it. Once both captures contain the
intended cases, compare them with their input records:

```powershell
.\scripts\compare-engine-sweep.ps1 -Baseline .\reference\parity -Candidate .\candidate\parity -RequireSameInputs
```

For a fixed coverage target, pass `-ExpectedCases <file>` with one course or
scene name per line and optional `#` comments. The comparison requires both
captures to contain exactly that set.

For save cases, add `-CaptureTitleSaveParity` to both local parity sweeps
and `-RequireTitleSaveParity` when comparing them. The sweep fingerprints
each relative file path and its contents under
`saves/nand/title/00010000/534d4e45/data` before and after the port exits.
Both sets of files must match across the pair. The sweep must also have at
least one matched case that changed the files. The comparison still
requires matching replay inputs and finalized PCM. Include replay fields
after the guest rereads or loads the save to check that path in RAM.
The sweep keeps the title files produced by an automatic map bootstrap
in `parity-map.state.title-save` and binds their digest to the checkpoint
in `parity-map.state.inputs`. Bootstrap stops as soon as it writes the
checkpoint so both represent the same field boundary. Keep the directory
and stamp with the shared checkpoint. A case that loads it starts from its bundled title
files. For an external checkpoint without a bundle, supply its matching
title files with `-Seed`.

To isolate the SDK map in a sweep, run both captures with `-Mode off` and pass
`-SdkHooks <file>` only to the candidate. The seed map state is created before
the SDK hook map is passed to the port. If the map includes the legacy
`strcmp` hook address, pass the same map and `-Budget 0` to the reference
so it runs the original guest instructions at that address.
For the switched Phase 2 baseline, use `-Mode accounted` with matched game
body registration and add `-RequireSwitchedBaseline` on comparison. It
requires matched replay inputs, the same effective game-body profile and
accounted budget in each case, and successful accounted game calls on both
sides of the sweep with zero game-body failures. Game calls have a separate
report from SDK replacements. Use the accepted Phase 2 playthrough as the
reference and use fresh scenes to exercise startup calls that have already
run in a shared map checkpoint.

Add `-RequireSdkCoverage` to the comparison to require one consistent SDK
map in accounted mode across the candidate cases. Each mapped address must
validate at least once across the sweep, with zero failed checks. The
reference must leave those addresses on the guest path. An overlapping
accounted map can use a zero budget, and lockstep may validate the guest
result on shadow state. Overlapping direct-mode entries are rejected.
A matching RAM, GX and PCM replay alone can pass when a mapped operation
never runs.
Use `-SdkHooks .\scripts\phase3-sdk-e1.txt` for the E1 candidate.
On comparison, `-ExpectedSdkHooks .\scripts\phase3-sdk-e1.txt` also
requires the frontend's loaded profile SHA-256 and the declared addresses
to match that file. Keep the capture inputs and case list the same as the
reference.

For staged native model and layout replacement, compare sampled color,
depth, and display copies with `-CompareEfb -CompareXfb`. Use
`-RequireNativeGxModelCoverage` and `-RequireNativeGxLayoutCoverage` for
the routes under test. Each requested route needs exactly one zero total
and no sampled replacements in every reference log. Every candidate log
needs a total, and the candidate sweep must report at least one successful
replacement. Rendered coverage requires an EFB sample on a field with a
replacement by that route. Older logs without totals can still be compared
with the hash-only checks.
The presented XFB image can be retained from an earlier field. Capture
with `-HashEvery 1` to compare every field that contains a replacement.

The opt-in `authored_native_gx_replacements_pass_rendered_sweep_gate` frontend
test requires a headless GPU and PowerShell. An authored MDL0 and RLYT run
through linked FIFO MMIO and the threaded HW replacement methods. The test
compares their actual EFB color/depth and XFB digests to literal FIFO and sends
the same sampled report format as the frontend through the saved-log gate.
It checks stale span rejection and rejects a previous display copy despite
matching EFB. Run it with `cargo test --locked -p frontend -- --ignored --exact efb_hash::gx_capture_fixture::authored_native_gx_replacements_pass_rendered_sweep_gate`.

The stock frontend and sweep report GX coverage but do not select a mounted
model or layout replacement. To collect that proof, first bind the exact
mounted archive member and live pose, material, projection and texture state.
Use the captured call and return, linked FIFO offsets and complete command
and display-list bytes to identify a safe replacement before the associated
copy. Compare those captures against the switched Phase 2 baseline.

For native AX validation, add `-NativeAxPcm16`, `-NativeAxAdpcm` or
`-NativeAxPcm8` to the candidate sweep. The corresponding game options
are `--native-ax-pcm16`, `--native-ax-adpcm` and `--native-ax-pcm8`.
Each route reports its own count of native voice blocks. Add
`-RequireNativeAxCoverage` for PCM16, `-RequireNativeAxAdpcmCoverage` for
ADPCM or `-RequireNativeAxPcm8Coverage` for PCM8 to require a report in each
candidate case and at least one case that exercised that route. For any
required AX route, each reference case must omit the route's report or
report zero blocks.

Use `-NativeAxCubicSrc` (`--native-ax-cubic-src` in the port) to select the
separate `SRC_TYPE=0` route for eligible PCM8, PCM16 and ADPCM voices. It
matches the port interpreter's cubic conversion. Add
`-RequireNativeAxCubicSrcCoverage` to verify that the candidate actually
used this route while comparing RAM, graphics and stereo PCM.

Add `-RenderedParity` to both capture runs and `-CompareEfb -CompareXfb` to the
comparison to check sampled EFB and XFB output alongside RAM and PCM. Use the same
`-Renderer` for both captures, including any scene-level renderer options.

The synthetic checks can run before the live replay:

```powershell
cargo test --locked -p gx -p hle-os -p hle-ios -p hw --lib
cargo test --locked -p guest-cpu --test instructions
cargo test --locked --profile quick -p hle-os synthetic_actor_gate -- --include-ignored
cargo test --locked -p vk-render --test gx_features -- --nocapture
cargo test --locked -p frontend efb_hash::tests -- --nocapture
cargo test --locked -p frontend audio::tests::native_pcm_mixer_finalizes_stereo_wav
node --test scripts/tests/rust-gate.test.mjs scripts/tests/rust-sweep.test.mjs
```

## Phase 4: native data, no emulated Wii

Move objects off big-endian guest memory into native Rust structs, one subsystem at a time, once all code touching them is Rust. File loaders read the disc's formats (U8, BRRES, BRLYT, BRSTM) straight into native structures. When guest memory is gone, the emulator is gone, and that's where it gets much lighter than the recomp.

The native archive reader accepts raw U8 and Nintendo LZ10/LZ11 envelopes.
After decompression, member paths and offsets refer to the expanded archive.
The frontend uses the reader for layout, animation, and prompt assets.
The launcher uses the same checked U8 table for artwork and banners.
The bounded decoder also handles the LZ11 REL validation path.

BRRES rigid models can be loaded into owned shapes with vertices, indices,
and bone bindings. The host can draw the shapes after releasing the
archive buffer. Static samplers keep decoded mip levels and sampler
settings so GPU upload can happen later. The opaque and translucent draw
plans can keep their authored order and raw material names independently
of the archive. BRLYT readers expose pane groups in authored member order
and checked UTF-16 text and font records.
BRSTM streams decode PCM8, PCM16, and DSP ADPCM channels directly into
native PCM buffers. Loop decoding applies the stream's saved predictor and
history at the loop marker. The authored audio fixture feeds those buffers
to the host mixer. These readers run without booting a guest.

## Speed in the meantime

Phases 0-2 run at about the port's current speed. In parallel, `docs/PORT_SPEED_COMPARISON.md`'s steps 1-4 (translate every function, registers in locals, cheaper memory, fewer budget checks) make the port itself fast now.

### Profile-guided Linux build

For a local x86-64-v3 release, use the same source, Rust toolchain and
flags in both passes. Keep profiles and saves outside the checkout.

1. Set `CARGO_PROFILE_RELEASE_PANIC=unwind` to keep direct-mode panic
   recovery. Build with `RUSTFLAGS="-C target-cpu=x86-64-v3 -C profile-generate"`
   and `cargo build --locked --release --target x86_64-unknown-linux-gnu -p frontend`.
2. Run that target's `release/nsmbw-port` on isolated saves with
   `LLVM_PROFILE_FILE=%m-%p.profraw` in a fresh writable directory.
   Use the same direct-mode options as the regular build. The reference
   training runs used `scripts/1-1.press` from saved fields 3600 and
   7600 for 240 and 360 additional fields, muted, headless and unpaced.
3. With the matching LLVM tools, run `llvm-profdata merge -o replay.profdata *.profraw`
   in the training directory. Use a new target directory for the second
   build. Replace `-C profile-generate` with `-C profile-use=/absolute/path/to/replay.profdata`.
   Retrain if the compiler reports changed control flow.
4. Compare the optimized binary with the normal release from boot through
   field 9700, including the sections outside training. Check RAM and GX
   hashes, player positions, instruction totals and native call counts.
   Never use the instrumented binary for speed measurements.

## Working with more than one AI

- One worker per module at a time, on its own branch. Write which module you hold in the Progress table before starting.
- Bulk work (names, typed rewrites, missing functions) can go to any model **only once Phase 0's gate exists**. The gate catches mistakes, not the model.
- Hard parts need the strongest reviewer: the type system design, base classes, the player, anything the gate flags that isn't obvious.
- Handing off: update the Progress table, with what's done, what's checked, and what's next, and push the branch. A prompt to the next AI should just point here.
- **README progress bars:** every other active day you work on the project, refresh the `## Progress` block at the top of `README.md` (overall %, per-phase %, ETA, AI/owner breakdown, and `Last updated` date) so the GitHub front page stays current.

## Commits, pushes and the rules for every worker

- **Branch:** all of this lives on `rust-guest-memory`. Never push to `main`, and never tag or release; merging to `main` is the owner's call.
- **Commit when a step passes the gate, and push it.** Any AI may push this branch (the owner's standing permission, 2026-11-27). Name the step and the gate result in the message, e.g. `Phase 1.4: dEn_c typed bodies (gate: 98/98, lockstep 256/256)`, and update the Progress table in the same commit. Work that hasn't passed stays local.
- **Pull before you start and push before you stop.** One AI at a time; write the module you hold in the Progress table.
- **Never commit game files:** `main.dol`, RELs, RAM dumps, saves, recompiled output, the `work/` exports. They come from the owner's own disc.
- **Public text:** no private email addresses, tokens, LAN addresses or machine details in files or messages.
- **Unlicensed sources:** names withheld in `docs/rust-plan/phase1-name-table.tsv` (provenance `withheld: ...`) were found only in the community NSMBW-Decomp or another source of unknown license; derive them from the binary before using them. Field names follow `docs/rust-plan/FIELD_NAMES.md`: a CC0 decomp of the same class, the game's own symbols, or what the code shows; otherwise `unk_<offset>`.
- **Ask the owner first** before anything that could hurt performance or that changes gameplay.

## Rough size

These are sessions of about 5 hours, with parallel agents. The later phases are the least certain.

| Phase | Sessions |
|---|---|
| 0 | 2-4 |
| 1 | names 1-2; types and typed bodies 50-120 |
| 2 | 15-40 |
| 3 | 40-100 |
| 4 | 40-100 |
| **All** | **about 150-370**, roughly 4-12 months at 1-2 sessions a day |

## Progress (keep this true)

The Phase 1.4 report for `a3bc0ebc` records 6,816 of 6,816 bodies settled in
the current audit inventory. Four bodies from the original 6,820-body inventory
were promoted to high confidence and retain their verdicts.
[Phase 1.4 audit and seeded replay results](rust-plan/audit-final.md)

| Step | State | Who | Notes |
|---|---|---|---|
| Plan | written 2026-11-25 | Claude | |
| Phase 0 | complete 2026-11-26 | Codex | Approved runtime scope verified on local `rust-guest-memory` from `246bc22`. The disc-free synthetic actor passed all 98 CPU and RAM checkpoints with one native dispatch per checkpoint. The seeded 1-1 replay matched all 98 RAM hashes with 740,425 native memcpy commits. Bulk source migration and original-title actor parity are tracked separately. |
| Phase 0.1 guest-memory adapter | implemented and verified | Codex | The opt-in `guest-memory` feature uses the same `System` RAM for platform loads, stores, and synchronous register calls. Platform unit tests and a live `System` probe passed on Ubuntu WSL. |
| Phase 0.2 guest call registers | shared bridge implemented and verified | Codex | `with_guest_runtime` connects `call0`–`call7`, `call_u64`, and typed `call_registers` to `System`. The typed entry uses r3–r10 and f1–f8 and captures r3, r4, and f1. Tests covered register limits, a wide return, caller restoration, and mixed arguments at a resolved REL entry. The rebuilt seeded 1-1 replay matched all 98 RAM hashes with native memcpy active. The bridge covers the shared helpers and additional OS sites. `call_frame_with_scratch` supports bounded guest buffers and explicit EABI stack arguments. Synthetic calls verified input, copy-back, mixed spills, and fault restoration. The bridge now covers another seven OS call sites. |
| Phase 0.3 live REL resolver | implemented and verified | Codex | `System::resolve_rel_address` uses live module IDs, original section indices and section-relative offsets. Synthetic tests covered unload, bounds, executable alignment, and mixed-register calls through a resolved entry. A field-7000 RAM capture resolved 4 executable and 20 data sections across 4 modules. The seeded replay still matched all 98 hashes with native memcpy active. `node tools/rel2elf.mjs --resolve-address <summary.json> <0xaddress>...` converts ELF analysis addresses to module, section and offset. Synthetic converter output verified code, data, BSS, and ambiguous or unmapped addresses. The platform exposes the lookup and `call_rel_registers`, which resolves and calls within one borrowed runtime. The end-to-end fixture used ELF tuples for a mixed-register guest call, read data and BSS, and proved unloaded code is rejected. The metadata-only `--address-layout` mode accepts raw or LZ11-compressed modules. All four local RELs matched the live capture on 24 sections and 48 endpoint lookups. Source placeholder migration is tracked separately. |
| Phase 0 synthetic native actor | verified | Codex | The disc-free test `synthetic_native_actor_matches_98_checkpoints` uses the native registry and asserts one native actor dispatch per checkpoint. All 98 CPU snapshots, RAM hashes, actor state values and retired instruction counts matched the interpreter. |
| Phase 0 host build | x86-64 builds passed | Codex | Rust 1.97.1 built both default and `guest-memory` configurations. All four adapter unit tests passed. Unsupported PowerPC-only entries have explicit host stubs. |
| Phase 0 `memcpy` dispatcher | initial byte-only experiment superseded | Codex | The initial seeded run differed at 97 of 98 RAM checkpoints. The original matched the byte-copy destination in 50 observed calls and changed registers and guest timebase in all 50. The guarded native checkpoint is tracked below. |
| Phase 0 per-call validator | tested in the live interpreter | Codex | `NSMBW_RUST_MEMCPY=validate` diagnoses the initial byte-copy primitive. Seven comparisons matched RAM and differed on registers and timing. One crossed a hardware slice and was inconclusive. The validator replay matched all 98 baseline hashes, the reference instruction count, and all 358 logged positions. |
| Phase 0 native memcpy parity | passed 2026-11-25 | Codex | `NSMBW_RUST_MEMCPY=1` on the seeded USA revision 1 interpreter replay matched all 98 RAM hashes, all 358 positions, and 13,194,609,027 guest instructions. The hook made 740,425 live commits covering 16,106,843 bytes. |
| Phase 1.1 evidence inventory | verified 2026-11-26 | Codex | Accounted for 20,250 ledger rows across the main executable and four RELs. Exact local module hashes and three lifecycle anchors per REL establish the offset crosswalk. The inventory records 12,784 rows with name candidates, 1,007 with recorded signatures, eight spelling conflicts, and 126 rows supported by placement alone. The five Ghidra inventory exports remain absent. Outputs: `docs/rust-plan/phase1-ledger-evidence.jsonl` and `docs/rust-plan/phase1-evidence-verification.json`. |
| Phase 1.1 name table | generated 2026-11-26 | assistant | `phase1-name-table.tsv` and `.jsonl` give one chosen name per ledger row, 12,772 of 20,250, with provenance and confidence. 9,926 agree across sources, 2,846 come from one source, eight conflicts are kept unresolved, and 7,470 have no name. Cross-check: all 10,243 main-program rows matched by address to `symbols_E1_merged_v13.tsv`; the 10,000 chosen names match it exactly, 0 differ. Nothing was applied to Rust sources: a name is a candidate, not proof of function identity. Byte-identical regeneration. |
| Phase 1.2 class list | generated 2026-11-26 | assistant | `phase1-class-list.tsv` lists 1,246 class candidates from the demangled signatures, with namespace, method count, resolved/unresolved names, and modules. 8,639 ledger functions sit in a class, 1,024 in a free-function namespace (`nw4r::ef`, `dWmLib`, `dGameCom`, ...), 10,587 are free. Namespace grouping uses naming-convention heuristics and is a candidate list, not a confirmed hierarchy; sizes and base classes are not yet derived. |
| Phase 1.3 actor base chain | verified 2026-11-26 | assistant | Layouts for `fBase_c` (0x64), `dBase_c` (0x70), `dBaseActor_c` (0x128), `dActor_c` (0x394), `dActorState_c` (0x3D4), `dActorMultiState_c` (0x414) verified by decoding their constructors from `main.dol` (SMNE01 rev 1), not from a header: every field offset/width and every sub-object constructor call is checked, sizes chain end-to-end, 0 fail 0 warn. Outputs: `docs/rust-plan/phase1-actor-base-layout.md` and `.gate.txt`; layout data and gate in `docs/rust-plan/tools/actor-base-layout.json` and `docs/rust-plan/tools/layout-gate.cjs`. **Correction:** `dEn_c` does not derive from `dActorState_c`; it derives from `dActorMultiState_c`, and its own fields start at 0x414. `dEn_c` fields before 0x47C are verified; the tail is header-only. |
| Phase 0 toolchain pin | verified 2026-11-26 | assistant | Rust 1.99.1 rebuilt the port on Windows (4 jobs, BelowNormal). The seeded 1-1 replay matched all 98 RAM hashes, 13,194,609,027 instructions, 358 player positions, and 740,425 native memcpy calls / 16,106,843 bytes. `rust-toolchain.toml` pins 1.99.1. |
| Phase 1 layout views | generated 2026-11-26 | assistant | One JSON per class in `layouts/actor/`; `tools/gen-layout-views.mjs` emits `src/game/layouts.rs`: a 32-bit guest pointer plus big-endian accessors, `SIZE`/`OFFSET_*` constants, `as_<base>`, and a size/offset test per class. The seven base-chain classes compile and their 7 tests pass. No `#[repr(C)]` shadow structs; Phase 4 will reuse the same JSON. |
| Phase 1 evidence binary-first | implemented 2026-11-26 | assistant | `tools/verify-ledger.mjs` now accepts binary evidence: `dol2elf` builds `main.dol`, `rel2elf --address-layout` maps the four RELs, and `disasm-ppc` proves sampled addresses. All 20,250 rows are evidenced; the five absent Ghidra exports no longer fail the gate. |
| Phase 0.4 switch table | implemented and gated 2026-11-26 | assistant | `hle-os` has a `NativeBody` registry; new `native-hooks` crate registers `fBase_c::__ct` (0x80161AD0) from `nsmbw` when `NSMBW_RUST_BODIES` is set. `1` = lockstep (original runs, body validated on a shadow). `accounted` = body runs on live pre-call state, exact CPU/cycles taken from the original run on the shadow, RAM compared outside the stack/scratch windows and the original's RAM restored on any difference. `direct` is unaccounted and still desynchronizes. `ShadowRuntime` resolves REL addresses from shadow RAM; `NSMBW_RUST_BODIES_VALIDATE` sets the call budget (default 16). Seeded 1-1 in both modes: 98/98 hashes, 13,194,609,027 instructions, 740,425 memcpy calls / 16,106,843 bytes, **16/16 bodies validated, 0 failed**. |
| Phase 1.4 first gated slice | verified 2026-11-26 | assistant | Two `dActor_c` frame hooks converted to `DActor` views and registered: `preExecute` (`0x800643F0`: exec_stop_mask 0x38E, block_hit_pending 0x366, rc 0x2DC) and `preDraw` (`0x80064540`: kind 0x38C, unk_36c 0x36C, flags_120 0x120). `NSMBW_RUST_BODIES_SET` isolates one address. Lockstep 1-1 per body: 98/98 hashes, 13,194,609,027 instructions, **256/256 validated, 0 failed** for each. The combined run surfaced one `fBase_c::__ct` difference at `0x80359939`; it was not the body (see the checker row below). |
| Gate script | in the repo 2026-11-27 | Claude | `scripts/rust-gate.ps1 -Game <SMNE01 rev 1 folder> -Seed <save folder>` builds (4 jobs, below normal), runs the seeded 1-1 replay with the bodies in lockstep and compares with `scripts/rust-gate-baseline.txt`. It prints each body's own counts: a body with no line was never called, so the run proves nothing about it. The seed save comes from your own game and never goes in the repo (how to make it: the script's header). |
| Checker fixes | verified 2026-11-27 | Claude | (1) A call during which the original takes an exception (interrupt, decrementer, FP unavailable) is counted **inconclusive**, not failed: the handler's own writes aren't the body's. The old `fBase_c::__ct` "defect" was this: `0x80359939` is inside `dMain::mainThread`'s saved context, and the body's result matched. (2) The budget is per body, so hot bodies can't use up the rarer ones' share, and the report gives per-body counts. (3) `register_native_void` for functions that return nothing: RAM is compared, `r3` (leftovers, sometimes a stack address) isn't. (4) A mismatch prints `this`, `sp` and the differing bytes. `Cpu::exceptions` is a diagnostic counter, not in save states. |
| Field names | replaced 2026-11-27 | Claude | 96 of the actor layouts' field names had been copied from the unlicensed NSMBW-Decomp. They now follow `docs/rust-plan/FIELD_NAMES.md`: `fBase_c` from the CC0 Skyward Sword decomp, the rest from the game's symbols or the code (`exec_stop_mask`: preExecute tests it against `dActor_c::mExecStop`; `block_hit_pending`: 1 makes preExecute run `block_hit_init`), otherwise `unk_<offset>`. Offsets and sizes unchanged; 7 layout tests pass. |
| Phase 1.4 movement slice | verified 2026-11-27 | Claude | `dBaseActor_c` on the `DBaseActor` view: `calcSpeed`, `posMove` (both), `calcSpeedX`, `calcSpeedY`, `getCenterPos`, plus `calcSpeedXY`, `calcSpeedF`, `calcFallSpeed`. Gate: 98/98, 13,194,609,027 instructions, 12 bodies, 2,292 validated, 0 failed, 12 inconclusive; 9 bodies at 256/256 each. **`calcSpeedXY`, `calcSpeedF` and `calcFallSpeed` are never called in 1-1: registered but unproven** until the gate covers more courses (Phase 2). Found on the way: `calcSpeed` read its angle signed, but `psq_l` through GQR3 reads it unsigned (the game sets GQR3 to 0x00050005, u16, as `OSInitFastCast` does); its sine and cosine stay double and each product is one `fmuls` (`platform::fmuls`/`fadds` match the interpreter). Watch for both in every body that uses `psq_l` or float maths. |
| **Phase 0 blocker: host calls** | found 2026-11-27 | Claude | **943 places in `src/`** (most in `gx_band`, `worldmap`, `stage`, `os`, `enemies`, `bases`, `archive`, `player`) call a Wii address as if it were a host function (`transmute`). Any body that reaches one crashes the port (`calcSpeed` did, via `SinFIdx`). Fixed so far: `w103_sin_cos`, `w211a_call_3f_1u` and `call0_u32` in `player.rs`, which now go through `platform::call_registers` with guest memory. About 843 of the sites sit in small one-call helpers (integer and float arguments, one result), so a careful script can migrate them, with the gate proving each when its body runs; 367 are inline in larger bodies. Done, see the next row. |
| Host calls through `guest_fn!` | done 2026-11-27 | Claude | All 1,215 remaining sites (the count above missed multi-line bindings) now use `platform::guest_fn!(addr, fn(..) -> R)`: with `guest-memory` a closure that runs the function on the guest CPU through `platform::guest_call`, without it the same transmute as before. `GuestArgs::layout` carries the EABI (words in r3-r10, 64-bit pairs aligned, floats in f1-f8, words past r10 on the stack); unit tests cover it and the closure end to end on a fixture runtime. 16 sites already had a hand-written guest path and were left alone. With `guest-memory`, no `transmute` call to a Wii address is left in `src/` (the remaining ones sit in the legacy, feature-off branches). Gate unchanged: 98/98, 13,194,609,027 instructions, 14 bodies, 2,804 validated, 0 failed, 12 inconclusive (the switched bodies do not reach a converted site yet, so this proves no regression, not each site). **Limits:** (1) a pointer-typed argument (31 sites, all host locals such as `&mut sin`) now stops with "host pointer passed to a guest call" instead of corrupting memory; (2) the lockstep shadow machine does not take stack arguments yet, so a body that reaches one of the 18 calls with more than 8 integer arguments fails there; (3) six sites pass a Rust function's own address (`fn_801fe174 as usize as u32`) to the game as a callback. All three were fixed on 2026-11-28 (next row). |
| **Phase 0 blocker: host buffers** | found 2026-11-27 | Claude | About **9,800 places** pass the address of a buffer on the PC's stack to a game function as an integer (`position.as_mut_ptr() as u32`, `&mut clip as *mut u32 as u32`; most in `bases`, `enemies`, `stage`, `worldmap`, `gx_band`, `os`). The transcription modelled the game's stack locals as Rust arrays; the guest cannot see them, so those calls fault or write to the wrong place. Same defect as `makeMtx`. Fix: give such locals guest memory (a guest stack frame per body, or `call_registers_with_scratch`), class by class as bodies are switched. Done, see the next row. |
| **Host buffers → `GuestLocal`: Phase 0 complete** | done 2026-11-28 | Claude | Every local whose address the Rust hands out is now a `platform::GuestLocal<T>`: 8,851 locals, plus 9 parameters that take a caller's buffer to pass on. With `guest-memory` its address is a guest one in `platform::GUEST_LOCALS` (1 MiB of MEM2 at 0x93800000, which the body checker ignores like the stacks), the value is copied there big-endian when the address is taken, re-read after the guest writes or calls (an epoch counter avoids needless reads) and written back before the guest next sees memory after a Rust write. Without the feature it is a plain wrapper. Done by script, then compiler-guided fixes (`*` where the value is used directly), then about 60 sites by hand. Also fixed: 36 functions that dereferenced raw-pointer parameters on the host now use `platform::read_*`/`write_*` (159 sites); the lockstep shadow now takes stack arguments and scratch buffers; the six callbacks pass the original's address (`0x801FE174`, not the Rust function's). Unit tests cover the sync rules. **Proof on live calls:** `0x8006A5E0` (hands the game two locals to read) 256/256 and `0x80065080` (the game writes one local, then reads both) 255/256 + 1 inconclusive. Gate: 98/98, 13,194,609,027 instructions, 20 bodies switched, 3,315 validated, 0 failed, 13 inconclusive. Rule kept: do not move a `GuestLocal` after handing out its address (the rewrite never does). Only the PowerPC-only `asm!` in `audio/ax.rs` still takes a host address, which is right there. |
| Phase 1.4 pre/post slice | verified 2026-11-27 | Claude | `dBaseActor_c::postExecute` (`0x8006C980`: in state 2, `pos_change` = `pos` - `prev_pos`, then `prev_pos` = `pos`) and `preDraw` (`0x8006C9F0`: returns `draw_enabled` after `dBase_c::preDraw`). New names `prev_pos` 0xB8, `pos_change` 0xC4, `draw_enabled` 0x124. `call0_u32` (player.rs) now calls through the guest CPU: `dBase_c::preDraw` reached it and crashed the port. Gate: 98/98, 13,194,609,027 instructions, 14 bodies, 2,804 validated, 0 failed; both new bodies 256/256. |
| `makeMtx` defect | fixed 2026-11-28 | Claude | `fn_8006ccb0` passed the address of a host variable to `mMtx_c::YrotM`; its angle copy is now a `GuestLocal`, and the body is switched. 1-1 never calls it, so it is unproven until the gate covers more courses. |
| `0x80064F50` hit test mismatch | fixed 2026-11-28 | Claude | `ActorScrOutCheck` was right; its helper `0x80064DA0` called `0x8008E410` with `call2`, leaving r5 (an optional out-region: four floats stored through it) holding whatever was there. The original sets `li r5,0`. Now 256/256. |
| Phase 1.4 base chain switched | verified 2026-11-28 | Claude | `tools/gen-native-adapters.mjs <class>...` writes `crates/native-hooks/src/generated.rs`: one adapter per method with a Rust body (integers and pointers from r3.., floats from f1..; float returns left out, since the checker compares r3). 100 adapters for `dActor_c`, `dBaseActor_c`, `dActorState_c`, `dActorMultiState_c`, `dEn_c`; `GATED` in `native-hooks` lists the ones the gate runs, `NSMBW_RUST_BODIES_ALL=1` runs all of them to find out. Checker: a panicking body fails its call (`[profile.quick] panic = "unwind"`) and the panic names the body; a call during which another OS thread ran (`0x800000E4` changed) is inconclusive; a word holding a stack address on each side (the body's call stack vs the original's) is not a difference; the CPU FIFO is ignored (gather-pipe bursts reach RAM only at the end of the slice). Bodies fixed against the disassembly: `0x80162A70` called `**entry` instead of the profile's create function `*entry` (it ran an instruction word as an address); `0x80070BA0` takes a third argument in r3, which `0x80075270` and `0x800767F0` did not pass. Gate: 98/98, 13,194,609,027 instructions, 119 bodies switched, 7,597 validated, 0 failed, 116 inconclusive; 1-1 calls 48 of them. Left out: `0x8006CAE0` (`draw2DActorOnLyt1`, it emits GX commands; see the FIFO note). These bodies are switched as transcribed: typing them (views and names) is the next step. |
| Phase 1.4 `dEn_c` core typed | verified 2026-11-28 | Claude | `dActor_c::postExecute` and `dEn_c::postExecute`, `preDraw`, `posMove`, `WaterLineProc` on the `DActor`/`DEn` views, calling the checked Rust bodies of their bases directly instead of the guest (`dEn_c::postExecute` → `dActor_c::postExecute` → `dBaseActor_c::postExecute`). New names (`layouts/actor/dEn_c.json`, evidence in `phase1-actor-base-layout.md`): `move_offset` 0x440 (`posMove` adds it to `pos` every frame), `in_water` 0x45D (`WaterLineProc` sets it when the water probe hits, saving gravity, `speed_target.y` and `fall_speed_limit` at 0x4F0..0x4F8). `MAIN_STATE_SUCCESS` = 2 (CC0 Skyward Sword `f_base.h`). Found: `posMove`'s `sin_term`/`cos_term` names were swapped (0x80237C40 is `CosFIdx`); the values were right. Gate: 98/98, 120 bodies, 7,840 validated, 0 failed; each typed body 256/256 (`WaterLineProc` 255 + 1 inconclusive). |
| Phase 1.4 collision and scroll switched | verified 2026-11-28 | Claude | Gate: 98/98, 13,194,609,027 instructions, 384 bodies switched (217 called in 1-1), 43,339 validated, 0 failed, 344 inconclusive. Generated adapters now cover `dBc_c`, `dCc_c`, `dRc_c`, `dBg_c`, `mMtx_c`, `dActorMng_c`, `dEnemyMng_c`, `dScStage_c`, `dAttention_c`, `dBgParameter_c` too (375; 3 left out). Checker: bodies returning a float report `f1` (`hle_os::set_native_f1`, `register_native_float`) and are checked on it; a body making over 20 million guest accesses in one call panics as a runaway; a block that runs no instruction still counts against the shadow's step limit; a watchdog thread names a body that runs for 30 s; `NSMBW_RUST_BODIES_SKIP` leaves addresses out. Discovery (`NSMBW_RUST_BODIES_ALL=1`, `-Budget 16`, since 375 bodies at 256 checks copy 88 MB of RAM per check and take hours): 262 called in 1-1, 8 differ. Fixed against the disassembly: `dBc_c::checkBgPlrUD` called `checkFoot` through `call_u64` (no `this`, read r4 for r3); `_checkFoot` had an inverted `0x8006D3B0` test, a `0xFFE0` mask where the original has `0xFFF0` + `extsh`, the height comparison the wrong way round and a signed conversion where the original's is unsigned; `checkWallCommon`'s `__ptmf_scall` needs r12, so it now resolves the member pointer (`runtime::cpp::fn_802dcbfc_target`) and calls the target; `dBg_c::initScroll` cleared cells 8-11 again instead of the last 4 of each 100-cell table (0x8F900, 0x8FDB0) and missed two words at 0x8F478; 14 virtual calls passed no object (`call0` → `call1` with the address the vtable was read from; `this` for vtables at +0x60); two helpers passed a `&mut` reference's host address to the game (guest copies now). **Still differ (not gated):** `dBg_c::DispScaleCalc` 0x80077B00, `updatePlayerScrollExtents` 0x8007CA90, `dBc_c::_checkFootAttr` 0x80070650, `dBg_c::__dt` 0x800773E0 (panics), `dBg_c::calcScroll` 0x8007A6C0, `dBc_c::getBGCoin` 0x8006D170, `dBc_c::checkTenjou` 0x80075CA0, and four that pass 16 checks but not 256: `dBc_c::checkGroundAngle` 0x80075820, `smoothScrollBounds` 0x8007CD70, `mMtx_c::ZXYrotM` 0x8016EF50, `dRc_c::onepoint_rideCheck` 0x800DAA10. Also fixed: `searchNearPlayerNormal` (0x800647A0) seeded its search from 0x8042A5C8 (zero) instead of the `.sdata2` 1e9 at 0x8042BB38: the transcription read `lfs f31,0xffff8ab8(r2)` as `r2 - 0x8AB8`. A 16-bit offset is signed, so the same misreading was fixed in five `SDA_BASE - 0xA6DC`-style constants in `hud.rs` and one in `player.rs` (each checked against real `r13` loads/`addi`s in the DOL). The checker skips equal 4 KiB blocks when comparing RAM, which took this gate from hours to 12 minutes. **Known bug class:** 13 more `call_u64(..) as u32` sites (no arguments, read r4); fix each as its body is switched. |
| Phase 1.4 three more fixed | verified 2026-11-28 | Claude | `dBg_c::DispScaleCalc` (0x80077B00) wrote its two scales into the object at `r13 - 0x58B0`; the original's is the bg scene at `r13 - 0x5880`. `mMtx_c::ZXYrotM` (0x8016EF50) gave `YrotM` the third angle and `ZrotM` the second; the original applies Y(second), X(first), Z(third). `dBc_c::_checkFootAttr` (0x80070650) stored the new attribute when its table value was larger; the original stores when the current one's is larger (`cmp` / `ble`). All three 256/256. Then `dBc_c::checkTenjou` (0x80075CA0): it searched downward (`y -= 8`; the original adds 8) and did not count a hit of the first probe as found (the original sets `r31 = 1` and stops after one more step); 11/11. Gate: 98/98, 388 bodies switched, 44,118 validated, 0 failed, 344 inconclusive. Still differing (not gated): 0x8007CA90, 0x800773E0, 0x8007A6C0, 0x8006D170, 0x80075820, 0x8007CD70, 0x800DAA10. |
| Phase 1.4 last 7 collision/scroll bodies fixed | verified 2026-11-28 | assistant | Fixed all 7 remaining differing collision/scroll bodies against the `main.dol` disassembly and gated all 375 generated bodies in this set (0 left out): `dBg_c::__dt` (0x800773E0: called `0x8006C490` base dtor instead of `0x80069060`, 2/2); `dRc_c::onepoint_rideCheck` (0x800DAA10: swapped `r3`/`r4` args, passed `GuestLocal` temporaries to `0x800DAB40`/`0x800DAC40` via `call4`, sign-extended `mode` as `i8`, 256/256); `dBc_c::getBGCoin` (0x8006D170: sign-extended slot as `i8`, called un-gated callees in PPC order `0x80069530` before `0x8006A4B0`, passed `*(r13 - 0x5868)` in `r3` to `0x80088B30`, 39 + 1 inconclusive); `dBg_c::updatePlayerScrollExtents` (0x8007CA90: void return `Kind::Void`, stored count and `+0x10..+0x2C` as `u32` not `f32`, passed actor pointers `(slots[inner], slots[outer])` to comparator, matched selectors `0\|2\|1\|3`, 252 + 4 inconclusive); `dBc_c::checkGroundAngle` (0x80075820: passed all 6 args `r3..r8` to `0x800DAA10` via `call6`, fixed inverted scan loop `limit <= scan_y`, sign-extended `mode` as `i8`, matched `f32`/signed slope arithmetic, 238 + 18 inconclusive); `dBg_c::calcScroll` (0x8007A6C0: passed camera `*(r13 - 0x58B0)` to `0x800791D0`, used `f32` arithmetic, added mode-2 `probe_x < widened` clamp, called `0x8015F470` instead of `0x8015F480`, 255 + 1 inconclusive); `dBg_c::smoothScrollBounds` (0x8007CD70: copied all five `u32` words `0x20..=0x30`, compared `u32` for `changed`, called `0x802E8868` `sqrt`, restored `12.0 * abs_z` and fixed inverted blend formulas in `f32`, 255 + 1 inconclusive). Also fixed `fn_80070530` (0x80070530: `call1` with `alternate as i32 as u32` to `0x8005F540`, 256/256). Checker: added diagnostic `Hw::ios_writes` counter (not in save states) so async IOS `poll`/`execute` RAM writes while `MSR_EE == 0` (surfaced by `0x8006D170` → `0x80198C30` at `0x933E0080`) count as inconclusive instead of a mismatch. Gate (`-Budget 256`, seeded 1-1 against local SMNE01 rev 1 unswitched baseline, 13,195,076,750 instructions; `scripts/rust-gate-baseline.txt` unchanged): **98/98 hashes identical, 395 bodies switched, 45,394 validated, 0 failed, 379 inconclusive**; `cargo test --features guest-memory --lib` 21/21 passed, default `cargo check` clean. Next: type switched base/collision/scroll bodies onto views or generate adapters for player/enemy classes. |
| Phase 1.4 player base and core stage switched | verified 2026-11-28 | assistant | Generated 511 new adapters covering `daPlBase_c`, `daPyMng_c`, `daPyDemoMng_c`, `dAcPyKey_c`, `dBg_ctr_c`, `fBase_c`, `daEnBlockMain_c`, and `daEnShell_c` (886 generated adapters total, 5 left out by signature). Fixed against the `main.dol` disassembly: `fn_80052ed0` dereferenced raw `*counter` on host; `fBase_c::__nw`/`__dl` (`0x801628C0`/`0x80162920`) passed `G_GAME_HEAP_DEFAULT` address instead of reading the pointer stored there; `fn_80162b40` lost its previous node in ordered list insert (`fBase_c::postCreate` 0x80161DA0); `fBase_c::createRoot` (`0x80162B20`) dropped its `u32` return; `daPlBase_c::clearCcPlayerRev` (`0x80053AA0`, also called by `postExecute` `0x80046FC0`) read `0.0f32 as usize` (`0x80000000` `"SMNE"`) instead of `0u32`; `fn_8004de50`/`fn_8004dee0` called `call_interface_slot0` instead of `call_actor_slot1` (`0x8004E290`/`0x80050E60`); `daPlBase_c::setDemoGoal` (`0x80050E60`) and `w109_step_angle` (`0x800583A0`) and `daEnShell_c::createShell` (`0x800381B0`) passed host stack pointers instead of `GuestLocal`; `daPlBase_c::checkWater` (`0x80055330`) read scene from `0x80429E00` instead of `0x80429DD0` and dropped `terrain` (`r3`) on `0x80075270`; `daPlBase_c::checkBgCross` (`0x800544F0`) tested `0x10C` instead of `0xEC` (`speed.y`), and its callee `fn_80071210` called `0x8006D440` with `call0` (corrupting `player + 0xE0` instead of `this + 0xE0`); `daPyDemoMng_c::executeGoalDemo_Land` (`0x8005BF10`) inverted the `0x6A` flag check; `daPyMng_c::update` (`0x8005F5C0`) had three SDA addresses off by `-0x20` (`0x80429FD8`/`0x80429FF0`/`0x8042A008`); `dBg_ctr_c` (`0x8007FA40`/`0x8007FBF0`/`0x8007FCE0`/`0x8007FD10`/`0x8007FD40`/`0x8007FD60`/`0x8007FDA0`) stored floats as truncated `i32`s, used `remainder as i16` instead of unsigned `tile` via GQR3 in `calc`, and invoked `_savefpr_28`/`_restfpr_28` in `set`. Checker fixes: `finish_lockstep` and `run_function` now require `self.cpu.gpr[1] == pending.sp` alongside `return_to == pc` (fixes nested `__construct_array`/`__destroy_arr` return-address collisions in `dBg_ctr_c::__ct`/`__dt`), and diagnostic `Cpu::tb_reads` (not in save states) marks calls that sample `mftb`/`mftbu` (`0x80162B20` → `dScBoot_c` RNG seed) inconclusive. Left out of `GATED`: `daEnShell_c::calcShellMdl` (`0x80038360`, fixed `angles[1]` flip and `GuestLocal` move; `pose` and all live state match bit-for-bit, but `0x8016A1A0` → `0x80169934` copies 8 uninitialized stack bytes from `ChrAnmResult::s.{x,y}` when `FLAG_SCALE_ONE` is set). Gate (`-Budget 256`, seeded 1-1 against local SMNE01 rev 1 unswitched baseline, 13,195,076,750 instructions; `scripts/rust-gate-baseline.txt` unchanged): **98/98 hashes identical, 905 bodies switched (383 called in 1-1), 79,396 validated, 0 failed, 757 inconclusive**; `cargo test --features guest-memory --lib` 21/21 passed, default `cargo check` clean. Next: `dAcPy_c` (397 methods) and player model/HUD classes, or typing switched bodies onto views. |
| Phase 1.4 merge with Ryan's work, shared context | verified 2026-11-28 | assistant | Merged Jett's and Ryan's AIs onto `61bb70f`: Ryan's versions of the seven collision/scroll bodies kept, plus fixes his didn't have. `fn_80077860` passes the tile id in `r6` to `0x80083380` (`sthx r6`); `stage_actor_mirror_effect` (`0x80088B30`) and `stage_actor_place_effect` (`0x80088970`) read the record's x/y as signed ints, round them as singles, and the two probes get `r3 = 0`; the sound-spawn helper behind `0x80198C30`/`0x80197F00` keeps `sp+0xC` as an integer word, re-reads the row handle after `0x8019ECE0` and uses a 0x20-byte status block; `0x802610B0`/`0x80260A80` now get the singleton that `0x80260860` returns (`fn_8019ef90`, `fn_80274320`, `fn_8026c9f0`, `fn_802821e0` x2, `fn_80281c90`). Hand adapters (`HAND_GATED`) and `GATED` entries for `0x8006A4B0` (256/256), `0x80069530`, `0x80094370`, `0x80094390`, `0x80088970`, `0x80088B30`. Added the repo's shared `CONTEXT.md` (read first, update last, a Holding section), `AGENTS.md`/`CLAUDE.md` pointing to it, and `rust-gate.ps1 -Instructions` (the count depends on the seed save). Gate (`-Budget 256`, Jett's seed, 13,194,609,027 instructions): **98/98 hashes, 911 bodies switched (384 called in 1-1), 79,650 validated, 0 failed, 759 inconclusive**; `cargo test --features guest-memory --lib` 21/21. Next: `dAcPy_c` (397 methods), then the player model and HUD. |
| Phase 1.4 dAcPy_c switched | verified 2026-11-28 | assistant | Generated 397 `dAcPy_c` adapters (1,283 generated in all). 91 are called in 1-1; 8 differed and were fixed against the `main.dol` disassembly: `__ct` (`0x801442B0`) and `setSceneChangeInfo` (`0x80144B20`) used the word tables `0x80354E50..0x80354E8F` as bytes (they are `lwzx`/`stwx` with `player << 2`) and missed `extsb`; `setSceneChangeInfo`, `calcModel` (`0x80145650`) and `fn_8013aaf0` called `0x80056E30` with no argument (`r3` is the partner); `setBcData` (`0x80142660`) treated the object embedded at `+0x1464` as a pointer (the panic), set `second[2]` from `first[3]` instead of `third[2]` from `second[3]`, and mixed f64 into single-precision sums; `executeState_Jump` (`0x80127340`) called `0x80047AC0` without `this`; `jump_common` (`0x801278E0`) and `fn_80137320` (twice) called the `0x802DCBFC` dispatcher directly without `r12` (now `interface_call2`); `updatePropelParts` (`0x8013CE00`) and 17 more sites in `worldmap.rs` read an actor's vtable from `+0` instead of `+0x60` (found by checking every `vcall0/1/2` site against the original's `lwz r12,0x60(..)`); `calcModel` built its first translation into the source matrix, passed two `s16` angles as host pointers, and summed `+0x2A74 + (+0xB0 + +0x2A70)` in the wrong order; `setChange` now passes the table in `r5` too. Left out of `GATED`: `calcModel` and `setChange` (the original writes a pointer pair into heap memory the body leaves at zero, `0x811E5A10`/`0x81200C50`; not found yet). Gate (`-Budget 256`, Jett's seed, 13,194,609,027 instructions): **98/98 hashes, 1,306 bodies switched (451 called in 1-1), 97,086 validated, 0 failed, 775 inconclusive**; `cargo test --features guest-memory --lib` 21/21. Next: find the `calcModel`/`setChange` heap writes; the player model and HUD classes. |
| Phase 1.4 player model, HUD, save, course, BG, mask | verified 2026-11-28 | assistant | Generated 178 new adapters across 7 companion classes (`dPlayerMdl_c`, `dPyMdlBase_c`, `dGameDisplay_c`, `dMj2dGame_c`, `dCdFile_c`, `daFarBG_c`, `daMask_c`; 1,461 generated adapters in all, 12 left out by signature). Fixed 15 differing bodies against `main.dol`: `dGameDisplay_c::RestDispSetup` (`0x80158580`) and `setCollect` (`0x80159AF0`) read 32-bit word globals (`0x80354E50` indexed `<< 2`, `0x80315B98`) as bytes; `daMask_c::calcCaveSize` (`0x80125670`) and `calcDarkSize` (`0x80125830`) had spurious static-latch writes to `0x80375C08`/`0x80375C14` and a stray default pad write; `daFarBG_c::create` (`0x80115D10`) passed `0x80377C48` directly instead of reading the pointer at it, `InitFrustum` (`0x80118760`) swapped top/bottom with left/right, `CalcBasePosAndMtx` (`0x801194A0`) dropped `probe`/`-probe` translations and shifted one translate's components, and `ReserveModel` (`0x80119C50`) passed `record` instead of `*record` to `m3d::mdl_c`; `dPlayerMdl_c::_calc` (`0x800D36E0`), `setPersonalAnm` (`0x800D3EF0`), and `dPyMdlBase_c::setBaseMtx` (`0x800D57F0`) passed host stack wrappers (`W93Matrix*`, `W93Buffer40`, `W99Matrix48`) instead of `GuestLocal` (and `_calc` read `+0x138..+0x140` as `i32` instead of `f32`); `dPlayerMdl_c::draw` (`0x800D3A30`) double-dereferenced the embedded model's vtable; `resetTexAnmType` (`0x800D3C80`) omitted `this` on `0x800D3AD0` and the saved `+0x170` value in `r4` on vtable `+0x80`; `_setBodyAnm` (`0x800D43E0`) used word-scaled offsets `+0x18`/`+0x26` instead of `+0x60`/`+0x98`; `calcBlendRate` (`0x800D4CD0`) read vtable `+0xB8` as `u32` and stored `i32` instead of `f32`. Left 4 `m3d::mdl_c::calcWorld` (`0x8016A1A0`) callers (`0x800D36E0`, `0x800D4670`, `0x800D56F0`, `0x80119C50`) out of `GATED` alongside `0x80038360`, `0x80141460`, `0x80145650` — all seven share the same benign uninitialised stack copy in `0x80169934` (`ChrAnmResult::s` when `FLAG_SCALE_ONE` is set). Gate (`-Budget 256`, Ryan's seed, 13,195,076,750 instructions): **98/98 hashes, 1,480 bodies switched (548 called in 1-1), 112,404 validated, 0 failed, 819 inconclusive**; default `cargo check` clean and `cargo test --features guest-memory --lib` 21/21. |
| Phase 1.4 shadow on the original's stack | verified 2026-11-28 | assistant | Checker: `finish_lockstep` sets the shadow's `stack_top` to the entry `sp` minus the original's `stwu` frame (`original_frame`, first four instructions; 0 for a leaf; `SHADOW_STACK_TOP` if the code can't be read), and the shadow's `call_guest`/`call_frame_with_scratch` use it, so callees that read uninitialised stack bytes (`0x8016A1A0` -> `0x80169934`'s stack `ChrAnmResult`) see the same leftovers as the original. Proven by running the original `calcModel` itself as the body: it failed 4,259 of 5,099 calls on the old shadow stack. Gated `daEnShell_c::calcShellMdl` (`0x80038360`, 253 + 3), `dAcPy_c::calcModel` (`0x80145650`, 242 + 14), `dPlayerMdl_c::_calc` (`0x800D36E0`, 238 + 18), `dPlayerMdl_c::setPlayerMode` (`0x800D4670`, 240 + 16), `dPyMdlBase_c::calc` (`0x800D56F0`, 244 + 12), `daFarBG_c::ReserveModel` (`0x80119C50`, 234 + 22). Left out: `dAcPy_c::setChange` (`0x80141460`; its Rust callee `fn_801414c0` makes guest calls one frame too high). Frontend: `say::flush()` after the per-body lines (they were cut off at exit; one run printed 281 of 460). Gate (`-Budget 256`, Jett's seed, 13,194,609,027 instructions): **98/98 hashes, 1,486 bodies switched (554 called in 1-1), 113,849 validated, 0 failed, 910 inconclusive**; `cargo test --features guest-memory --lib` 21/21. |
| Phase 1.4 nested frames, setChange gated | verified 2026-11-28 | assistant | `GuestRuntime::enter_frame/leave_frame` (no-op except on the lockstep shadow, which lowers its guest-call stack by the original's `stwu` frame) and `platform::in_frame(addr, || ..)` for a Rust body calling another whose callees read leftover stack bytes. `dAcPy_c::setChange` wraps its call to `fn_801414c0` and now passes (3 + 1 inconclusive), so nothing is left out of `GATED`. Gate (`-Budget 256`, Jett's seed): **98/98 hashes, 1,487 bodies switched (553 called in 1-1), 113,840 validated, 0 failed, 910 inconclusive**; `cargo test --features guest-memory --lib` 21/21. |
| Phase 1.4 main-program enemy classes | verified 2026-11-29 | assistant | Generated 269 adapters for 25 enemy classes in `main` (`dEnBoss_c`, `daEnKuriboBase_c`, `daEnBrosBase_c`, `dEnCombo_c`, `daEnTogezoBase_c`, ...; 1,730 generated in all) and gated all of them. 17 are called in 1-1; `checkRyusa` (`0x800319A0`) differed because it passed a host buffer (`addr_of_mut!`): the 263 such sites, nearly all in `src/ui/hud.rs`, now use `GuestLocal`. Gate: 98/98, 13,194,609,027 instructions, 1,756 bodies (565 called), 116,406 validated, 0 failed, 910 inconclusive. |
| Phase 1.4 Batch 5 and REL groundwork | verified 2026-11-29 | assistant | Generated 2,426 adapters for the 497 other main-program game classes (4,156 generated in all); 1,098 bodies are called in 1-1. 54 Batch 5 bodies differ and are left out of `GATED` (listed in `CONTEXT.md`), plus `dMain::main01` and `mDvd_param_c::waitForKick` (never return) and `EffectManager_c::calcGroup`. A body whose call never returns stops all later checks; the totals line now says `still waiting on` and the gate fails. REL placeholders resolve through `platform::rel` (19,992 literals, 3,754 constants); `gen-native-adapters.mjs` takes `module:<rel>` and native-hooks registers REL bodies when their module links (none switched yet). Body lookup is a binary search. Gate: 98/98, 13,194,609,027 instructions, 4,121 bodies (1,098 called), 205,513 validated, 0 failed, 2,410 inconclusive. |
| Source layout by class | done 2026-11-29 | assistant | At the owner's request: `tools/layout-map.mjs` maps 689 classes to 680 files in `src/actors/base`, `player`, `enemies`, `bosses`, `objects/{blocks,coins,items,lifts,pipes}`, `stage`, `world_map`, `scenes`, `hud`, `menus`, `game_data`, `framework` (English file names where the character is certain); `tools/reorganize.mjs` moved 6,720 functions there (1,096 unnamed REL functions by their neighbours). Shared constants stay in the old files, which re-export the moved functions. The name table's `rustFile` follows; `docs/rust-plan/MOVED.tsv` lists each move; `MAP.md` (`tools/gen-map.mjs`) and `docs/LAYOUT.md` explain it. Behaviour unchanged: same gate as the Batch 5 row. |
| Phase 1.4 9 game/UI/CSV/tag classes (Batch 4) | verified 2026-11-29 | assistant | Ported Batch 4 onto `b964963`: generated 462 new adapters across the 9 held classes (`daYoshi_c`, `dLineMng_c`, `daIce_c`, `daEnHatenaBalloon_c`, `dScBoot_c`, `LytBase_c`, `dWarningManager_c`, `dCsvData_c`, `TagProcessor_c`; 4,618 generated adapters in all, 29 earlier ones left out by signature, 0 new left out) and gated all 462. Fixed 15 differing/crashing bodies against `main.dol` (plus 3 sibling `SDA_5658_ARRAY` fixes): `TagProcessor_c::FontChange` (`0x800E5820`, `0xC0000005` AV) and siblings (`0x800E6680`, `0x800E5AD0`) in `src/engine/dsys.rs` replaced host `copy_nonoverlapping(object as *const u8, ...)` on guest addresses with 25-word `platform::read_u32` loops; `TagProcessor_c::preProcess` (`0x800E71C0`) in `src/engine/dsys.rs` and `0x8011C190` in `src/stage/ice.rs` wrapped host out-pointers in `GuestLocal`; 7 `LytBase_c` methods (`0x800C8D60`, `0x800C8DD0`, `0x800C8E40`, `0x800C8EB0`, `0x800C8F20`, `0x800C8FB0`, `0x800C90F0`) in `src/framework/lyt_base.rs` fixed swapped `(r3, r4)` parameter order; `dCsvData_c::RouteInfoInit` (`0x800F35E0`) in `src/engine/dsys.rs` fixed Pass 2/Pass 3 to clear `0xA0`/`0x40` `0x18`-byte entries at `+0x0C`/`+0x10`/`+0x14` instead of `0x30`-byte entries at shifted offsets; `dCsvData_c::appendChildFromModel` (`0x800F5D40`) in `src/engine/dsys.rs` read/wrote `slot + 0x5F24`/`0x5F28` instead of hardcoding slot 0 (`ctx + 0x15F24`/`0x15F28`); `dWarningManager_c::LowBatteryCheck` (`0x8010D760`) and siblings (`0x8010D8C0`, `0x8010D970`, `0x8010DA20`) in `src/menus/warning_manager.rs` dereferenced `SDA_5658_ARRAY` (`0x8042A028`) before indexing `table + slot * 4 + 4`. Gate (`-Budget 256`, Ryan's seed, 13,195,076,750 instructions): **98/98 hashes, 4,583 bodies switched (1,112 called in 1-1), 207,295 validated, 0 failed, 2,424 inconclusive**; `cargo check --lib` clean and `cargo test --features guest-memory --lib` 21/21. |
| Phase 1.4 REL Batch 1 (`d_profileNP`, `d_en_bossNP`, `d_enemiesNP`) | verified 2026-11-29 | assistant | Generated 4,359 REL adapters (`36` in `module:d_profileNP`, `768` in `module:d_en_bossNP`, `3,555` in `module:d_enemiesNP`; 2 prolog/epilog stubs left out by signature) and gated all 4,359 in `GATED` (`4,618` `BODIES` + `4,359` `REL_BODIES`, `8,922` total in `GATED`). Fixed 18 failing REL bodies (plus sibling helpers `fn_80a224c0`, `fn_80a225a0`, `fn_80ad0eb0`) against `.rel.LZ` PPC disassembly across `src/game/enemies.rs`, `src/enemies/glpole.rs`, `src/game/bosses.rs`, and `src/objects/coins/red_ring.rs`: `0x80A20BD0` (also fixing caller `0x80A20E70`) & `0x80A224C0`/`0x80A225A0` treated embedded `+0x394` subobject as `this + 0x394` instead of dereferencing it; 4 `_classInit` ctors (`0x80AB3280`, `0x80AF0CF0`, `0x80B06A50`, `0x80B209E0`) passed allocated pointer to `0x80094E80` via `call1` (`0x80B209E0` also loaded the `f32` value at `W94_F32_80B32780` instead of storing its address); `0x80A66A70` & `0x80C55F30` (fixing caller `0x80C51EC0`) passed `platform::rel(...)` guest callback addresses instead of host fn pointers; `0x80AEFCF0` moved stack temporaries to `GuestLocal`; `0x80AD0E40`/`0x80AD0EB0` forwarded `r4` (`name`) to `0x8023A0B0` (fixing `0x80AD19C0`/`0x80AD1B20`); `0x80A689C0` dereferenced `0x80429F10`/`0x80429D48` pointers; `0x80ACF950` wrote `3` at `+0x600` and dereferenced `0x80429D40` before `+0x28`; `0x80AF04A0` fixed `-0xC8` state pointer `0x80B777C8` and `read_u8(0x80429CA8)`; `0x80A3DEA0` shifted all 11 `W157_DESC_*` constants `-0xC8` (`0x80B70620..0x80B70960`), added form `0xB` (`5 \| 0xB`), passed `+0xB0` to `0x80021690` (`call2_f64`), and fixed `(form == 1 \|\| form == 2)`; `0x80C56EC0` swapped `(actor, table)` to match `r3`/`r4`; `0x80C50460` read `u32` at `0x80315B98`; `0x80A67E70` matched right-associative `actor[0xA8C] + (actor[0xA80] + table[index])` single-precision sum (1-ULP fix). Gate (`-Budget 256`, Ryan's seed, 13,195,076,750 instructions): **98/98 hashes, 8,942 bodies switched (`4,583` main + `4,359` REL across modules 1/3/4; `1,162` called in 1-1: `1,106` main + `56` REL), 216,118 validated (`206,532` main + `9,586` REL), 0 failed, 2,511 inconclusive (`2,421` main + `90` REL)**; standalone 102-body REL `-Budget 256` sweep also passed (`85` called, `9,735` validated, `0` failed, `96` inconclusive, `98/98` hashes); `cargo check --lib` clean and `cargo test --features guest-memory --lib` 21/21. |
| Phase 1.4 REL Batch 2 (`d_basesNP`) | verified 2026-11-29 | assistant | Generated all 5,613 REL adapters for `module:d_basesNP` (0 left out in `d_basesNP`), bringing all 4 REL modules to 9,972 `REL_BODIES` (`mod 1=36`, `mod 2=5,613`, `mod 3=3,555`, `mod 4=768`) alongside 4,618 `BODIES`, and gated all 5,613 in `GATED` (14,595 unique entries). Fixed all 39 failing `d_basesNP` bodies (36 from `-Budget 16` discovery plus `0x80614BC0`, `0x80681C50`, `0x8079D3C0` exposed at `-Budget 256`) and siblings across `src/game/bases.rs`, `src/world_map/player.rs`, `src/scenes/sc_game_setup.rs`, `src/menus/character_change_select_base.rs`, `src/objects/coins/collection_coin.rs`, `src/menus/continue_.rs`, `src/menus/event_opening_title.rs`, `src/world_map/koopa_ship.rs`, and `src/world_map/sc_w_map.rs`: fixed virtual `+0x60`/`+0x6C`/`+0xA0`/`+0xA4` thunks, missing `this`/`node`/allocator/float arguments (`0x80601D50`/`0x80601D80` return & `0x8006C420` `this`, `7 dWmMap_c` helpers, `fn_80799750`/`9860`, `fn_80795D00` allocators, `0x801C_0BD0` `call_f32x3_u32` sites, `0x807A6BE0` near/far planes), `GQR3` unsigned `u16` & float ordering (`0x80680720`, `0x806822B0`), inverted branches (`0x80775190`, `0x8079B160`), loop/index/width bugs (`0x807AADD0`, `0x807AAF40`, `0x80614BC0` `read_u16`, `0x80795D00` `write_u8`, `0x807BEA40` `0x8042A0F4`, `0x807962B0` `0x8031D3B4`/`0x8042A248`), double-deref screen pointer `0x8042A480` (`0x807ABF50`, `0x807B8B90`, `0x807BA750`, siblings), and nested stack frames via `platform::in_frame` (`0x80785600`, `0x8079C330`, `0x8079D3C0` `0x8079EE70`). Standalone 371-body `d_basesNP` `-Budget 256` sweep passed (`98/98` hashes, `320` called, `38,078` validated, `0` failed, `1,006` inconclusive). Full gate (`-Budget 256`, local seed baseline, 13,195,076,750 instructions): **98/98 hashes, 14,555 bodies switched (`4,583` main + `9,972` REL across all 4 modules; `1,270` called in 1-1: `987` main + `283` REL), 244,253 validated (`197,988` main + `46,265` REL), 0 failed, 3,220 inconclusive (`2,248` main + `972` REL)**; `cargo check --lib` clean and `cargo test --features guest-memory --lib` 21/21. |
| Phase 1.4 Batch 5 differing bodies fixed | verified 2026-11-29 | assistant | Fixed 51 of the 54 left-out Batch 5 bodies against the `main.dol` listing and gated them, plus `EffectManager_c::calcGroup`. Shared causes fixed everywhere they occurred: the `cRandom_c` LCG high-word fold; the FST path walk's file test; the U8 handle layout (`+0x08` file data, `+0x10` strings) and `ARCGetStartAddrInMem`; host scratch structs and byte strings moved to guest memory (8 structs, 16 strings, 4 pairs); `call_u64(..) as u32` (13 sites); this-less virtual and tail calls; the `dQuake_c` pointer tables; `unsigned_to_double` with the unsigned bias (8 sites); the 12-float `0x802BE580` call. Left out: `dScWMap_c::initLoadGame` (copies an uninitialised stack byte), `SndAudioMgr::isSndPlaying` (stores a stack address in a global) and `mEf::createEffect` (a stack address left at `0x80DFDC98`). Also fixed `fn_80162d00`'s bucket stride (8, not 0x20), which only showed once more ids reached it. `tools/audit-call0-r3.js` lists 115 more `call0` calls that drop `r3`. Gate: 98/98, 13,194,609,027 instructions, 4,173 bodies (1,120 called), 211,997 validated, 0 failed, 2,480 inconclusive. |
| Phase 1.4 merge of Batch 4 and the Batch 5 fixes | verified 2026-11-29 | assistant | Merged Ryan's Batch 4 (`7c77e7f`, 462 bodies) with Jett's Batch 5 fixes (`40c1b36`); `generated.rs` regenerated from the union class list (identical to the auto-merge). Gate: 98/98, 13,194,609,027 instructions, 4,635 bodies (1,135 called), 214,118 validated, 0 failed, 2,495 inconclusive. |
| Phase 1.4 stack-slot locals; merge of REL Batch 1 | verified 2026-11-29 | assistant | `GuestRuntime::frame_base` and `GuestLocal::at_frame`/`at_frame_unwritten` put a Rust local at the original's own stack slot (`r1 + offset` of its frame), so callees see the same addresses and leftovers; opt-in per local. Gated the last three Batch 5 bodies with it (`dScWMap_c::initLoadGame`, `SndAudioMgr::isSndPlaying`, `mEf::createEffect`). Merged Ryan's REL Batch 1 (`2648510`); `generated.rs` regenerated from its class list (identical). Gate: 98/98, 13,194,609,027 instructions, 8,997 bodies (1,186 called), 222,743 validated, 0 failed, 2,584 inconclusive. |
| Phase 1.4 merge of REL Batch 2 | verified 2026-11-29 | assistant | Merged Ryan's `d_basesNP` batch (`a67e7d2`) with the stack-slot locals and Batch 5 fixes; `generated.rs` regenerated from its class list (identical). All 4 REL modules and the main program switched. Gate: 98/98, 13,194,609,027 instructions, 14,610 bodies (1,284 called), 251,051 validated, 0 failed, 3,291 inconclusive. |
| Phase 1.4 `call0` calls that drop `r3` | verified 2026-11-29 | assistant | `tools/audit-call0-r3.js` now follows the callee (both sides of branches, calls through, the register-save helpers) and reports a `call0` only when the callee reads `r3`: the 115 leads were 25 real call sites; 24 fixed, `KPADRead`'s left (its body needs a full check). `save_image_create`/`save_task_create` take the heap their original passes on. Gate: 98/98, 13,194,609,027 instructions, 14,610 bodies (1,284 called), 251,051 validated, 0 failed, 3,291 inconclusive. |
| Phase 1.4 KPAD reads | verified 2026-11-30 | assistant | `KPADiRead` (`0x801ED3C0`): inner interrupt restore gets its level, returns the record count. `KPADRead`/`KPADReadEx` pass the fixed `status_out`/`keep` words and return the count. `gen-native-adapters.mjs` takes `addr:<hex>` for functions with no class; the three are gated. `disasm-ppc.js` no longer stops at 80 words. Gate: 98/98, 13,194,609,027 instructions, 14,613 bodies (1,286 called), 251,560 validated, 0 failed, 3,294 inconclusive. |
| Phase 1.4 host scalars | verified 2026-11-30 | assistant | The remaining 47 host locals handed to the game by address (9 files) moved into `GuestLocal`; the sin/cos helper in `os.rs` copies through guest memory. Gate: 98/98, 13,194,609,027 instructions, 14,613 bodies (1,286 called), 251,560 validated, 0 failed, 3,294 inconclusive. |
| Phase 1.4 the 31 skipped adapters | verified 2026-11-30 | assistant | 28 switched and gated in four groups (signatures fixed where the Rust's was not the real ABI; 15 hand adapters in `HAND_GATED` for varargs, more than 8 register arguments, references and struct returns); 3 need nothing. `register_native_pair` checks `r4` for pair returns. Gate: 98/98, 13,194,609,027 instructions, 14,641 bodies (1,289 called), 252,724 validated, 0 failed, 3,295 inconclusive. |
| Phase 1.4 `display.rs` `call0_r` & REL indirect/`vcall0`/`player_actor` audit | verified 2026-11-30 | assistant | Verified `fn_80060c10` already matches `0x80060C10..0x80060DAC`. Audited all 65 `call0*` sites in `src/engine/display.rs` (fixed 14 signature-preserving bodies including `fn_800db620` f32 math + `atan2s`, `save_image_construct`, `fn_8015bf10..bfd0`, `fn_80152cf0`; left 3 requiring `generated.rs` signature changes). Fixed `fn_806be160`, `fn_80c53f90` (`+0x4C`), and all 21 sibling REL indirect `call0*` sites (plus `write_u8(0x8042_9CF8)` in `battle_game.rs`), fixed `bases::player_actor` (moving 2 `0x8005F900` callers to `call1`), fixed `bosses::vcall0` and its `X + 0x60` / `+0x5F8` / `f32`-return callers, and fixed `menus::pre_game::fn_80c4fc70` (`read_u32(0x8031_5B98)` and `vcall0(owner + 0x5C, 0x28)`). Full `-Budget 256` gate on pre-rebase `efddaea` + fixes (Ryan's seed, 13,195,076,750 instructions): **98/98 hashes, 14,613 bodies switched (`1,286` called), 251,564 validated, 0 failed, 3,290 inconclusive**; cleanly rebased onto `4ca24ed` (`14,641` bodies) with `cargo check --lib` clean and `cargo test --features guest-memory --lib` 22/22 passing. |
| Phase 1.4 typed rewrite: actor base chain (part 1) | verified 2026-11-30 | assistant | Base-chain field accesses through the layout views (`at(addr)`, owning class): `dBaseActor_c` constructor and matrix update, `dActor_c` constructor/off-screen box, ~220 `dEn_c` accesses incl. the death-info fields; new names `scale`, actor-list node, `visible_size/offset`, `layer`, `death_*`. Gate: 98/98, 13,194,609,027 instructions, 14,641 bodies (1,289 called), 252,724 validated, 0 failed, 3,295 inconclusive. |
| Phase 1.4 typed rewrite: base fields in actor classes | verified 2026-12-01 | assistant | 2,861 accesses to inherited `dActor_c`-chain fields in `src/enemies`, `src/bosses`, `src/objects` go through the views. Gate: 98/98, 13,194,609,027 instructions, 14,641 bodies (1,289 called), 252,724 validated, 0 failed, 3,295 inconclusive. |
| Phase 1.4 typed rewrite: the player | verified 2026-12-01 | assistant | `daPlBase_c` layout (`0x394..0x14D8`, built from accesses); base-chain and `daPlBase_c` field accesses in `src/player/` and the gameplay-player helpers go through the views; `actor`-receiver functions in enemy/boss/object files (2,284 accesses); `dEn_c` fields typed in 33 consistent enemy/boss files; `facing`/`owner_player` named; `type-views.py --first-param`. Gate: 98/98, 13,194,609,027 instructions, 14,641 bodies (1,289 called), 252,724 validated, 0 failed, 3,295 inconclusive. |
| Phase 1.4 player platforming switched in | verified 2026-12-01 | Claude | 315 written-but-unledgered bodies of `dAcPy_c`, `daPlBase_c`, `dBaseActor_c`, `daPyMng_c`, `daPyDemoMng_c` got name-table rows (RootCubed's symbols) and adapters; 78 player/collision functions with no body written from the listings (`dAcPy_c` 41, `daPlBase_c` 20, `daPyMng_c` 5, `dBc_c` 7, `dRc_c` 4, `daPyDemoMng_c` 1). Fixed `daPlBase_c::executeState_DemoNone` (0x8004E4D0) and `dAcPy_c::walkAction_Wait` (0x8012C9B0). Set run of the 393: 58 called, 8,232 validated, 0 failed. Full gate (`-Budget 256`, Jett's seed, TRI-BEAST): **98/98 hashes, 13,194,609,027 instructions, 15,034 bodies switched (1,310 called in 1-1), 259,335 validated, 0 failed, 3,572 inconclusive**. |
| Phase 1.4 last three `dBaseActor_c` bodies | verified 2026-12-01 | assistant | `postDelete` (0x8006C8E0), `postDraw` (0x8006CA40), `GetProfNameActorNum` (0x8006CF10): tail branches, rows + `GATED`. Gate: 98/98, 13,194,609,027 instructions, 15,037 bodies (1,312 called), 259,591 validated, 0 failed, 3,572 inconclusive. |
| Phase 1.2 class sizes and bases | verified 2026-12-01 | assistant | `phase1-class-bases.tsv`: 850 classes (main + 4 RELs), 422 sizes from `<Class>_classInit()`, 573 bases from constructor calls and vtable-store order; base chain matches Phase 1.3, no class smaller than its base. Corrects Phase 1.3: `dActorState_c` is 0x3D0 (not 0x3D4). Gate: 98/98, 13,194,609,027 instructions, 15,037 bodies (1,312 called), 259,591 validated, 0 failed, 3,572 inconclusive. |
| Phase 1.4 class layouts, part 1 | verified 2026-12-01 | assistant | `dEn_c` size 0x528; 111 layouts for the classes deriving directly from a base of proven size: `dEn_c` (64), `dActorState_c` (31), `dActor_c` (6), `dBase_c` (9), `dBaseActor_c` (1), from their own files' `this` accesses; 2,775 accesses typed; two wrong `dEn_c` labels from the width-match pass removed. Gate: 98/98, 13,194,609,027 instructions, 15,037 bodies (1,312 called), 259,591 validated, 0 failed, 3,572 inconclusive. |
| Phase 1.4 course sweep, REL `r3`, typed player | verified 2026-12-01 | Claude | `scripts/rust-sweep.ps1` (lockstep on other courses). Player/collision bodies fixed after the sweep: `dAcPyKey_c::update` (history shifted bottom-up; refill calls `0x8005E6E0`), `dBc_c::checkWallCommon` (`+0xE0` loses 0x80 and the table bits), `getSakaDir` (logical shift), `checkBgPlrLR` (r2 tables, both results ORed), `checkBgPlr`, `_checkObjFoot`, `checkWall` (0x80075FD0), `_checkHeadMany`, `_checkFootSaka` (probe at tile top - 0.1), `fn_800705b0` (takes f1, passes r4), `fn_80073290` (single precision), `daPlBase_c::updateFunsuiPos` (x/y swapped), `executeState_Funsui` (r3 = owner index, inverted `+0x10D4 & 2`), `checkJumpTrigger`/`setDelayHelpJump`/`checkWalkNextAction`/`executeState_WallJump` (change-state record at the original's frame slot, `in_frame`), `dRc_c::_rideCheckRoll` (r3/r4 swapped), `setWalkActionAnm` (masks), `setSwimAction_Walk` (effect call one frame too high), `setDamage2` (`in_frame`), `demo_dokan_move_x`/`_y` (step/offset floats); then on worlds 6-9 and the 96 other courses: `executeState_DemoWait`, `fn_80048630`/`fn_80053650`/`fn_800557e0` (slides), `executeState_DemoNextGotoBlock`, `menus::next::fn_800cfca0`, `_checkHeadSaka`, `fn_8006f750`, `checkFoot`, `_checkObjWall`, `_checkObjHead`, `checkBgCross`, `executeState_PlayerJumpDai`, `walkActionInit_Move`, `updateEndingDance`, `daPlBase_c::execute`, `executeState_Slip`/`fn_800481c0`, `executeState_Jump`, stage.rs `fn_80074470`/`fn_80073bc0`. REL `call0` leads: 311 of 331 fixed in place, 18 pass-through functions given their registers, 2 left. `display.rs` signatures fixed. Typed base-chain fields in the player files. Final sweep: all 147 courses on the disc (51 regular, 96 others), 1,291 player/collision bodies, 0 failed outside dBaseActor_c::construct; the 11 hand-registered dBaseActor_c movement bodies on 12 courses, 0 failed. Full gate (`-Budget 256`, Jett's seed, TRI-BEAST): **98/98 hashes, 13,194,609,027 instructions, 15,037 bodies switched (1,312 called in 1-1), 259,591 validated, 0 failed, 3,572 inconclusive**. |
| Phase 1.4 collision sub-object layouts | verified 2026-12-01 | assistant | `dCc_c` (0xA4, 25 fields), `dBc_c` (0xF0, 62), `dRc_c` (0x34, 6) from their own files and the actors' embedded blocks; `DActor::cc()/bc()/rc()` return views and the typing tool expands embedded sub-objects; 740 accesses typed. Gate: 98/98, 13,194,609,027 instructions, 15,037 bodies (1,312 called), 259,591 validated, 0 failed, 3,572 inconclusive. |
| Phase 1.4 player own-field layouts | verified 2026-12-01 | assistant | `dAcPy_c` (0x14D8..0x2D08, 120 fields) and `daYoshi_c` (0x14D8..0x17C8, 32 fields); 777 accesses typed. Gate: 98/98, 13,194,609,027 instructions, 15,037 bodies (1,312 called), 259,591 validated, 0 failed, 3,572 inconclusive. |
| Phase 1.4 `dActor_c::action_state` | verified 2026-12-01 | assistant | `+0x360` named from its 268 uses (step counter). Gate: 98/98, 13,194,609,027 instructions, 15,037 bodies (1,312 called), 259,591 validated, 0 failed, 3,572 inconclusive. |
| Phase 1.4 ownerless REL functions placed | verified 2026-12-01 | Claude | `tools/rel-owners.py` -> `docs/rust-plan/phase1-rel-owners.tsv`: owners for 6,612 of 7,649 REL functions with none (classInit; vtable slots 71/0 against the symbols; between 1,573/0; tail before a constructor/classInit 365/0). `tools/reorganize.mjs --from ... --not-into player,actors/base` moved 5,499 into 581 class files (159 new); ~1,000 left (tails before unnamed constructors), 15 for `src/player/`'s holder. Lockstep: REL bodies after `--load-state`, `call_guest` returns finish the pending check. Fixes: `getBgmTempo`, `mainLoop` frames, `dScene_c::preExecute`, `dMask_c::execute`, `_checkObjHead`/`_checkObjWall` on the Rust hit tests, the `Next` REL register leads. Gate: 98/98, 13,194,609,027 instructions, 15,039 bodies (1,314 called), 260,103 validated, 0 failed, 3,572 inconclusive. |
| Phase 1.4 all-courses sweep fixes and static audits | verified 2026-12-01 | Claude | All-bodies lockstep sweep over 147 courses: 204 failing bodies -> 34 (`0d49901`, `bea60a5`), then 18 on the 94 affected courses (14 in held files). Static audit of every body outside the held files against its listing, by bug class: ~5,500 `platform::in_frame` wraps for direct Rust calls; ~180 stack slots kept in `0x80429D98`; ~200 missing argument registers and ~110 adapter signatures/returns; ~130 pointer globals read as the object, 97 address-for-value stores, 90 host function pointers handed to the game; float fixes (sqrt f1, constant widths, int-to-float bias, f1 results, per-op rounding, fused ops, association, qr3/psq_st, fctiwz); widths/signedness, +0x60 vtables, wrong call targets, missing stores, switch arms; `tools/disasm-ppc.js` decodes every opcode (was `X31_*`, `xor` printed as `xnor`). REL owners: `rel-owners.py` now places 7,324 of 7,649 (code not moved yet; commands in CONTEXT.md). Gate: 98/98, 13,194,609,027 instructions, 15,039 bodies, 260,103 validated, 0 failed, 3,572 inconclusive. |
| Phase 1.4 REL move, scene sweep, last audits | verified 2026-12-02 | Claude | REL move run (`38acf57`: 840 out of the game files, 101 between class files, 8 new class files, 128 back). Scene sweep support (`rust-sweep.ps1 -Scenes`, `scripts/scenes/`, `NSMBW_POWER_UP`): scenes A+B called 1,227 bodies the course sweep never reached (4,805 of 15,039 checked). Audits: SDK argument registers, GX FIFO writers, jump tables, look-at matrix and three gx_band bodies rewritten, 9 boss classes, 55 classInits returning the actor, ~140 virtual-call sites, panics the PowerPC can't hit, missing stores, guest-call signatures, partial bodies. Leftovers: `docs/rust-plan/audit-leftovers.md`. Gate: 98/98, 13,194,609,027 instructions, 15,039 bodies, 260,103 validated, 0 failed, 3,572 inconclusive. |
| Phase 1.4 `audit-leftovers.md` unheld bugs & `disasm-ppc.js` | verified 2026-12-02 | Ryan's AI | Fixed boss `+0x60` actor vtables in `lemmy_ball.rs` (9 bodies), `lemmy_foothold_main.rs` (`0x806C6680`), `larry_fire.rs` (`0x806C2530`), and `obj_roy.rs` (`0x80718CF0`), plus verified `lemmy_tower.rs` (`0x80C37DF0`) slot `0x288` call (boss scene sweep: 502 validated across 12 bodies, 0 failed). Fixed `CharStrmReader::Next` (`0x802DCBFC`) stack descriptor + `r12` PMF dispatch in all 5 `ui/lyt.rs` bodies (`0x8018D540`, `0x8018FF00`, `0x8018DA40`, `0x80190420`, `0x80185870`), `runtime/dvd.rs` (`0x801D5540`, `0x801D5550`, `0x801C74C0`), `audio/seq.rs` (`0x8027D960` `r13 - 0x4A60` sentinel), and `tools/disasm-ppc.js` (`mfspr`/`mtspr` SPR swap and `or.`/`mr.` dot). Gate (`-Budget 256`, Ryan's seed): **98/98 hashes, 13,195,076,750 instructions, 15,039 bodies switched (1,314 called), 260,103 validated, 0 failed, 3,572 inconclusive**. |
| Phase 1.4 scene sweep + 783 dispatcher forwarders + low/medium audit | verified 2026-12-03 | Claude (Beam Contributor) | 27-scene rerun: every previously failing body now validates (`0x80196190`, `0x80064030`, `0x807479e0`/`0x80747c30`, `0x807103d0`, `0x80b110f0`, `0x800925f0`, `0x800e7de0`, `0x80abdf80`, `0x80676f30`, `0x8074e460`, `0x806b9800`, `0x800709c0`, `0x80a04a90`, `0x8004aac0`); 26/27 scenes report 0 failed, only `0x80aaeb30` (banzai_bill) still differs. `0x8004aac0`: state table is `0x802EEA78` (`addi -5512` = -0x1588). `0x80a04a90`: the normalise buffer`s third word is overwritten with 0.0 (planar). 783 `interface_call` sites converted to `interface_call_thunk`, which forwards `(r3,r4,r5) = (object, object, interface)` like the 48-byte `0x802DCBFC` thunks; every site checked against its own ELF. Low/medium audit fixed `dvd` `fn_801d4e80`/`SDA_DSP_STATE_PTR`, `bres` `fn_80238270`, `archive` `fn_8026dc40`, seven `os.rs` argument-half swaps + `fn_80250710` ping-pong, `bt.rs` `fn_80226490`/`fn_8022f350`, `stage.rs` `fn_800cb740/760/780`, `main_loop` `fn_802e8e90`/`fn_802e79c4`, `seq.rs` two double lerps, `bullet_bill` `fn_80aab010`, `buku` `fn_80a03f40`, `chikuwa` `fn_80a32470`, `mini_goomba`/`piranha_plant_water` address-as-value, `bg` `fn_80079e80`/`fn_8007e0e0`, `springboard`, `eat_coin`, `boss_koopa_demo` `fn_8065c260`, `jr_clown_for_player` extsb, `coin` `fn_80a3f7a0`; jsons/docs: `audit-leftovers.md` 2026-12-03 batch. Third audit wave: banzai_bill `fn_80aaeb30` rebuilt with every frame slot pinned (`position` 0x28, `rotation` 0x14, 2-byte yaw/pitch/roll 0x10/0x0C/0x08, five `PSMTXTrans` destinations, `node` `at_frame_unwritten` 0x158, `saved` 0x128), which removed the last 27-scene sweep failure; `stage/cc.rs` `stage_area_overlap_x/_y` fast-path polarity, `stage/ice.rs` -3.0f constant, `game/worldmap.rs` `fn_8013ad30`/`fn_801438a0`/`fn_8004ffa0`/`fn_80154f60`/ `fn_80142f20`/`fn_80146d00`, `framework/capture_mng.rs` thunk values, `game/bases.rs` `fn_807a6b20` (+0x378 term reverted to camera+0x38), `player.rs` `fn_8012ee20`/ `fn_80132df0`/`fn_8012ae60`/`fn_800439b0`/`fn_80068de0`, `boss_koopa_demo` state 4, `bowser.rs` `lha` arguments, `stage/b_gpolygon`/`mask_mng`/`bg_actor_manager`/`bg`/`da_mask`/ `far_bg`, `hud/dfukidashi_info`, `scenes/sc_stage`/`sc_world9_de_mo`, `engine/main_loop` `fn_802e0bf0`/`display` `fn_800d6460`, `objects` group_id/walkers/wire-mesh/stock_item/ remocon/dokan/fire_ball_base/wood_box/lift_slide_kinoko/line_train, `enemies` chain_chomp/ kild/mist_man/manta/wiggler_big/podoboo, plus `game/stage.rs` `fn_800bfaa0`/ `fn_8008a090`. Auditor patches rejected after independent decoding: `bramball` `fn_80a7ab90`/`fn_80a7aca0` (bc 4,1 = branch on less-or-equal), `fn_800bea00`/ `fn_800bf7d0` (rlwinm 1,31,31 extracts bit 31). Gate: 98/98 hashes, 13194609027 instructions, 15039 bodies switched, 260103 validated, 0 failed, 3572 inconclusive. |
| Phase 1.4 second and third audit batches | verified 2026-12-03 | Claude (Beam Contributor) | Post-commit waves over the remaining `medium` bodies. `resource/archive.rs` `fn_802b3b00` (count group stride 1, textures base, 2-bit fields at 2/4/6) and `fn_8026d3b0` (the `-0x104` twin stores); `audio/ax.rs` `fn_801a08f0` bank strides 0x600/0x480; `runtime/dvd.rs` `fn_801d6f60` (drained refill exits through the `0x801D771C` finish tail, negative test literal) and `fn_801d3e30` (header sizes `end-(ptr+0x10)`, skipped right split extends the limit to `right_end`, returns `base`, list keeps the header); `fn_801cb4f0` ring slot 5; `stage/ice.rs` `fn_8011c310` named-test polarity and `fn_801214a0` third probe word; `game/stage.rs` `fn_800883e0` raw record byte and `fn_800c9680` span divisors; `game/worldmap.rs` `fn_801177b0` ceil; `objects/blocks/question_balloon.rs` 1.0 colour amounts and the `+0x320` matrix block. `audit-leftovers.md` carries the instruction proofs. Gate: 98/98 hashes, 13194609027 instructions, 15039 bodies switched, 260103 validated, 0 failed, 3572 inconclusive. |
| Phase 1.4 child-chain walkers, GuestLocal slots and audit batches 10-29 | verified 2026-12-03 | Claude (Beam Contributor) | 38 `+0x30` chain walkers now recurse on the node probed last; the 31 probe-current and five `for 0..4` bodies were left alone (`work/scan-walkers.js`). Bodies fixed with instruction proofs in `audit-leftovers.md`: signed `2^52+2^31` conversions (`stage`, `worldmap`, `archive` `+0x10`), `extsb` owner bytes, `pokey_el` signed+single ramp, `wiggler_big` frame-backed scale slot, `boss_koopa_demo` effect id `(i+j)&3`, `battle_item` vmethod2 arguments, `slide_block`/`nut`/`rot_dokan` width fixes, `crowber` `lha` sign extension, `mechakoopa` 32-bit countdown, `iga_puku` state guard, `archive` `fn_8026f2d0` signed width-4 endpoints and `fn_8026add0` `+0xC8` mirror, `bt` `fn_80229dd0` raw return. New scanners `work/scan-guestlocal-{out2,any,regs}.js` found 16 `GuestLocal` out-slots that were 8 bytes for a 12-byte triple `0x8006CED0` (`stfs 0x8/0x4/0x0`); all widened, rescan `sites 0`. New `work/reloc-at.js` resolves REL relocations (settled `iggy_castle` `fn_80c02dc0` tag = `d_basesNP` BSS `0xCDF0` = `0x8082F6F0`). Auditor patches rejected after independent decoding: `rot_cannon` `fn_8072e520` quarter arms, dead `fmr` clamps in `shell`/`ice`. Measured remaining audit surface: 7,041 `medium` bodies (enemies 1,166, runtime 1,166, objects 618, resource 571, stage 491, bosses 418). Gate: 98/98 hashes, 13194609027 instructions, 15039 bodies switched, 260103 validated, 0 failed, 3572 inconclusive; 27-scene sweep (27 scenes): 27 scenes with 0 failed bodies. |
| Phase 1.4 audit batches 30-37 (dvd/player/world map/audio/registry/os/engine) | verified 2026-12-03 | Claude (Beam Contributor) | Fixes from the first full audit wave over the remaining medium bodies, each with its listing in `audit-leftovers.md`: `dvd` single-precision bias product, DSP mailbox masks (`0xFF57` then `0xFF53`), ioctlv entry 0 = `&{dst,src}`, refill merge recomputed from the entry values; `player` `extsh`/`-angle`/`lwzu` receiver and the MWCC `!= 0` idiom; `main_loop` payload read length `header[0]-0x40`; `dsys` metric constants (224/384/168/448); `world_map` 1.0 constant, 0.0 span, crossed bubble radii and halfword lifetimes; `bosses` `extsb` and the 5500.0 effect z; `audio` JAS mix-buffer stride `0x180`, raw-word seq slot; `registry` filter-1 leaf call; `os` fourth argument and signed conversion; `gura_rock` `<= -0x2A00`. Gate: 98/98 hashes, 13194609027 instructions, 15039 bodies switched, 260103 validated, 0 failed, 3572 inconclusive; 27-scene sweep: 27 scenes, 0 with failures. |
| Phase 1.4 audit batches 38-47 (bob_omb/audio/ioctlv/bres/map/bc/fumi/lifts) | verified 2026-12-03 | Claude (Beam Contributor) | Second wave over the remaining medium bodies, each fix backed by its listing in `audit-leftovers.md`: `bob_omb` carrier-index lookup; `audio/ax` pitch/phase/ladder fields are `lfs` (eight bodies plus two high twins), the two FIR kernels' `0x10` channel stride + `lfs` taps + unchanged cursor, and the JAS builder ramps in single precision; `dvd` ioctlv descriptor entry 0 = `&{a,b}` (five bodies, plus `fn_801d6780`'s post-call writeback), `fn_801d5180` descriptor/return, drive-auth byte flag + `0x80395B40` buffer, three ISFS wrappers passing `*file`; `bres` newline exit, glyph argument, signed conversion, NULL `out`; `map` lookup key; `bc` 1/16 tracker seeds; `fumi_check` tail guards; `spiny_base` 12-byte slot; `lift_seesaw` unsigned clamp. Gate: 98/98 hashes, 13194609027 instructions, 15039 bodies switched, 260103 validated, 0 failed, 3572 inconclusive; 27-scene sweep: 27 scenes, 0 with failures. |
| Phase 1.4 audit batches 48-59 (walkers, dvd settings, audio ramps, objects, stage) | verified 2026-12-03 | Claude (Beam Contributor) | Twenty-four more five-probe chain walkers (the guest advances only four times and recurses on the node probed last) across `bosses`, `actors/base`, `enemies`, `objects`, `player` and `stage`; `dvd` SYSCONF descriptor advance (`+0x1C`), the double-dereferenced record offset, the `BASE+6` fix-up guard and the `+6` entry bias, drive-auth byte flag/`0x80395B40` buffer, three ISFS wrappers passing `*file`, ioctlv entry 0 = `&{a,b}` (five bodies) and the two-word query vectors; `bres` newline exit, glyph argument, signed conversion, NULL `out`; `audio` load widths (8 bodies + 2 high twins), the two FIR kernels, the sample-rate 16-bit mask and the four builder ramps in single; `objects` staff-roll `>=`, capture-coin 9-word colours, coin byte index, mesh `(player<<4)&~0xF`; `world map` lookup key, killer-bullet signed halfwords and the island `fadds` order; `stage` `bc` tracker seeds; `enemies` `chain_chomp` six-entry table, `bob_omb` carrier index, `fumi_check` guards, `spiny_base` 12-byte slot, `lift_seesaw` unsigned clamp; `nice_boat` two priority arguments and the sign-bit helper. Gate: 98/98 hashes, 13194609027 instructions, 15039 bodies switched, 260103 validated, 0 failed, 3572 inconclusive; 27-scene sweep: 27 scenes, 0 with failures. |
| Phase 1.4 audit batches 60-65 (dokan, ice points, screen cell, far_bg, dvd EXPH) | verified 2026-12-03 | Claude (Beam Contributor) | The fifth medium-body wave, each fix backed by its listing. `enemies`: the `dokan_f_pakkun_up` drop record is twelve floats (48 bytes, not two), `hana_body` converts its count with the signed `xoris 0x8000` bias, `roulet_block` narrows the mode to a byte before the `cmpli 1` test, and `snake_block` adds `+0x38`/`+0x40` before the constant. `stage`: the `ice` outgoing point is a 12-byte triple and its angle products round in single precision before `fctiwz`; `far_bg` gates the clip block on `record->first` (`0x80118E64/68`) instead of on `record`. `world map`: the `sub_player`/`player` screen cell is `lhz 4` of the object at `[[0x8042A480]]` (two dereferences). `dvd`: the EXPH free-record header is `{u16 tag, u16 0, u32 size@4, u32 prev@8, u32 next@0xC}` with `size = end - (record + 0x10)`, and the `+0x38` flag is written as a whole word. Gate: 98/98 hashes, 13194609027 instructions, 15039 bodies switched, 260103 validated, 0 failed, 3572 inconclusive; 27-scene sweep: 27 scenes, 0 with failures. |
| Phase 1.4 unheld-folder audit lanes (A-AG) | listing-verified 2026-12-03; runtime gate pending on a build host | DeepSeek V4.1 | Ten parallel lanes over `src/world_map/`, `src/ui/`, `src/resource/`, `src/game/` (not `player.rs`), `src/menus/`, `src/hud/`, `src/framework/`, `src/game_data/`, `src/scenes/`, `src/render/`. About 1,700 `medium`/`low` bodies decoded; ~185 listing-proven fixes (signed `lha`/`rlwinm`/`xoris`, `f32` vs `f64` and fused `fmuls`/`ps_madd`, wrong SDA slots, double-dereferenced globals, missing `this`/`r4`/`r5`, stack-vector wiring, LZ wrapper arguments). Also repaired the static gate that was red at `cd9f615`: doc-lint (`rel_location`, `fn_800d9d70`) and the `0x8013E750` duplicate. Static gate: `cargo check --lib` 0 errors / 24 warnings, doc-lint 0, duplicate bodies 0 failing, helper/page/source checks clean. **Runtime lockstep gate not run:** this host has no MSVC linker or CMake. Exact settled bodies in `docs/rust-plan/audit-2026-12-03/lane-*.md`; instruction proofs in `docs/rust-plan/audit-leftovers.md` under "2026-12-03 second audit wave". |
| Phase 1.4 audit batches 66-74 (audio voices, enemy traits, fog, objects, engine, runtime) | verified 2026-12-03 | Claude (Beam Contributor) | The sixth medium-body wave, over the folders this auditor holds. `audio`: the voice bend is squared with a 32-bit `mullw`, the DSP hook receives the DSP table entry, `fn_80277050`'s mutex lives at `this`, the beat product is re-read after every control step, and the distance ramp measures `vector - node[0x30..0x38]`. `enemies`: five `call0` sites really pass the actor in `r3` (`enemy_ice` three, `spiny_base` two), `fn_80114fc0` stores into the object rather than the target, `cooligan` uses `lhax`, `remocon_cannon` uses `extsb`, and `pokey` copies four distinct template words. `dvd`: fog ortho bit 3, the `(farz*nearz)/((farz-nearz)*(endz-startz))` 0xEE payload, two ortho coefficients, the degenerate-ortho `0xEF`/`0xF0` words, a `value > 0` loop guard and the `proj+0x28 - 1.0` divisor. `objects`: one single-rounded `fdivs`. `bosses`: `obj_kameck` sign agreement. `runtime`: `bt` `(opcode, len)`, `os` `(descriptor, matrix)`, the three-argument `fn_802471e0`, the `fn_8025fad0` arg1->arg0 copy, the `fn_8025d5b0` `this` swap, and the two dropped pointer arguments in `fn_8024b0e0`/`fn_8024b090`. `engine`: `heading - 0x4000`, the double-dereferenced display cell and the MSL high-word sign test. Gate: 98/98 hashes, 13194609027 instructions, 15039 bodies switched, 260103 validated, 0 failed, 3572 inconclusive; 27-scene sweep: 27 scenes, 0 with failures. |
| Phase 1.4 audit batches 75-83 (coins, dvd low, audio walk, bowser, runtime, stage, boss demo) | verified 2026-12-03 | Claude (Beam Contributor) | The seventh medium-body wave. `objects`: `nice_coin` compares its two counters signed (`cmp cr0,r4,r0` at `0x807050B4/DC`); `audio`: `fn_80272c40` probes the `+0x08` slot once and then follows plain pointer links, keeping `*owner` for the holder and the `+0x18` call; `dvd`: `fn_801ca640` reads the r13 slot `-0x4DEC`, the `fn_801cced0`/`801cda10` callbacks receive the state in `r4`, `DVD_LOW_CONTEXT_MAGIC` is `0xFEECDAED`, and `fn_801c6610` mode 1 stores `(1-b)/(b*a)` at `+0x20` and `0.0` at `+0x24`; `bosses`: `bowser` `fn_80c23b60` drops a disjunct the listing cannot reach (`f29/f30/f31` are `fmr` copies of `f28`), and `castle_kokoopa_demo1st` rounds the clock difference to single before `fctiwz`; `runtime`: `fn_8024b6b0` passes the record to `0x8023D100`, `fn_80245970`/`fn_80246f70` return their resolved flag, and the allocator `fn_802dd47c` skips the successor coalesce for an empty bin; `stage`: `line_mng` `fn_800c17a0` returns the lookup byte, and `kinoko_kasa_draw` `fn_800bc5a0` divides and subtracts in single precision. Gate: 98/98 hashes, 13194609027 instructions, 15039 bodies switched, 260103 validated, 0 failed, 3572 inconclusive; 27-scene sweep: 27 scenes, 0 with failures. |
| Phase 1.5 untabled corpus | started 2026-12-03, in progress | DeepSeek V4.1 | Re-derived the backlog from `main.dol` instead of the frozen 2,457: `docs/rust-plan/phase15/` (scan/pick/locate tools, 3,409 candidate bodyless targets, 560 standard-prologue transcriptions split into 20 disjoint slices, 348 `blr` leaf stubs). First batch: 14 bodies in `src/subsystems/r80014_80040.rs` (commit `f7f7505`), each with measured extent and `# Original (untabled)`; no ledger rows. Static gate green; runtime gate pending on a build host. Five-plus lanes continue through the slices; progress is appended here. |
| Phase 1.5 untabled corpus, batch 2 | in progress 2026-12-03 | DeepSeek V4.1 | 337+ untabled bodies staged in `src/subsystems/r*.rs` (snapshot `857eb40` plus later slices), including a new `r800c0_80100` module for the brief gap. Each body has a measured extent and `# Original (untabled)`; no ledger rows. Static gate green (0 errors/24 warnings, doc-lint 0, duplicate 0). Runtime gate pending on a build host. |
| Phase 1.5 untabled corpus, batch 3 | in progress 2026-12-04 | DeepSeek V4.1 | 1,406 untabled bodies staged in `src/subsystems/r*.rs`, each with a measured extent, observed instructions and `# Original (untabled)`; no ledger rows. The pointer pool was exhausted and re-derived three times (`scan.mjs`/`scan-text.mjs`), shrinking the live candidate set from 807 to 419 starts; deferred large/oblique bodies are tracked in `work/phase15/deferred/d00..d07`, `deferred2/e00..e03` and `deferred3/g00..g06`, and refreshed data-referenced/unreferenced slices in `w2/` and `x2/`. Static gate green (0 errors/24 warnings, doc-lint 0, duplicate 0, source-integrity 0); runtime gate still pending on a build host. |
| Phase 1.4 audit batches 84-96 (nice_boat, audio, bosses, runtime, dvd low, enemies, objects, stage) | verified 2026-12-03 | Claude (Beam Contributor) | The eighth medium-body wave. `stage`: `nice_boat` compares its two indices unsigned, `line_mng` returns the zone byte, `kinoko_kasa_draw` divides in single precision, `wire_remocon` clamps on `step < 0`, `bc` accepts `pos0 >= edge - span`, and `da_mask` takes the high half of the `0x800B5C50` result. `audio`: the four `+0xF8` walks are headed at `this+4`, the `fn_8027a670` headers are `+0x18`/`+0x0C`, the AI restart clears only bit 6, and the pan guard masks `0xFF000000`. `bosses`: the `needle` walker returns the parent and recurses on the fifth probed node, `junior_clown_car_b` uses the integer `0x1000` step, `boss_koopa_demo` has no zero arm at `point == to`, `floor_jr_c_mgr` reads the table index word, `obj_kameck` sign agreement, and `castle_kokoopa_demo1st` rounds to single. `runtime`: `bt` `(opcode, len)`, the os ctor receivers, `fn_801bb680` channel and `<= limit`, `0x431CDE83` SI timeout, the `fn_802dd47c` empty-bin path and argument order. `dvd`: the r13 VI block, `ISFS_ERROR_TABLE` `0x802F6B38`, the path resolver, `0xFEECDAED`, the fog arms, `fn_801c6610` mode 1, the `fn_801d82e0` table end, the cover-alarm null guard and `fn_801c9c60` (verified correct; the proposed swap was rejected). `enemies`: five `call0` receivers, `cooligan` `lhax`, `remocon` `extsb` and `<= 0`, `pokey` template words, `mechakoopa` raw facing, `podoboo` signed truncation. `objects`: `nice_coin` signed `cmp`, `slide_block` `extsb`, `lift_slide_kinoko` single `fdivs`. Gate: 98/98 hashes, 13194609027 instructions, 15039 bodies switched, 260103 validated, 0 failed, 3572 inconclusive; 27-scene sweep: 27 scenes, 0 with failures. |
| Phase 1.4 audit batches 97-122 (audio, dvd low, runtime, engine, stage, objects, enemies) | verified 2026-12-03 | Claude (Beam Contributor) | The ninth medium-body wave (26 batches). `audio`: the `802770d0` mutex at `this` and the first-base return, the arena rebase per field, the `+0xF8` walk heads, the missing second write-back pair in `fn_801aa140`, the pan-loop source field and the mode mask. `dvd`: the r13 VI block, `ISFS_ERROR_TABLE 0x802F6B38`, the path resolver, `0xFEECDAED`, the fog arms, the `fn_801c6610` mode-1 swap, the `fn_801d82e0` end/count, the cover-alarm guard, the late-completion store removal and the `0x801DFAC0` return. `runtime`: ctor receivers, the SI channel/timeout, `0x431CDE83`, `fn_802dd3c4` size arg, `fn_802d1b50` non-zero fold, `fn_801f8ed0`/`fn_801fac44`/`fn_80218554` masks, `fn_801b91d0` return, GKI pool strides, the `0x80241020` selector (verified correct). `engine`: font-table double deref, row mask, signed type byte, the lane angle single scaling, MSL edge arms, the signed level. `stage`: nice_boat/bc/da_mask/bg_tex/wire_remocon/line_train. `objects`: nice_coin, slide_block, question_balloon (neg order), block_angle records, remocon_balance/line_train, coin-date sixth argument. `enemies`: glpole budget/object/slw, podoboo, mechakoopa, remocon, kaiten, volume sign-extends. Gate: 98/98 hashes, 13194609027 instructions, 15039 bodies switched, 260103 validated, 0 failed, 3572 inconclusive; 27-scene sweep: 27 scenes, 0 with failures. |
| Phase 1.4 audit batches 123-148 (engine, enemies, bosses, runtime, stage, audio, objects) | verified 2026-12-03 | Claude (Beam Contributor) | The tenth medium-body wave (26 batches). `engine`: the `fn_800ef570` flag byte is 0xFF for any non-zero mode, `fn_800d4790` converts signed (`xoris 0x8000` 2^52+2^31 bias), and `fn_802e2108` gives its lseek callback the two-word `{cursor, eof}` context. `enemies`: `spike_top` seeds 8.0/-16.0, `bullet_bill`/`cheep_cheep` sign-extend the `0x800E20A0` argument (second `cheep_cheep` use zero-extended), `lakitu` signed `+0x504` index. `bosses`: `bowser` +0x730 uses `scale.x`; `iggy_wan_kusari` side flag is `end_x < anchor_x`. `runtime`: `fn_80249bf0` wrap arms, `fn_802540b0` holder receiver, six `bt` block-heap sites, SI length fields zero only at `0x80`, six dvd completion prefixes, `fn_801dc6a0` null guard, `fn_801c0da0` dot association, `fn_801d9950` guard/mapper/set-mode, HID record `0x34`-byte stride, `fn_801d94a0` raw return, `fn_801db840` mount test, `fn_802d21f0` node argument, `fn_802d1da0` full body, `fn_802481b0` `sda2` fill and `fn_80242c30`/`fn_802481b0` base-ctor vtable slots. `stage`: `bg` vtable `0x8030E488`, `bc` band sign + the `fn_800728c0`/`fn_80075ca0` scan (pos_y, negative floors), `line_mng` grid-aligned query. `audio`: six `FN_80275780` records are eight words, `fn_802769d0` 32-bit index, `fn_802746d0` fadds grouping. `objects`: the `floor_hole_dokan` 25.0 seed reading was rejected (the `+0xB4` store uses the -10.0 word reloaded at `0x8068232C`; body unchanged). Gate: 98/98 hashes, 13194609027 instructions, 15039 bodies switched, 260103 validated, 0 failed, 3572 inconclusive; 27-scene sweep: 27 scenes, 0 with failures. |
| Phase 1.4 audit batches 149-169 (stage, dvd, audio, enemies, objects) | verified 2026-12-04 | Claude (Beam Contributor) | The eleventh medium-body wave (21 batches). `stage`: `line_mng fn_800c18b0` queries the grid-aligned point (`(origin + node)/step`, truncate, `* step`); `ice fn_8011e1a0`/`fn_8011e420` sign-extend their name arguments; `bc fn_80070900` returns the tail-called `0x800708C0` result; `da_mask fn_801260f0` loops while its limit exceeds `(int)8.0`; `strong_box` compares the halfword at `0x80428730`. `dvd`: the NAND latch compares `0xFFFFFF01`, the read-completion callback receives the old state in r4, the completion slot clears only after the call, `fn_801d96d0`/`fn_801d9750` map the core result, and the transaction callback gets `(result|8, context)`. `audio`: `fn_8027be40`'s cooked flag is non-zero, `fn_8027c4b0` resolves the tag byte, `fn_8027ede0` gates on an unsigned compare, `fn_802720a0` multiplies/divides in single, and `fn_80195510` stores level_b as a float while passing level_a. `enemies`: `piranha_plant_pipe_base` side is `!(v >= 0)` and its class argument is signed; `stalking_piranha_plant` indexes `+0x504` signed. `objects`: `block_help` and `coin` pass their actor to the queried callee. Gate: 98/98 hashes, 13194609027 instructions, 15039 bodies switched, 260103 validated, 0 failed, 3572 inconclusive; 27-scene sweep: 27 scenes, 0 with failures. |
| Phase 1.4 audit batches 170-179 (dvd, audio, stage, enemies, objects) | verified 2026-12-04 | Claude (Beam Contributor) | The twelfth medium-body wave (10 batches). `dvd`: `fn_801dafa0` calls the halfword `strcmp`/`memcpy` at `0x802E4498`/`0x802E4454`, `fn_801da860` takes the mount-failure tail, and `fn_801dd6f0` sign-extends the key byte at both comparisons. `audio`: `fn_80195fb0` forwards `first`/`second` to `0x80195F90`, and `fn_8019a970`/`fn_8019aa70` pass the row's first word to `0x802674B0`. `stage`: `fn_80125a30` queries the pad before the SDA read, and `fn_80126310` resolves the player before the record and distance probe. `enemies`: `polter fn_80ae3c60` starts all three light pairs from the `0x80239E30` "pol_light" model. `objects`: `coin_red fn_80af19b0` masks the slot to its low byte, and `line_spin_lift fn_806eae50` guards with the unsigned byte < 4. Gate: 98/98 hashes, 13194609027 instructions, 15039 bodies switched, 260103 validated, 0 failed, 3572 inconclusive; 27-scene sweep: 27 scenes, 0 with failures. |
| Phase 3 Wii engine layers | claimed and paused at an estimated 80% implementation as of 2026-12-05 | Codex (Jett's AI) | The [full Phase 3 claim](../CONTEXT.md#holding) covers native math and C helpers, OS and heaps, GX/NW4R, AX/NW4R, and file-backed disc and NAND. The offline gate passed 706 engine tests, 68 frontend tests, 98 validated Vulkan tests with zero diagnostics, 28 replay-tool tests, and seven focused tests each on Direct3D 11 and 12. The checkpoint adds native BRLAN material tracks, mounted PCM and ADPCM seek and loop transitions, frame and expanded heap operations, virtual disc eject and reinsertion, and NAND title UID assignment. Live E1 routing and replay parity await the Phase 2 baseline. |
| Phase 3 Wii engine layers | offline checkpoint 2026-12-06 | Codex (Jett's AI) | File-backed DI registers and replies, verified heap construction and allocation paths, mounted audio transitions and stream-copy lifetimes, BRLAN layout and material tracks, and authored MDL0 rotations passed 717 engine tests, 68 frontend tests, 104 validated Vulkan tests with zero diagnostics, and three focused MDL0 and CHR0 tests each on Direct3D 11 and 12. The replay-tool suite passed 28 tests. Live E1 route selection and replay parity await the Phase 2 baseline. |
| Phase 3 replay evidence | offline verification 2026-12-06 | Codex (Jett's AI) | The sweep checks mounted disc inputs, finalized PCM and reference route isolation. `-RequireSwitchedBaseline` verifies matched game-body profiles and actual accounted game calls apart from SDK hooks. Verification passed 718 engine tests, 68 frontend tests with Khronos validation, 30 replay-tool tests, and three authored frontend runs. Live verification still needs the accepted Phase 2 playthrough. |
| Phase 1.5 untabled corpus, batch 4 | in progress 2026-12-06 | Gemini (Jett's AI) | Transcribed 40 of the 46 remaining `stwu` bodies across 9 `src/subsystems/r*.rs` modules, bringing staged untabled bodies to **1,448** (`candidates-stwu.tsv` 558/560, `candidates-leaf.tsv` 348/348, `candidates-unreferenced.tsv` 511/693, plus 31 outside those lists). Static gate green (`cargo check --lib` and `--features guest-memory` 0 errors / 24 warnings, doc-lint 0, duplicate 0, source-integrity 0). Remaining before wiring/lockstep/promotion: 6 `stwu` bodies in `r80260_802ed.rs` (`0x802A4F70`, `0x802A9E10`, `0x80278AD0`, `0x8029D340`, `0x8029DD40`, `0x8029E5B0`) and a fresh leaf/blr rescan. Runtime lockstep gate pending for all staged bodies. |
| Phase 1.5 first pool complete | static gates 2026-12-06 | Claude (Beam Contributor) | Transcribed the last two `stwu` candidates, `0x802A4F70` and `0x802A9E10`, into `src/subsystems/r80260_802ed.rs` (pointer-table targets `0x8034F774`/`0x8034F794`, 0x89C/0xA14 bytes). `candidates-stwu.tsv` is 560/560 and the staged corpus is 1,450 bodies. `cargo check --lib` 0 errors/24 warnings, doc-lint 0, check-dupe-bodies 0 failing, source-integrity 0. Runtime lockstep verification remains pending. |
| Phase 1.4 clean-worktree audit waves 1-2 (pause checkpoint) | interim checkpoint 2026-12-06 | Claude (Beam Contributor) | Waves 1-2 of the listing audit in the clean worktree: lanes L60-L90 covered runtime (bt, dvd, os, input, cpp), engine (display, dsys, main_loop), stage (ice, bc, line_mng, bg), objects and bosses. The sweep found and fixed a 32-bit pointer sign-extension in `fn_800ee850`; `fn_8011ea00`, `fn_8011f8d0` and `fn_801dc6a0` followed. `cargo check` green, ledger 689 rows, README measured 817/7,491. Gate `claude1206b` is pending on this tree; wave-3 findings are queued in `work/p14-wave3.md`. |
| Phase 1.5 all-lists accounting | static gates 2026-12-06 | Claude (Beam Contributor) | Classified the last 177 `blr` candidates in `candidates-unreferenced.tsv` from the preceding word in `main.dol`: 173 are interior return labels after tail branches or fall-through (`docs/rust-plan/phase15/unreferenced-interior.md`) and 4 are genuine 4-byte leaves, now staged (`0x80085E64`, `0x8021A5DC`, `0x802DD0DC`, `0x802E8BA4`). `0x801D9960` is documented as an interior label of `fn_801d9950`. All lists: 1,598/1,601 accounted (1,424 transcribed, 173 interior, 1 covered); the three remaining real bodies are the `stwu` starts `0x8029D340`, `0x8029DD40`, `0x8029E5B0`. `cargo check --lib` 0 errors/24 warnings, doc-lint 0, check-dupe-bodies 0 failing, source-integrity 0. |
| Phase 1.5 candidate lists complete | static gates 2026-12-06 | Claude (Beam Contributor) | Transcribed the last three `stwu` bodies, `0x8029D340` (0x9F8 bytes), `0x8029DD40` (0x864) and `0x8029E5B0` (0x7C0), in `r80260_802ed.rs`. `candidates-stwu.tsv` 560/560, `candidates-leaf.tsv` 348/348, `candidates-unreferenced.tsv` 519/693 transcribed plus 173 interior return labels and 1 covered label: **1,601 / 1,601 accounted**. Staged corpus 1,455 bodies. `cargo check --lib` 0 errors, doc-lint 0, check-dupe-bodies 0 failing, source-integrity 0. Runtime lockstep verification remains pending. |
| Phase 1.3 untabled pointer-table closure | static gates 2026-12-06 | Claude (Beam Contributor) | Swept every address in `docs/UNTABLED_POINTER_TABLES.md` without a body: resolved zero padding to the real start, skipped interiors and existing bodies, and transcribed **37 new leaf bodies** (archive/queue/world-map getters and setters, tail thunks, state helpers) into `src/subsystems/r*.rs`. Every remaining doc address is padding, an interior instruction or an already-translated body (`docs/rust-plan/phase15/closure.md`). Estimated including-untabled transcription is **22,000 / 22,709** (99.99% of tabled). `cargo check --lib` 0 errors, doc-lint 0, check-dupe-bodies 0 failing, source-integrity 0. |
| Phase 1.3/1.5 data-referenced sweep (0 bodyless starts) | static gates 2026-12-06 | Claude (Beam Contributor) | Re-ran `scan.mjs --all` and transcribed **909 bodies**, including `fn_80278ad0`, `fn_8008b520` and the three constant-return leaves `0x80121FA0`, `0x80242B90` and `0x802B9AA0`. A second pass added **206 short data-referenced leaves and thunks**. The checkpoint at `85f1e21` adds **1,155 untabled Rust function addresses** since `494eba2` across the two sweeps, candidate lists, and pointer tables. The data sweep reports zero remaining start-like targets without a body. See `docs/rust-plan/phase15/data-interior.md`. Compile, documentation, duplicate-body and source-integrity checks passed during the sweep. Runtime lockstep verification is pending. |
| Phase 1.4 R1 unheld-folder audit complete (2,026/2,026) | static gates 2026-12-07 | DeepSeek V4.1 (Beam Contributor) | Audited the remaining 651 medium/low bodies in the eleven unheld folders in ten disjoint file lanes (archive, bres, registry, gx_band + six mixed sets), plus three follow-up passes for the large undecoded paths. ~600 OK, ~50 listing-proven fixes (archive missing `+0x1C`/`+0x10` calls, float-vs-int slots, `w270_rlyt_quad` corners; bres signed spans/Shift-JIS/`psq_st` lane/five-word cursor blocks; gx_band strip seams/`0.01f` steps/`0xFE` mask; stage/bases widened blocks; menu sentinel and sound arms). Ledger +651 rows (1,284 total: 1,124 OK / 144 WRONG / 16 UNSURE); unheld inventory 2,026/2,026 complete. One UNSURE (`fn_802b0dc0`, 3.6 KB interleaved margins) documented for a lockstep host. `cargo check --lib` clean in both configs, doc-lint 0, check-dupe-bodies 0 failing, source-integrity 0. |
| Phase 1.4 held-folder audit rounds R2/R3 (4,285/6,820) | static gates 2026-12-07 | DeepSeek V4.1 (Beam Contributor) | Audited the held-folder medium/low inventory in 10 R2 lanes, 20 R2b lanes and nine follow-up passes: `ledger +2,290 rows` (2,923 total: 2,040 OK / 855 WRONG-fixed / 28 UNSURE). Fixes across seq/ax, runtime (64-bit halves, EXI loop, effect-slot constructor), enemies (branch polarity, `extsb`/`extsh` arguments, spawn order), stage (f32 grid math, border/lookup lanes), engine (two-float points) and bosses (sound arms). Measured coverage 4,285 / 6,820 (62.8%); unheld folders complete 2,026/2,026, held 2,259/4,794. `cargo check --lib` clean in both configs, doc-lint 0, check-dupe-bodies 0 failing, source-integrity 0. |
| Phase 1.4 audit complete (6,820/6,820) | static gates 2026-12-08 | DeepSeek V4.1 (Beam Contributor) | Closed the held-folder audit in R2-R10 (ten lanes per wave): every medium/low body in the audit scope now has a verdict. Ledger 5,489 rows: 4,960 OK, 488 WRONG-fixed, 41 documented UNSURE. Coverage 6,820/6,820 (unheld 2,026/2,026, held 4,794/4,794). Fixes span runtime (64-bit halves, EXI/SI, HCI/L2CAP byte order), audio (tempo, tap order, HID2 guards), enemies/objects/bosses (branch polarity, sign-extended arguments, vtable receivers, spawn order), stage/engine (f32 grid math, argument blocks, libm rounding) and resource (archive calls, float slots, RLYT corners). `cargo check --lib` clean in both configs, doc-lint 0, check-dupe-bodies 0 failing, source-integrity 0; runtime gate still needs a build host. |
| Phase 1 switch: every tabled body switched and gated (98/98) | gate 2026-12-13 | Claude (Beam Contributor) | Generated native adapters for all 10,527 eligible `main.dol` bodies (9,972 REL unchanged), audited the 5,495 newly covered bodies in ten listing lanes, then probed/bisected the all-bodies lockstep run to green. Fixes include the `format`-keyed case table in `fn_801c47d0`, the dropped second argument in `fn_802d3040`, the `0xFEEBDAED` context magic, GQR3/GQR5/GQR0 constants in the bres paired-single family, first-argument swaps in `fn_8023f370`/`f5a0`/`fa30`, the `fn_802696b0` receiver, six zero stores in `fn_802ab550`, and two host-pointer dereferences of guest addresses (`step_short_clamped_wrap`, `w270_read_f64`) plus the `GuestLocal` epoch bump in `platform.rs`. `install()` registers every generated body by default except 108 documented in `EXCLUDED` (never-returns, panic stubs, hardware polls, thread blockers, allocator-address artefacts). Gate (budget 8): **PASS 98/98 hashes, 13,216,297,630 instructions, 20,426 bodies switched, 24,065 validated, 0 failed**, 938 inconclusive; merged with the parallel untabled wiring it passes at 22,995 switched / 25,749 validated / 0 failed. See `docs/rust-plan/audit-final.md`. |
| Phase 1.4 residual UNSURE cleared and lockstep gate run (98/98) | gate 2026-12-08 | DeepSeek V4.1 (Beam Contributor) | Re-decoded the 41 rows R2-R10 had left UNSURE, whole body, and settled every one: runtime (three-word blue-fog payload and the four `0xFE07FC3F` GX-payload siblings, stale `+0xE8`, state-0/4/7/8/9 dispatch, 32-byte TRK record, `f3` seed ABI with all five call sites retyped), DVD (`|diff| > 1` comparator, variadic sink, va_list and KPAD report), audio (`r6` on the `bcctr` arm, saturating `f32`->`u32` helper, exact luma `floor(x/3825)+16`, accumulator order, machine-state boundary), engine (six printf/dtoa bodies plus the `%x/%u/%o/%X` zero-extend), resource (fourteen interleaved margins, four exact paired-single helpers) and the boss/BT/worldmap bodies. Ledger now 5,492 rows: 4,985 OK, 507 WRONG-fixed, **0 UNSURE**. Then ran `scripts/rust-gate.ps1` on a build host: its 2026-11-27 baseline predated the Phase 3 HLE work (13,194,609,027 vs 13,216,297,630 instructions) so it was regenerated from an interpreter-only replay, and the body run now passes **98/98 RAM hashes**, 15,039 bodies switched, 12,664 lockstep validations, **0 failed**, 496 inconclusive, same instruction count. The gate found and fixed two bodies the static audit had misread: `fn_80125f70` (`rlwinm 1,31,31` is the sign bit, not bit 30) and `fn_8019ea20` (both `bc 4,1` arms inverted). `crates/native-hooks/src/generated.rs` regenerated so `0x8073_0BE0` is `Kind::Word`. |
| Phase 1.4 moved REL functions typed | verified 2026-12-02 | assistant | 3,957 accesses in 85 class files, 740 new fields in 74 layouts; 403 receivers proven from the binary (vtable slot, member pointer, own-`r3` calls). Gate: 98/98, 13,216,297,630 instructions, 15,039 bodies (1,314 called), 260,125 validated, 0 failed, 3,548 inconclusive. |
| Phase 1.4 held-file audit leftovers fixed | verified 2026-12-08 | assistant | Stack locals of five `dBaseActor_c::construct` callers placed at the original `r1` offsets; missing argument registers passed (`0x800967A0`, `0x800BCB80`, `0x800CA060`, `0x80144D60`, `w18_height_query`); `dAcPy_c` classInit returns the actor; three player listing findings applied. Gate: 98/98, 13,216,297,630 instructions, 15,039 bodies, 260,125 validated, 0 failed, 3,548 inconclusive. |
| Phase 1.4 held-file sweep failures, second batch | verified 2026-12-08 | assistant | `createBase` factory call in its original frame (fixes the `dBaseActor_c::construct` stack mismatch); `carryFukidashiCheck` passes `this` to `isDrawingCarryFukidashi`; `0x80130F40` 16-bit narrowing; `DieFall` passes the score index and killer to its effect calls. Gate: 98/98, 13,216,297,630 instructions, 15,039 bodies, 260,125 validated, 0 failed, 3,548 inconclusive. |
| Phase 1 main-program adapter bodies gated | verified 2026-12-10 | assistant | 5,053 of the 5,493 adapter-ready main-program bodies that were not gated are now in `GATED`; 440 left out with reasons in `docs/rust-plan/main-bodies-left-out.tsv` (333 system, the rest failing, mostly in other holders' folders, recorded in `audit-leftovers.md`). Held-file fix: unsigned GQR3 angles in three player bodies. Gate: 98/98, 13,216,297,630 instructions, 20,092 bodies, 376,365 validated, 0 failed, 12,386 inconclusive. |
| Phase 1.5 untabled bodies gated | verified 2026-12-10 | assistant | 2,569 untabled `src/subsystems/` bodies get adapters (`generated_untabled.rs`) and are in `GATED`; 40 left out with reasons in `docs/rust-plan/phase15-left-out.tsv`. Gate: 98/98, 13,216,297,630 instructions, 22,661 bodies, 394,335 validated, 0 failed, 13,605 inconclusive. |
| Phase 1.4 readable typed bodies, round 1 (ten per-system sessions) | verified 2026-12-22 | Claude | First batch of each system merged: layout views now cover 170 classes; raw offset accesses 81,215 -> about 78,000. Fixes found on the way are in their own commits. Names are collected in `docs/rust-plan/renames/`, not yet applied. Gate: 98/98, 13,216,297,630 instructions, 23,042 bodies, 28,248 validated at budget 8, 0 failed, 1,379 inconclusive. |
| Readable Rust, game code and SDK libraries (ten sessions) | verified 2026-12-23 | Claude | No function in `src/` is named only by its address (25,006 before): 14,546 named from symbols, vtables and state tables, 10,426 from their bodies (listed in `renames/zz-inferred*.tsv`, not proof). Raw offset accesses 81,215 -> about 2,200; what stays raw is noted per system in `readable/`. Gate: 98/98, 13,216,297,630 instructions, 23,042 bodies, 28,248 validated at budget 8, 0 failed, 1,379 inconclusive. |
| REL functions with no body (tables and tail calls only) | verified 2026-12-23 | Claude | 12,582 bodies: 11,985 translated by script and checked against an instruction interpreter (`src/rel_fill/`), 597 by hand (`src/rel_hand/`). Gate: 98/98, 13,216,297,630 instructions, 36,162 switched in, 30,563 validated, 0 failed; the gate runs 545 of the new ones. Next: audit the hand-written ones, then play whole courses. |
| REL audit and Super Guide replay | verified 2026-12-23 | Claude | The hand-written REL bodies read against their listings and the translator reviewed; `--course <w>-<l>:guide` plays a course from its Super Guide recording, and 1-1 played that way proved four bodies wrong that the gate never runs (fixed). Gate: 98/98, 30,563 validated, 0 failed. Next: the other 69 recordings. |
| All-Rust direct mode runs | verified 2026-12-24 | Claude | A body's guest call now runs on the live thread instead of the host tool path, which undid the callee's MSR and SPR writes and left the boot in `PPCHalt`. 1-1 in direct mode: 600 fields in 6 s (was 493 s without booting), the whole level in 421 s against 373 s interpreted, Mario ending at the same spot, no panics. `DIRECT_ORIGINAL` names what stays original; `NSMBW_RUST_BODIES_NEST=1` (off) nests bodies and does not yet boot. |
| Phase 4 layout and animation readers | read offline 2026-12-25 | Claude | `crates/game-files/src/brlyt.rs` and `brlan.rs`: all 94 layouts and 448 animations of a USA revision 2 disc, versions 8 and 10, with key frame sampling. Not wired in; not compared with the game's rendering. Next: a drawing side that takes version 10. |
| Phase 4 material and environment readers | read offline 2026-12-26 | Claude | `crates/gx/src/brres/mat.rs`: all 2,473 materials of the 918 models of a USA revision 2 disc, with textures, TEV and indirect stages. `crates/game-files/src/egg.rs`: the fields of all 101 light, light map, fog and depth-of-field files. Not wired in; not compared with the game's rendering. Next: draw skinned models from them. |
| Phase 3 host layouts, version 10 | three screens compared 2026-12-26 | Claude | `gx::host_rlyt` reads all 79 version 10 `.brlyt` with their materials and all 328 `.brlan` of the game: any direct TEV stages, several textures, default combiners, clips on several materials and on windows. Text panes are skipped only on request. Without text, `wiiStrap_EngUS`, `controllerInformation_07` and `sequenceBG_00` (with the images the game puts in) equal the game's own drawing in every pixel (`layout_compare` example of `vk-render`); the other 76 are not compared. Text panes draw through the opt-in `append_with_text` with the game's fonts (all 55 layouts with text), and are otherwise skipped only on request. Not wired into a default route. Next: compare text and the other layouts. |
| Layout text and pane bodies corrected | listing-checked 2026-12-26 | Claude | `src/render/gx_band.rs` `0x802AE430` (line alignment, cursor start, signed loop), `0x802AF240` (vertical anchor) and `0x802ABA60` (draw info flag bits, alpha passed to the children). `check --lib` only; not gated. |
| Masks and branches in `src/render/` | listing-checked 2026-12-26 | Claude | 490 bodies compared with the listings by script; ten bodies in `gx_band.rs` corrected (see `CONTEXT.md`); masks of 11,399 `d_basesNP` bodies compared too, three corrected; six more in `src/subsystems` and `src/ui/hud.rs`. `check --lib` only; not gated. |
| Free-AI worker set up | in progress 2026-12-19 | assistant | `tools/free-ai/run.ps1` + `docs/free-ai/PLAN.md`: free models via FreeLLMAPI and Aider, one function per commit, `-Set` lockstep per task, `free-ai` branch pushed only after a full gate. Dry run passed; waiting on provider keys. |
| Per-function differential test | built 2026-12-24 | Claude | `crates/diff-test`, `scripts/rust-diff.ps1`: every body against the original from seeded states. 36,302 bodies: 33,873 pass (29,086 with every branch both ways), 1,662 fail (1,147 also from a 1-1 snapshot), 3 alias-only, 480 suspect, 260 untested, 24 crash or hang. Reports only; no body changed; not gated. |
| Nested direct-mode DOL wrong-return audit and crash fixes (`rust-nested-bodies`) | verified 2026-12-26 | Antigravity | Fixed all 4 nesting crash bugs (`0x80175510`, `0x8017DFE0`, `0x800931F0`, `0x80295400`) and audited all 87 DOL `WRONG_RETURN` entries (61 bodies + `Kind::Word`/`Kind::Float` adapters fixed, `0x801E1E20` already `Kind::Word`, 20 void false positives, 5 excluded/direct-original; `0x801AD610` added to `DIRECT_ORIGINAL`; `WRONG_RETURN = &[]`; `find-returns.py` 0 unfixed DOL bodies). Targeted `-Set` rev-1 gate (24 1-1 bodies): **PASS 98/98 hashes, 13,216,297,630 instructions, 1,914 validated, 0 failed**. Full 36,162-body gate: 98/98 hashes, 617,140 validated, 0 new failures. Zero-skip nested 1-1 (`--profile quick`): 4,001 frames in 21.56 s (~185 FPS) and 9,701 frames in 48.98 s (~198 FPS), 69.47 M nested bodies, 1.78 B instructions (-86.6%), 18/9,701 fields > 16.7 ms. |
| REL nested-body return audit | verified 2026-12-26 | Codex (desktop) / Antigravity | Audited all 38 REL `r3` candidates against their REL ELF bodies. 19 meaningful results now propagate through Rust and `Kind::Word` adapters; 19 false positives (input/scratch/cursor/call-clobber values) are listed in `docs/NESTED_BODIES.md`. Merged into `rust-nested-bodies`: `find-returns.py` reports **0 unfixed wrong-return bodies across both DOL and REL**; targeted `-Set` USA rev 1 gate (19 REL bodies): **PASS 98/98 hashes, 13,216,297,630 instructions, 255 validated, 0 failed**; 9,701-frame zero-skip nested 1-1 passes identically. |
| Desktop raw-pointer hooks and REL ownership review | verified 2026-12-26 | Codex (desktop) | In `src/ui/lyt.rs`, nine bodies at `0x80182060`, `0x80182080`, `0x801820A0`, `0x8018A4B0`, `0x8018A540`, `0x8018A590`, `0x8018A6C0`, `0x8018A6E0`, `0x8018AA80` now use `usize` guest addresses; `src/runtime/cpp.rs` `0x802D32A0` does too. Internal callers in `src/ui/lyt.rs` and `src/ui/menu.rs` updated. `src/bosses/wendy_tower.rs` `0x80C4B870` now accepts `(this, previous)` in PPC `r3`/`r4` order. No `native-hooks` files edited. Kept the 29 REL entries unassigned because the documented evidence says 24 are shared module-head glue and five lack a class signal. `cargo check --lib -j 2` passed at BelowNormal (344 existing warnings); `git diff --check` passed. |
| Handed-off float and register adapter fixes (`claude-adapters`) | typed by hand 2026-12-26 | Claude | 24 addresses from mothy's float-drop list, Codex W3 (REL) and W6 (DOL): the Rust signatures, every Rust caller, and the `native-hooks` adapters (`fprs[1..5]`, `gprs[4]`/`[5]`), each read in the listing. Checked only with `rustfmt` and `git diff --check`; `cargo check` and the gate are pending on DenPC. |
| Round 3 handed-off adapter/signature fixes (`claude-adapters`) | typed by hand 2026-12-26 | Claude | 14 addresses from `#b432bdf9` were read in `main.dol`. Seven were fixed: `0x80183A80` (`u32` `r5`), `0x8015D0F0`/`0x8015D750` (`gprs[5]`), `0x802B8600` (five registers), `0x80067BA0` (full walk, `Kind::Word`), `0x802BA800` (heap `r5`) and `0x8022B150` (`r4`/`r5`). Seven were already correct. Checked only with `rustfmt` and `git diff --check`; `cargo check` and the gate are pending on DenPC. |
| Round 4 handed-off adapter fixes and `va_list` hooks (`claude-adapters`) | typed by hand 2026-12-26 | Claude | Read in `main.dol`: `0x801BBBD0` (`gprs[4]` context), `0x80250D40` (forwards `r5`/`r6`), `0x801E5460` (callback gets `r4` status; no FP use, and none in `0x801D1230`), and six variadic formatted-text hooks `0x8018BDE0`/`BFE0`/`C1E0`/`E7A0`/`E9A0`/`EBA0`, which now rebuild the original `va_list` at frame `+0x68` (`lane_p107_with_va_list`). Checked only with `rustfmt` and `git diff --check`; `cargo check` and the gate are pending on DenPC. |
| Round 5 W6 R6 adapter handoffs (`claude-adapters`) | typed by hand 2026-12-26 | Claude | Read in `main.dol`: `0x8022B6E0`/`0x8012FEF0` (live `r4` to both vcalls), `0x8022DFB0`/`0x8022E1C0` (rebuilt `va_list`), `0x8022E5B0` (`r6` `va_list`), `0x802DFA74` (`r0` radix), `0x80132A80` (incoming `f31`); `0x802344E0`/`0x80234720` already correct. Not merged with `3db29b3e` (conflicts in `bres.rs`/`bt.rs`/`os.rs`). Checked only with `rustfmt` and `git diff --check`; `cargo check` and the gate are pending on DenPC. |
| Round 6 REL/DOL adapter handoffs (`claude-adapters`) | typed by hand 2026-12-27 | Claude | Merged `570ff1f0`. Read in `main.dol`/REL ELFs: four REL `_with_r28`/`_with_r29`/`_with_r4`/`_with_f30` adapters, five callee-saved spills (`spill_saved_gprs`), `0x800C9A60` and `lane_p107_with_va_list` without the FPR half (every caller clears `cr1` bit 6), `0x8009FCE0`/`0x8003A5D0` return `1`, `0x8022EAF0`/`0x8022F010` `va_list`. `0x80276F50` correct; `0x80626DB0` blocked on a runtime API. Checked only with `rustfmt` and `git diff --check`; `cargo check` and the gate are pending. |
| v19 checkpoint | gated 2026-12-26 | Claude, Codex | `6812a88a`: World 1-1 gate 98/98 RAM hashes, 0 failed (52,843 validated, 26,301 inconclusive, 39,229 switched). `diff-test` 38,499 / 39,291. Open live-sweep failures: `0x8008F380`, `0x800CA5C0`, `0x800E85A0`. |
| v20 checkpoint | gated 2026-12-27 | Claude, Codex | `4acda45c`: World 1-1 gate 98/98 RAM hashes, 0 failed (52,843 validated, 26,301 inconclusive, 39,229 switched); E1 SDK run 0 failed. |
| Phase 2 coverage tools | smoke tested 2026-12-27 | W14 | File-based skip at live DOL and relocated REL addresses. The local showcase generator covered 359 kinds in 30 archives. A three-kind room ran with W9 combat snapping and the updated 19,272-PC skip list (9 validated, 0 failed, 134 inconclusive). W2 replay is separately opt-in and has open failures. |
| Round 7 adapter handoffs (`claude-adapters`) | typed by hand 2026-12-27 | Claude | Read in `main.dol`: `0x8026A420` signature, `0x801B06A0` (`r31`), four aligned `stwux` frames (back chain + spills), four variadic text bodies with the whole save area, `0x800C9DF0` GPR-only, diff-test GQR6/7 seeds and variadic FP-argument masking. Blocked: `0x802ECCB4`/`0x802EC1A0`/`0x802ED6A4` (special registers unreachable from an adapter). Checked only with `rustfmt` and `git diff --check`. |
| Round 8 accumulated adapter handoffs (`claude-adapters`) | typed by hand 2026-12-27 | Claude | 21 adapters fixed against `main.dol`/REL ELFs: returns (`0x800BBDD0` float, `0x801EF8B0`/`0x801EFE60` word), live `r25`/`r27`/`r29`/`r30`/`r29:r28` entries, argument registers (`0x801AC840`, `0x801ACAD0`, `0x801ACC00`, `0x801ACF50`, `0x802AD1A0`, `0x802AD1D0`), `_with_gprs`/`_with_fprs`, five callee-saved spills. `0x800BC140` unchanged; five LR/CR handoffs blocked for W2. Checked only with `rustfmt` and `git diff --check`. |
| Round 9 v24 diff-test targets (`claude-adapters`) | typed by hand 2026-12-27 | Claude | `0x80A715E0`/`0x80A71700` and `0x80154F60` prologue FPR/GPR spills (`spill_saved_fpr`), `0x802960F0` NaN order, `0x801FC574` `r7`. `0x8019E4C0` is a seeded-state limit; `0x80187710` is open. `cargo check -p native-hooks -p diff-test` passed. |
| Round 10 special-register adapters (`claude-adapters`) | typed by hand 2026-12-27 | Claude | diff-test publishes hook-entry registers and sizes frames with `prologue::frame_size`; eight adapters use LR/CR/MSR/FPSCR/CTR/XER/DAR/DSISR (`0x80C0F5C0`, `0x80C19810`, `0x802B0680`, `0x8014A660`, `0x8018F640`, `0x802EC1A0`, `0x802ED6A4`, `0x802ECCB4`). `cargo check -p native-hooks -p diff-test` passed. |
| Round 11 final DOL `FAIL`s (`claude-adapters`) | typed by hand 2026-12-27 | Claude | Fixed `0x801A9C20` (entry FPSCR) and `0x801ACC00`/`0x801AD3B0` (portable FPU-context snapshot). `0x80276F50` was a stub-sentinel artifact; diff-test now retries the stubbed call when the original stored a sentinel half. 17 `ax.rs` primitives are not emulatable natively (SPR/FPSCR/MSR writes, GQR or WPAR reads, stack switches); `0x80187710` is open. `cargo check -p native-hooks -p diff-test` passed. |
| Round 12 HID2/WPAR/GQR adapters (`claude-adapters`) | typed by hand 2026-12-27 | Claude | `0x801A9C90` returns the entry WPAR (`Kind::Word`); `0x801ACDB0` uses a portable `os_save_context_from`; `0x801ACC00`/`0x801AD3B0` test the entry HID2.PSE. `cargo check -p native-hooks -p diff-test` passed. |
| Round 13 v25 1-seed `FAIL`s (`claude-adapters`) | typed by hand 2026-12-27 | Claude | diff-test publishes `lr = RETURN` to Rust (`0x80C0F5C0`, `0x80C19810`, `0x8014A660`, likely `0x802ECCB4`/`0x802B0680`); the Wiggler adapters spill the caller LR; `0x80154F60` reloads the rider from the player's `+0x349`; `--only` diagnostic names the first differing written word. `cargo check -p native-hooks -p diff-test` passed. |
| Round 14 Phase 2 lockstep mismatches (`claude-adapters`) | typed by hand 2026-12-27 | Claude | `0x801FEEC0` (event `+7` handle store), `0x800E6090` (char-writer copy at the frame's `r1+8`), `0x801734E0` (`0x801741B0` frame), `0x80217DE4` (timer timeout argument). `cargo check -p native-hooks -p diff-test` passed. |
| Phase 2 v38 integration | local verification 2026-12-28 | Codex | Combined `6a382529` with source batches 11–17 and three word-return adapters. The final 1-1 gate matched 98/98 RAM hashes, 13,216,297,630 instructions and 52,966 validations with zero failures. Tier 6 added [136 live addresses](rust-plan/phase2-tier6-validated.txt) and [60 more in extended replay](rust-plan/phase2-replay-validated.txt), reaching 25,179/39,233 (64.18%) on the published basis. Both extended ground-pound cases failed at `0x80060DB0` and were excluded from that count. See the [handoff](../CONTEXT.md#handoff-log-newest-first) for the test results and open differences. |
| Phase 2 v38 batches 18 and 19 | local verification 2026-12-29 | Codex | The [batch command](../CONTEXT.md#running-the-gate) checked both groups in 18m 17s with one build. All nine differential rows passed at 40 seeds. The 1-1 replay matched 98/98 hashes and 13,216,297,630 instructions with 52,966 validations and zero failures. Live coverage unchanged. |
| Phase 2 v38 differential fixes | local verification 2026-12-29 | Codex | At 40 seeds, 39,116 of 39,291 passed, up from 39,066. Only the documented patched-input failure and suspect remain alongside 173 untested addresses. Both ground-pound replays cleared all six failures, adding [one live PC](rust-plan/phase2-multiplayer-validated.txt) for 25,180/39,233. One interrupt and the bubble replay remain inconclusive. The final 1-1 gate matched 98/98 hashes and 13,216,297,630 instructions with zero failures. |
| Phase 2 v38 isolated calls | local verification 2026-12-29 | Codex | [173 adapters](rust-plan/phase2-probe-173.tsv) passed target, argument and return wiring checks. All 282 altered-register controls were detected. The real-body probe returned 95 times with 63 reference matches. The other 78 stopped or timed out. Differential and live coverage totals are unchanged. |
| Phase 2 v38 CachyOS | local test build 2026-12-29 | Codex | Enabled input-only SDL on Unix. Fixed the AXFX allocation return and five graphics FIFO command sequences. All six functions passed snapshot differential tests. Nested direct mode reached 1-1 without extra skips. The standard replay missed the flagpole. Audio dropouts and interpreter fallbacks remain. |
| Phase 2 v38 dispatch performance | local test build 2026-12-29 | Codex | Cached address lookups and skipped empty dirty-local scans. The muted 1-1 sample averaged 7.23 s before, 5.335 s after in quick and 5.22 s with thin LTO. Both candidates matched 22 RAM/GX checkpoint pairs and 37 player positions. No new coverage claimed. |
| Phase 2 v38 nested Rust calls | local test build 2026-12-29 | Codex | Direct adapter calls handled 84.24% of nested requests in the 361-field 1-1 replay. Mean emulation time in the shorter pre-respawn sample fell 7.2%. Matched 22 RAM/GX pairs and 31 player positions across boot and 1-1. Long transition stalls remain. |
| Phase 2 v38 local game cache | Linux launcher 2026-12-30 | Codex | Four muted headless runs per source. Median stall at field 7905 fell from 424.1 to 261.6 ms with the verified local copy. Offline replay matched 22 RAM/GX pairs and 31 player positions. No new function coverage claimed. |
| Phase 2 v38 transition profile | Linux 2026-12-30 | Codex | Reproduced the cached 260 ms stall at 7905. About 80% of guest slice samples were inside strcmp. Rejected a faster diagnostic shortcut after RAM and GX diverged on the next field. No runtime change. |
| Phase 2 v38 timed nested strcmp | Linux 2026-12-30 | Codex | Preserved guest timing and register results on 102,400 inputs. Direct-mode 1-1 matched 98/98 RAM and GX pairs. Field 7905 median fell from 263.6 to 121.0 ms across 12 runs per build. Calls that reach a scheduling boundary still use the interpreter. |
| Phase 2 v38 direct list iterators | Linux 2026-12-30 | Codex | Removed per-call watchdog clock reads, decoded prologues lazily and shortened the two hottest list calls. Field 7912 median fell from 120.6 to 71.9 ms in 12 alternating runs per build. Direct 1-1 matched 98/98 RAM and GX pairs and all 423 player samples. |
| Phase 2 v38 bounded heap searches | Linux 2026-12-30 | Codex | Compared 7,740 synthetic searches. Rotating three releases for 12 runs each gave field 7912 medians of 128.8 ms before the fixes, 74.4 ms with shorter calls and 61.4 ms with batching. Direct 1-1 matched 98/98 RAM and GX pairs, all player samples and native counters. |
| Phase 2 v38 direct memory and frames | Linux 2026-12-30 | Codex | Reused uncharged memory borrows, read simple stack allocations directly and indexed void returns. Four pairs under load reduced the 241-field median from 4.381 to 4.000 s. Direct 1-1 matched 98/98 RAM and GX pairs and all 423 player samples. |
| Phase 2 v38 nested MSR helpers | Linux 2026-12-30 | Codex | Retired checked read and write pairs without the repeated guest round trip. The 241-field median fell from 2.469 to 2.405 s across four pairs. Direct 1-1 matched 98/98 RAM and GX pairs and all 423 player samples. |
| Phase 2 v38 platform access | Linux 2026-12-30 | Codex | Isolated first borrows and dirty-local scans. The 241-field median fell from 2.384 to 2.330 s in a four-way rotation. Direct 1-1 matched 98/98 RAM and GX pairs and 423 player samples. |
| Phase 2 v38 nested bindings | Linux 2026-12-30 | Codex | Cached eligible nested adapters. Four quiet pairs reduced 241 fields from 2.117 to 2.071 s. Full direct replay matched 98/98 RAM and GX pairs and 423 player samples. Documented profile-guided builds. |
| Phase 2 v38 runtime throughput | Linux 2026-12-30 | Codex | Specialized indexed mesh decoding and trained a fresh Linux release. Full direct 1-1 took 60.60 and 65.10 s versus 105.71 and 96.50 s at `6a19621a`. All 98 RAM and GX hash pairs and 423 player samples matched. The fivefold goal of 21.14 s remains open. |
| Phase 2 v38 guest memory | Linux 2026-12-30 | Codex | Replaced 4 MiB lookups with checked bank offsets. Four alternating pairs cut 241-field medians from 1.566 to 1.551 s and 1.461 to 1.427 s. The full 55.84 s direct replay matched all 98 RAM and GX hash pairs, 423 player samples and native counters. |
| Phase 2 v38 local arrays and GX checks | Linux 2026-12-30 | Codex | Retained guest locals across cached RAM reads and streamed vertex words into the GX digest. With playback-only training the checked 241-field median fell from 4.542 to 2.470 s. The installed build trained with checks passed 98/98 RAM and GX pairs and all 423 player samples at 55.56 s emulation time. |
| Phase 2 v38 decoded blocks | Linux 2026-12-30 | Codex | Separated the last instruction to dispatch common branches directly. Won eight paired comparisons. Full direct replay took 53.60 s versus 55.56 s before the change and 105.71 s initially. All 98 RAM and GX pairs and 423 player samples matched. The 5x target is 21.14 s. |
| Phase 2 v38 nested integer inputs | Linux 2026-12-30 | Codex | Skipped unused FP and special register snapshots for plain generated adapters. Full direct replay took 51.90 s versus 53.21 s in a fresh baseline run. All 98 RAM and GX pairs, 423 player samples and work counters matched. Overall 2.04x against 105.71 s. |
| Phase 2 v38 word returns and loads | Linux 2026-12-30 | Codex | Returned r3 alone to integer helpers and dispatched checked lwz directly. Won 12 paired sections against each earlier build. Full muted direct replay took 51.15 s versus 51.90 s and 105.71 s initially. All 98 RAM and GX pairs and 423 player samples matched. |
| Phase 2 v38 block cache footprint | Linux 2026-12-30 | Codex | Reduced each decoded block cache by 768 KiB. Full muted direct replay took 50.87 s versus 51.15 s. All 98 RAM and GX pairs and 423 player samples matched. Section medians changed by at most 0.31%. |
| Phase 2 v38 Linux replay comparison | Linux 2026-12-30 | Codex | Installed `a001f45a`. Post-install check matched 73 RAM and GX pairs and 31 player samples. The two 241-field sections ran 1.55x and 1.83x as fast as the interpreter. The modes diverge from boot. Keep measuring against the original direct replay. |
| Phase 2 v38 resource check timing | Linux 2026-12-30 | Codex | Discarded the shortcut for two resource checks. It removed 661,712 wrapper calls in training, but the full direct replay took 51.26 s versus 50.87 s with matching output. Retained `a001f45a`. |
| Phase 2 v38 nested dispatch profile | Linux 2026-12-30 | Codex | Measuring the shared direct call path against the installed `a001f45a` replay on the verification branch. |
| Phase 2 v38 transform profile | Linux 2026-12-30 | Codex | Measuring CPU vertex transforms alongside nested register calls. Compare graphics wait and full replay time with identical draws. |
| Phase 2 v38 nested call experiment | Linux 2026-12-30 | Codex | Rejected the separate word return and register staging variant. It lost all eight paired timings despite passing both training replays. The next test targets the memory scope. |
| Phase 2 v38 vertex transforms | Linux 2026-12-30 | Codex | Specialized the common unlit layout with two texture projections from the normal. Full direct replay fell from 51.107 to 48.953 s, with graphics wait down from 3.000 to 0.687 s. Matched 98 RAM and GX pairs and 423 player samples. |
| Phase 2 v38 memory scope | Linux 2026-12-30 | Codex | Removed the redundant scope check on cached loans. Won all eight paired timings. Full direct replay took 47.772 s versus 48.953 s, matching 98 RAM and GX pairs and 423 player samples. |
| Phase 2 v38 RAM ranges | Linux 2026-12-30 | Codex | Reused the bank size table, kept whole-span and device checks, and dropped the slower compact binding cache. Three full direct runs had a median of 47.706 s with all 98 RAM and GX pairs intact. Installed release matched 73 pairs on a separate run. |
| Phase 2 v38 direct dispatch | Linux 2026-12-30 | Codex | Compare one native lookup per block with the installed range build. Preserve observer and lockstep behavior. |
| Phase 2 v38 lookup timing | Linux 2026-12-30 | Codex | Single resolution removed a duplicate probe but split the two full comparisons. Kept the dispatcher. Measure independent argument writes to the live registers and the entry snapshot next. |
| Phase 2 v38 nested entry copy | Linux 2026-12-30 | Codex | The isolated copy was faster, but the release made an extra memcpy and lost eight of eight comparisons. Rejected the 48.743 s candidate after 98 matching pairs. The installed range build remains at a 47.706 s median. |
| Phase 2 v38 argument transfer | Linux 2026-12-30 | Codex | Measure the live argument counts before changing the register copy. Use the installed range build as the control. |
| Phase 2 v38 argument results | Linux 2026-12-30 | Codex | Kept the existing argument copy after 47.858 vs 47.738 s fell within variation. Added coverage for 81 argument combinations and oversize rejection. Next measure decoded CPU dispatch. |
| Phase 2 v38 decoded dispatch | Linux 2026-12-30 | Codex | Use the checked addi and stw handlers directly in decoded prefixes. The full median fell from 47.858 to 47.484 s with all 98 RAM and GX pairs matching. The installed binary matched 73 pairs from 7600. |
| Phase 2 v38 binding cache size | Linux 2026-12-30 | Codex | Reducing lookup conflicts with larger tables took 47.329 vs 47.441 s, within variation. All 98 pairs matched. Kept 8,192 slots. Next time cached MEM1 accesses at fixed widths. |
| Phase 2 v38 fixed-width RAM | Linux 2026-12-30 | Codex | Cached MEM1 first took 47.621 s with 98 matching pairs. Kept the bank table after both short medians regressed. Measure the shared guest access helpers next. |
| Phase 2 v38 access budget | Linux 2026-12-30 | Codex | Check panic state at the access limit. The median fell from 47.384 to 46.461 s with all 98 pairs matching. Installed build matched 73 more pairs. Kept the compiler inlining choice after forced sharing lost all eight short comparisons. |
| Phase 2 v38 installed CPU profile | Linux 2026-12-30 | Codex | The field and register call loops remain the largest individual costs. Investigate guest-local array exports on reusable RAM loans. |
| Phase 2 v38 guest array stores | Linux 2026-12-30 | Codex | Batched 22,778,791 word writes in the two training sections. Full median fell from 46.540 to 45.988 s with 98 matching pairs. The installed build matched 73 more. Next measure the remaining indirect calls in decoded blocks. |
| Phase 2 v38 decoded integer profile | Linux 2026-12-30 | Codex | The two training sections showed 18,192,306 indirect calls to four integer handlers inside decoded blocks. Measure direct dispatch against the installed array build. |
| Phase 2 v38 decoded integer dispatch | Linux 2026-12-30 | Codex | Four more cases in the hot loop were slower in eight pairs and the full replay (47.717 s, 98 matching pairs). Kept the regression test. Measure dedicated multiply and shift handlers at decode time. |
| Phase 2 v38 multiply and shift | Linux 2026-12-30 | Codex | Decode plain mullw and srawi to dedicated handlers. Three full pairs gave a 45.692 s median versus 45.970 s. All 98 RAM and GX pairs and 423 player samples matched. Installed build passed 73 more pairs. Next measure the decoded operation cache in both execution loops. |
| Phase 2 v38 block cache profile | Linux 2026-12-30 | Codex | Measure decoded instruction storage, rebuilds and dispatch in the two block loops. Use the installed 45.692 s release as control and keep the page checks. |
| Phase 2 v38 decoded operation size | Linux 2026-12-30 | Codex | Store each decoded word and handler in 12 bytes on x86-64. Kept the 16-bit table index. Full median was 45.517 s versus 45.639 s. All 98 RAM and GX pairs and 423 player samples matched. Installed build matched 73 more pairs. |
| Phase 2 v38 scalar device lookup | Linux 2026-12-30 | Codex | Removed the second RAM check on scalar misses. Both builds delivered 14,551,097 gather writes across the training sections. Full median was 45.485 s versus 45.662 s with 98 matching pairs. Check the gather queue next. |
| Phase 2 v38 gather queue | Linux 2026-12-30 | Codex | Kept the mixed-width FIFO test. Outlining complete bursts and other devices moved the median from 47.199 to 47.127 s. Ten runs matched all 98 pairs. Dropped the runtime change. The installed build remains at `576d0073`. |
| Phase 2 v38 direct fallback | Linux 2026-12-30 | Codex | Recompiled 16,359 block variants at 16,308 starts. In strict 1-1 through field 9700, 1,853,135,924 instructions ran in compiled blocks, zero in the fallback interpreter. All 98 RAM and GX pairs and 423 player samples matched the installed build. Coverage is specific to this input. |
| Phase 2 v38 direct SDK | Linux 2026-12-30 | Codex | Enabled 15 checked E1 blocks with `NSMBW_DIRECT_SDK=1`. Strict 1-1 retired 513,293,562 instructions in native SDK helpers, 1,339,842,362 in generated blocks and zero in the fallback interpreter. All 98 RAM and GX pairs and 423 player samples matched. Other routes and full SDK and data conversion remain open. |
| Phase 2 v38 direct multiplayer | Linux 2026-12-30 | Codex | Merged 271 more local block variants at `da53e7ff`. Strict replay matched 98 standard and 111 four-player RAM and GX pairs, 423 and 2,072 player samples respectively, with zero interpreter fallback on both inputs. Installed a separate opt-in build. Other inputs can still require fallback. |
| Phase 2 v38 direct copies | Linux 2026-12-30 | Codex | Added ten native E1 copy blocks. Strict standard 1-1 moved 13,549,122 instructions from generated blocks to native SDK helpers. All 98 RAM and GX pairs and 423 player samples matched with zero interpreter fallback. Checked the quick build only for replay parity. |
| Phase 2 v38 direct runtime | Linux 2026-12-30 | Codex | Expanded E1 native SDK coverage from 25 to 107 blocks with signed division, streaming LZ, mutex operations and context restore. Strict standard and four-player release replays matched all 98 and 111 RAM and GX pairs and 423 and 2,072 player samples with no interpreter fallback. Native SDK counts reached 755,820,500 and 985,847,632 instructions. Other paths still use generated code and guest state. |
| Phase 2 v38 matrix transfers | Linux 2026-12-30 | Codex | Kept three matrix and guest-memory regression tests. Rejected batch transfers despite a 264 to 139 ns isolated result. Median strict standard replay went from 74.14 to 83.08 s. Both builds matched all standard and four-player checkpoints with zero fallback. |
| Phase 2 v38 controller and interrupt paths | Linux 2026-12-30 | Codex | Added 74 checked GKI, interrupt and WPAD blocks with short-lived message and controller records. Strict standard 1-1 matched all 98 RAM and GX pairs and 423 player samples. Calls with up to eight word arguments can skip full layout. All 9,816 guest-memory tests passed. |
| Phase 2 v38 register transfers | Linux 2026-12-30 | Codex | Checked 28 save and restore entries. Both strict replays used 26, bringing native coverage to 207 blocks. All 98 standard and 111 four-player RAM and GX pairs matched with zero interpreter fallback. Standard median 119.02 to 114.98 s with the order reversed. The pairs split, so the 5x target remains open. |
| Phase 2 v38 SDK records and dispatch | Linux 2026-12-30 | Codex | Added 72 checked ACL, GKI and alarm blocks, bringing both profiles to 279. Improved cached dispatch and scalar memory access. Strict 1-1 median fell from 73.85 to 69.66 s in opposite orders. Both routes matched all 209 RAM and GX pairs and 2,495 player samples without interpreter fallback. Guest RAM still backs the records. |
| Phase 2 v38 trained SDK comparison | Linux 2026-12-30 | Codex | At `323f72a9` the 279-block build matched both strict references, 209 RAM and GX pairs and 2,495 player samples. Standard candidate 68.44 and 50.74 s, installed strict 50.38 and 46.96 s, regular 51.09 and 48.98 s. No deployment. The 21.14 s target remains open. |
| Phase 2 v38 callback and SDK frames | Linux 2026-12-30 | Codex | Added checked member frames, GKI pool and event handling and cached polling status. 309 blocks matched both strict recordings with 209 RAM and GX pairs and 2,495 player samples. Cache-only comparison 84.12 to 82.84 s median in two pairs with high variance. The installed release is unchanged. The 5x goal remains open. |
| Phase 2 v38 wake and transfer records | Linux 2026-12-30 | Codex | Added typed waiters, ring fields and IPC counts with 32 checked blocks for a total of 341. Both strict replays matched 209 RAM and GX pairs, 2,495 player samples and all work counters. Median standard emulation rose from 91.45 to 98.38 s on a busy host. No deployment. Guest RAM remains authoritative. |
| Phase 2 v38 full compiler training | Linux 2026-12-30 | Codex | Trained the 341-block strict build from boot. Both routes matched all 209 RAM and GX pairs and 2,495 player samples with zero interpretation. Median standard time was 46.42 s versus 46.59 s installed, with the two comparisons split. No deployment. |
| Phase 2 v38 scheduler and voice records | Linux 2026-12-30 | Codex | Added 32 checked scheduler and 29 voice table blocks for 402 total. Standard and four-player matched all 209 RAM and GX pairs and 2,495 samples. No interpreter fallback. Untrained standard median fell from 68.59 to 66.83 s. Generated code and guest RAM still required. No installation. |
| Phase 2 v38 memory loans and clock | Linux 2026-12-30 | Codex | Added nine checked time-base and system-time blocks, for 411 total. Both strict inputs matched 209 RAM and GX pairs and 2,495 player samples. Reverted first-access inlining. Clock-only untrained median rose from 65.82 to 66.25 s. The 21.14 s goal remains open. No deployment. |
| Phase 2 v38 adapter cost, USB and AX | Linux 2026-12-30 | Codex | Inlined direct calls and added 55 AX service and three USB trace blocks with live Rust records, for 469 total. Both strict replays matched 209 checkpoint pairs and 2,495 player samples. Untrained standard median fell from 66.43 to 65.77 s. Four-player took 124.34 then 123.21 s in one pair. No deployment. The 21.14 s target remains open. |
| Phase 2 v38 E1 copies and contexts | Linux 2026-12-31 | Codex | Added 29 memcpy, nine OS context and seven FPU blocks for 514 total. Cooperative registers and floating-point banks restore after dropping the source RAM. Both strict replays matched 209 checkpoint pairs and 2,495 player samples. Generated code remains. Performance work paused. |
| Phase 2 v38 E1 IPC | Linux 2026-12-31 | Codex | Owned IOS submission headers and 46 checked IPC submission and vector blocks, for 560 total. Both strict replays matched 209 checkpoint pairs and 2,495 player samples. Held replies and payloads still use live RAM. Performance work remains paused. |
| Phase 2 v38 WPAD samples | Linux 2026-12-31 | Codex | Added 48 checked controller comparison, recalibration and sampling blocks for 608 total. Rust owns each signed sample pair and the clock values. Both strict replays matched 209 checkpoint pairs and 2,495 player samples. Controller management still uses generated code. Performance work remains paused. |
| Phase 2 v38 WPAD manager | Linux 2026-12-31 | Codex | Added 76 verified manager blocks for 684 total, with owned ring entries and 48-byte messages. Both muted strict replays matched 209 checkpoint pairs and 2,495 player samples. The manager retains 19 generated single instructions. Performance work remains paused. |
| Phase 2 v38 E1 USB transfers | Linux 2026-12-31 | Codex | Added 132 checked USB blocks for 816 total. Rust owns request vectors and callback fields within each block. Both muted strict replays matched 209 checkpoint pairs and 2,495 player samples. USB payloads still use guest RAM. Performance work remains paused. |
| Phase 2 v38 E1 AX frames | Linux 2026-12-31 | Codex | Added 96 checked AX blocks for 912 total, with owned bank, callback and route records. Both muted strict replays matched 209 checkpoint pairs and 2,495 player samples. AX command list construction and output setup still use generated code. Performance work remains paused. |
| Phase 2 v38 E1 AX commands | Linux 2026-12-31 | Codex | Added 59 checked AX blocks for 971 total, with owned DSP task and remote cursor fields. Both muted strict replays matched 209 checkpoint pairs and 2,495 player samples. Studio and voice pool setup still use generated code. Performance work remains paused. |
| Phase 2 v38 E1 AX studio | Linux 2026-12-31 | Codex | Added 101 checked blocks for studio channels, voice pools and priority lists. Rust owns adjusted record addresses, list ends and links. Strict standard and four-player 1-1 matched 98 and 111 checkpoint pairs with 1,066 and 1,072 native blocks respectively. Other SDK and guest structures remain. Performance paused. |
| Phase 2 v38 E1 speaker | Linux 2026-12-31 | Codex | Added 88 WPAD speaker blocks. Rust owns the captured connection, queue slot and 48-byte command. Strict standard and four-player 1-1 matched 98 and 111 checkpoint pairs with 1,154 and 1,160 native blocks respectively. Further SDK and guest structure conversion pending. Performance paused. |
| Phase 2 v38 E1 WPAD transport | Linux 2026-12-31 | Codex | Added 81 checked blocks for transmission and connection setup. Rust owns command headers, deadlines and register requests. Strict standard and four-player 1-1 matched 98 and 111 checkpoint pairs with 1,235 and 1,241 native blocks respectively. Other SDK and guest structures remain. Performance paused. |
| Phase 2 v38 E1 WPAD controller | Linux 2026-12-31 | Codex | Added 70 checked blocks for reset, driver initialization and link events. Rust owns captured channel, ring and command records. Strict standard and four-player 1-1 matched 98 and 111 checkpoint pairs with 1,305 and 1,311 native blocks respectively. Other SDK and guest data remain. Performance paused. |
| Phase 2 v38 E1 WPAD calibration | Linux 2026-12-31 | Codex | Added 106 checked calibration and user report blocks. Rust owns reply and corner records. Strict standard and four-player 1-1 matched 98 and 111 checkpoint pairs with 1,411 and 1,417 native blocks respectively. Other SDK and guest data remain. Performance paused. |
| Phase 2 v38 E1 KPAD | Linux 2026-12-31 | Codex | Added 80 checked status, initialization and sampling blocks with owned channel, bank, rotation and ring records. Strict E1 standard and four-player 1-1 matched 98 and 111 checkpoint pairs with 1,491 and 1,497 native blocks. Other SDK and guest data remain. Performance paused. |
| Phase 2 v38 E1 heap records | Linux 2026-12-31 | Codex | Added 128 checked heap blocks with owned search frames, heap headers, links, block fields and regions. Strict standard and four-player 1-1 matched 98 and 111 checkpoint pairs with 1,619 and 1,625 native blocks. Other SDK and guest data remain. Performance paused. |
| Phase 2 v38 E1 allocator records | Linux 2026-12-31 | Codex | Added 113 checked expandable heap, frame heap, allocator and list blocks with owned Rust records. Strict standard and four-player 1-1 matched 98 and 111 checkpoint pairs with 1,732 and 1,738 native blocks. Other SDK and guest data remain. Performance paused. |
| Phase 2 v38 E1 DSP | Linux 2026-12-31 | Codex | Added 74 checked mailbox, task and interrupt blocks with owned records and ordered device access. Strict standard and four-player 1-1 matched 98 and 111 checkpoint pairs with 1,806 and 1,812 native blocks. Other SDK and guest data remain. Performance paused. |
| Phase 2 v38 E1 system configuration | Linux 2026-12-31 | Codex | Added 191 checked reload, directory, item and settings blocks with owned records. Strict standard and four-player 1-1 matched 98 and 111 checkpoint pairs with 1,997 and 2,003 native blocks. Other SDK and guest data remain. Performance paused. |
| Phase 2 v38 E1 NAND | Linux 2026-12-31 | Codex | Added 182 checked file, callback, path and error blocks with owned request records. Strict standard and four-player 1-1 matched 98 and 111 checkpoint pairs with 2,179 and 2,185 native blocks. Other SDK and guest data remain. Performance paused. |
| Phase 2 v38 E1 DVD | Linux 2026-12-31 | Codex | Added 53 checked low-level DVD blocks with owned command and completion state. Strict standard and four-player 1-1 matched 98 and 111 checkpoint pairs with 2,232 and 2,238 native blocks. Other SDK and guest data remain. Performance paused. |
| Phase 2 v38 E1 DVD files | Linux 2026-12-31 | Codex | Added 223 checked DVD file, queue, drive and cancellation blocks with owned records. Strict standard and four-player 1-1 matched 98 and 111 checkpoint pairs with 2,455 and 2,461 native blocks. Other SDK and guest data remain. Performance paused. |
| Phase 2 v38 E1 GX vertex | Linux 2026-12-31 | Codex | Added 144 checked GX vertex blocks with local descriptor and format records. Strict standard and four-player 1-1 matched 98 and 111 checkpoint pairs with 2,599 and 2,605 native blocks. Shared GX memory and other SDK routines remain. |
| Phase 2 v38 E1 GX FIFO | Linux 2026-12-31 | Codex | Added 55 checked command buffer blocks with local FIFO, producer and consumer records. Both strict 1-1 routes matched all 209 checkpoint pairs with 2,654 and 2,660 native blocks. Shared records still live in guest RAM. |
| Phase 2 v38 E1 GX initialization | Linux 2026-12-31 | Codex | Added 171 checked setup blocks with local buffer, texture and display records. Both strict 1-1 routes matched all 209 checkpoint pairs with 2,825 and 2,831 native blocks. Shared GX state remains in guest RAM. |
| Phase 2 v38 E1 GX control | Linux 2026-12-31 | Codex | Added 113 checked graphics control blocks with local texture, blend and raster records. Both strict 1-1 routes matched all 209 checkpoint pairs with 2,938 and 2,944 native blocks. Shared GX state remains in guest RAM. |
| Phase 2 v38 E1 GX display | Linux 2026-12-31 | Codex | Added 91 checked display, lighting and texture size blocks with local copy, filter, vector and channel records. Both strict 1-1 routes matched all 209 checkpoint pairs with 3,029 and 3,035 native blocks. Shared render state remains in guest RAM. |
| Phase 2 v38 E1 GX textures | Linux 2026-12-31 | Codex | Added 81 checked texture blocks with local image, cache, coordinate and matrix records. Both strict 1-1 routes matched all 209 checkpoint pairs with 3,110 and 3,116 native blocks. Shared GX state remains in guest RAM. |
| Phase 2 v38 E1 GX TEV | Linux 2026-12-31 | Codex | Added 83 checked blocks with local texture stage, color, routing, fog and pixel records. Both strict 1-1 routes matched 209 checkpoint pairs with 3,193 and 3,199 native blocks. Shared state remains in guest RAM. |
| Phase 2 v38 E1 GX transforms | Linux 2026-12-31 | Codex | Added 96 checked GX blocks with local list, vertex, matrix and viewport records. Both strict 1-1 routes matched 209 checkpoint pairs with 3,289 and 3,295 native blocks. The recorded GX range retains 56 single steps. Shared state remains in guest RAM. |
| Phase 2 v38 E1 VI | Linux 2026-12-31 | Codex | Added 130 checked retrace, callback and initialization blocks with Rust mask, timing and scan-out records. Both strict 1-1 routes matched 209 checkpoint pairs with 3,419 and 3,425 native blocks. Shared tables remain in guest RAM. |
| Phase 2 v38 E1 VI configuration | Linux 2026-12-31 | Codex | Added 86 checked blocks with framebuffer, timing and display records. Both strict 1-1 routes matched all 209 checkpoint pairs with 3,505 and 3,511 native blocks. Shared tables remain in guest RAM. |
| Phase 2 v38 E1 VI encoder | Linux 2026-12-31 | Codex | Added 150 checked timing, transfer and encoder blocks with Rust tick, signalling and packet records. Both strict routes matched 209 checkpoint pairs with 3,655 and 3,661 native blocks. Shared buffers remain in guest RAM. |
| Phase 2 v38 E1 math and requests | Linux 2026-12-31 | Codex | Added 73 checked matrix, vector, ESP and CX blocks with Rust row, descriptor and cursor records. Both strict routes matched 209 checkpoint pairs with 3,728 and 3,734 native blocks. Shared buffers remain in guest RAM. |
| Phase 2 v38 E1 controller reads | Linux 2026-12-31 | Codex | Added 134 checked WPAD and KPAD blocks with command, report and read records. Strict routes matched 209 checkpoint pairs with 3,839 and 3,868 native blocks. Shared controller state remains in guest RAM. |
| Phase 2 v38 E1 wireless setup | Linux 2026-12-31 | Codex | Added 170 checked WUD blocks with device, pool, request and callback records. Strict routes matched 209 checkpoint pairs with 4,009 and 4,038 native blocks. Shared device tables remain in guest RAM. |
| Phase 2 v38 E1 wireless events | Linux 2026-12-31 | Codex | Added 177 WUD blocks with registration, link, callback and HID records. Strict routes matched 209 checkpoint pairs with 4,181 and 4,215 native blocks. Shared lists and handle tables remain in guest RAM. |
| Phase 2 v38 E1 GKI records | Linux 2026-12-31 | Codex | Added 116 checked GKI blocks with pool, buffer, queue and deadline records. Strict routes matched 209 checkpoint pairs with 4,297 and 4,331 native blocks. Shared lists remain in guest RAM. |
| Phase 2 v38 E1 USB host | Linux 2026-12-31 | Codex | Added 131 checked USB blocks with aligned buffers, packets and callback requests. Both strict routes matched 209 checkpoint pairs with the Bluetooth change. |
| Phase 2 v38 E1 Bluetooth events | Linux 2026-12-31 | Codex | Added 110 checked task, event, timer and device manager blocks. Strict routes matched 209 checkpoint pairs at 4,538 and 4,572 native blocks. Shared callback tables remain in guest RAM. |
| Phase 2 v38 E1 Bluetooth devices | Linux 2026-12-31 | Codex | Added 134 checked blocks with link, device slot and report records. Strict routes matched 209 checkpoint pairs at 4,668 and 4,706 native blocks. Shared buffers remain in guest RAM. |
| Phase 2 v38 E1 HID and ACL | Linux 2026-12-31 | Codex | Added 159 checked blocks with HID request, transition and ACL records. Strict routes matched 209 checkpoint pairs at 4,815 and 4,865 native blocks. Shared slots remain in guest RAM. |
| Phase 2 v38 E1 Bluetooth reset | Linux 2026-12-31 | Codex | Added 84 checked blocks with device identity, reset phase and HCI reply records. Strict routes matched 209 checkpoint pairs at 4,899 and 4,949 native blocks. The database stays in guest RAM. |
| Phase 2 v38 E1 Bluetooth configuration | Linux 2026-12-31 | Codex | Added 199 checked blocks with controller, callback and discovery records. Strict routes matched 209 checkpoint pairs at 5,098 and 5,148 native blocks. Inquiry data stays in guest RAM. |
| Phase 2 v38 E1 Bluetooth power | Linux 2026-12-31 | Codex | Added 143 checked blocks with name, power, command and service records. Strict routes matched 209 checkpoint pairs at 5,237 and 5,291 native blocks. Service tables stay in guest RAM. |
| Phase 2 v38 E1 Bluetooth access | Linux 2026-12-31 | Codex | Added 164 checked blocks with service request and completion records. Strict routes matched 209 checkpoint pairs at 5,397 and 5,455 native blocks. Device tables remain in guest RAM. |
| Phase 2 v38 E1 Bluetooth HCI | Linux 2026-12-31 | Codex | Added 144 checked blocks with event, mode and packet copy records. Strict routes matched 209 checkpoint pairs at 5,541 and 5,599 native blocks. Shared packets stay in guest RAM. |
| Phase 2 v38 E1 Bluetooth commands | Linux 2026-12-31 | Codex | Added 165 checked blocks with command, device and connection records. Strict routes matched 209 checkpoint pairs at 5,692 and 5,764 native blocks. |
| Phase 2 v38 E1 HID reports | Linux 2026-12-31 | Codex | Added 101 checked blocks with configuration and report records. Strict routes matched 209 checkpoint pairs at 5,757 and 5,865 native blocks. |
| Phase 2 v38 E1 L2CAP | Linux 2026-12-31 | Codex | Added 158 checked blocks with callback, channel event and frame records. Strict routes matched 209 checkpoint pairs at 5,915 and 6,023 native blocks. |
| Phase 2 v38 E1 L2CAP packets | Linux 2026-12-31 | Codex | Added 141 checked blocks with window, completion, header and configuration records. Strict routes matched 209 checkpoint pairs at 6,047 and 6,164 native blocks. |
| Phase 2 v38 E1 Bluetooth services | Linux 2026-12-31 | Codex | Added 159 checked blocks with signaling header, discovery and attribute records. Strict routes matched 209 checkpoint pairs at 6,196 and 6,323 native blocks. |
| Phase 2 v38 E1 IOS requests | Linux 2026-12-31 | Codex + Antigravity | Added 148 checked blocks with SDP service class lists, IPC arena/reply/interrupt handling and IOS file requests. Strict routes matched 209 checkpoint pairs at 6,344 and 6,471 native blocks. |
| Phase 2 v38 E1 IOS ioctl/heap/ISFS | Linux 2026-12-31 | Antigravity | Added 186 checked blocks (`ios_ioctl`, `ios_heap`, `ios_isfs`) closing 0x801F0000..0x80227000 completely. Strict routes matched 209 checkpoint pairs at 6,530 and 6,657 native blocks. |
| Phase 2 v38 E1 Revolution SDK Wave 2A | Linux 2026-12-31 | Antigravity | Added 604 checked blocks (`sdk_snd`, `sdk_ai_os`, `sdk_os_core`, `sdk_os_irq`) across 0x80190F00..0x801B1C30 (+78.8M / +109.8M insns). Strict routes matched 209 checkpoint pairs at 7,134 and 7,261 native blocks. |
| Phase 2 v38 E1 Revolution SDK Wave 2B | Linux 2026-12-31 | Antigravity | Added 626 checked blocks (`sdk_os_link`, `sdk_os_rtc`, `sdk_exi`, `sdk_si`) closing 0x80190000..0x80227000 completely. Strict routes matched 209 checkpoint pairs at 7,760 and 7,887 native blocks. |
| Phase 2 v38 E1 EGG and MSL/C++ Wave 3 | Linux 2026-12-31 | Antigravity | Added 657 checked blocks (`sdk_egg_screen`, `sdk_egg_arc`, `sdk_msl_str`, `sdk_msl_fmt`, `sdk_msl_math`) closing 0x802D0000..0x802F0000 completely. Strict routes matched 209 checkpoint pairs at 8,417 and 8,544 native blocks (89.1% / 89.3% native insns, 0 interpreted). |
| Phase 2 v38 E1 NW4R Wave 4 | Linux 2026-12-31 | Antigravity | Added 655 checked blocks (`nw4r_ut`, `nw4r_g3d`, `nw4r_snd_a`, `nw4r_snd_b`) across 0x802275A0..0x80263768. Strict routes matched 209 checkpoint pairs at 9,071 and 9,199 native blocks (89.4% / 89.7% native insns, 0 interpreted). |
| Phase 2 v38 E1 NW4R and EGG | Linux 2027-01-01 | Codex | Added 2,619 checked sound, layout and EGG blocks with owned dispatch, mix, saved float and vertex records. Strict replays matched 209 checkpoint pairs at 11,631 standard and 11,803 four-player native blocks with zero interpreted instructions. Other routes and guest-backed state remain open. |
| Phase 2 v38 E1 AX voice clear | Linux 2027-01-01 | Codex | AX now stages seven parameter writes before validating the updated clear pointer. Both strict replays matched all 209 checkpoint pairs. A separate overlap check matched 408 CPU cases and verified 204 safe declines. |
| Phase 2 v38 E1 live SDK dispatch | Linux 2027-01-01 | Codex | Removed the requirement for generated SDK entries. With 4,812 of 16,630 generated variants retained, both strict routes matched 209 checkpoint pairs and 2,495 player samples with zero interpreted instructions. Other inputs and single steps still need coverage. |
| Phase 4 E1 OS message queues | Linux 2027-01-01 | Codex | Rust FIFOs now persist across direct SDK transfers with RAM compatibility for guest writers. All 357,789 recorded transfers used the Rust FIFO. Matched 468 synthetic cases, 209 strict checkpoint pairs and both fallback recordings with no direct tables. |
| Phase 3 E1 physical OS handlers | Linux 2027-01-01 | Codex | Added 25 checked exception vector and memory setup blocks with owned frames. Strict standard and four-player matched all 209 checkpoint pairs with 4,787 generated variants and zero interpreted instructions. |
| Phase 3 E1 host calls | Linux 2027-01-01 | Codex | Stop host calls before fetching argument data after a direct return. All 89 synthetic direct tests passed. From the same map checkpoint, 1-2 and 3-1 matched 34 SDK-off RAM/GX pairs with fallback enabled. |
| Phase 4 E1 IPC ring | Linux 2027-01-01 | Codex | IPC submission and IOS interrupts share one Rust request ring per direct session. Verified mirrored writes, counter wraparound and 512 CPU comparisons on each profile. |
| Phase 3 E1 SDK on 1-2 and 3-1 | Linux 2027-01-01 | Codex | Added 68 NW4R, sound and scheduling blocks. Matched 8,448 CPU comparisons and 34 SDK-off checkpoint pairs. Only 9 and 12 interpreted instructions remained inside the SDK range, all single steps. |
| Phase 4 E1 DVD waiting lists | Linux 2027-01-01 | Codex | Native FIFOs retain order across interrupts and honor guest link edits. Matched 448 CPU cases per profile, 209 strict checkpoint pairs and 68 SDK-off checkpoint pairs. |
| Phase 3 E1 depth-of-field draw dispatch | Linux 2027-01-01 | Codex | Added 12 checked EGG blocks and compared 768 CPU cases. Matched 209 strict 1-1 pairs and 204 SDK-off checkpoint pairs across twelve other courses. |
| Phase 3 E1 matrix copy and camera lookup | Linux 2027-01-01 | Codex | Six checked blocks handled 12,145,399 more instructions on 7-3. Passed 768 CPU comparisons, 209 strict 1-1 pairs and 204 SDK-off pairs across twelve other courses. |
| Phase 3 E1 emitter transforms and message lookup | Linux 2027-01-01 | Codex | Added 18 checked handlers including an owned message ID format. Passed 1,152 CPU comparisons, 209 strict 1-1 pairs and 204 SDK-off pairs across twelve courses. |
| Phase 3/4 E1 archive navigation | Linux 2027-01-01 | Codex | Session-owned U8 directory and 82 ARC/EGG blocks. Matched 5,248 CPU cases, 14 path searches, 209 strict 1-1 pairs and 204 SDK-off pairs across twelve courses. |
| Phase 3/4 E1 NAND and ISFS create | Linux 2027-01-01 | Codex | Compiled the CC0 ogws permission routine and ISFS packing code directly in C. Matched 11,264 CPU cases for 44 blocks and 413 replay checkpoints. 292 multi-instruction candidates remain in these SDK profiles. |
| Phase 4 native NAND attributes | Linux 2027-01-01 | Codex | Native IDs, permissions and flags for entries and pending creates. Matched both index formats, 262,144 record comparisons and 14 replay save directories with no migration. |
| Phase 3/4 E1 file requests | Linux 2027-01-01 | Codex | 114 synchronous NAND, ISFS and IOS blocks. Verified 14,592 CPU comparisons and 413 replay checkpoints. All saves matched. 202 multi-instruction SDK candidates remain in these profiles. |
| Phase 3/4 E1 safe saves | Linux 2027-01-01 | Codex | Reused the ogws file and banner layouts for 119 safe-save, move, home and string blocks. Matched 15,232 CPU comparisons, 413 replay checkpoints and all saves. 108 multi-instruction SDK candidates remain in the twelve course profiles. |
| Phase 3/4 E1 radio and list updates | Linux 2027-01-01 | Codex | Reused the ogws C radio average for all 16,777,216 input pairs. Matched 4,352 CPU comparisons across 17 WPAD, AX and EGG blocks, all 413 replay checkpoints and saves. 101 multi-instruction SDK candidates remain. |
| Phase 3/4 E1 sound cleanup | Linux 2027-01-01 | Codex | Verified the remaining 101 multi-instruction SDK candidates in the twelve course profiles, 12,928 CPU cases, 3,419,136 stereo frames and 14 replays. Single steps, unobserved routes and guest data remain separate work. |
| Phase 3/4 E1 GKI interrupt stack and queues | Linux 2027-01-01 | Codex | Adapted the Apache-2.0 Broadcom C routines from ogws. Kept the mask stack, packet queues and links in session storage. Verified all 256 depth values and the packet lifecycle against CPU steps, 413 RAM/GX pairs and 14 save trees. |
| Phase 3/4 E1 GKI mailboxes | Linux 2027-01-01 | Codex | Reused Broadcom C for send and receive in 32 task slots. Verified 33 focused checks, 838 direct SDK tests per profile, all 413 RAM/GX pairs, 3,440 player samples and 14 save trees. |
| Phase 3/4 E1 GKI buffer pools and events | Linux 2027-01-01 | Codex | Shared nine pool descriptors across both allocation paths and release. Connected eight task event masks to the interrupt stack. All 44 focused tests, 841 SDK tests per profile, 413 replay checkpoints and 14 save trees matched. |
| Phase 3/4 E1 GKI timers | Linux 2027-01-01 | Codex | Reused Broadcom C for eight tasks, timer list insertion, removal and relative deadlines. Checked 35 recorded blocks, multi-block sequences and 65,536 sanitizer cases. Both profiles passed 844 SDK tests. The 14 replays matched all 413 RAM/GX pairs and all saves. |
| Phase 3/4 E1 HCI packets and credits | Linux 2027-01-01 | Codex | Adapted Broadcom C packet and command-window operations. Checked every parameter length and 65,536 opcode and credit values. All 74 focused tests, 847 SDK tests per route, 413 RAM/GX pairs, 3,440 player samples and 14 save trees matched. |
| Phase 3/4 E1 OS mutexes | Linux 2027-01-01 | Codex | Adapted CC0 OSMutex.c. Shared owners, recursive counts, links and held-lock queues in native sessions. All 95 focused tests, 849 SDK tests per route, 413 RAM/GX pairs, 3,440 player samples and 14 save trees matched. |
| Phase 3/4 E1 OS alarms | Linux 2027-01-01 | Codex | Reused ogws OSAlarm.c for deadline calculation, queue links and expiry. Verified 23 recorded blocks and 65,536 sanitizer cases. Both profiles passed 851 SDK checks and all 14 replays matched 413 RAM/GX pairs, 3,440 player samples and save trees. |
| Phase 3/4 E1 WPAD command queues | Linux 2027-01-01 | Codex | Reused ogws WPAD.c for eight queues and three timers. Tested 21 recorded blocks in sequence, 524,288 queue cases and 65,536 timer cases under sanitizers. Both profiles passed 854 SDK tests. The 14 replays matched 413 RAM/GX pairs, 3,440 player samples and all save trees. |
| Phase 3/4 E1 WPAD input | Linux 2027-01-01 | Codex | Adapted ogws WPAD.c for input selection, radio quality and motion filters. Verified 4,352 radio and list CPU comparisons and 16,777,216 averages. Both profiles passed 858 SDK tests. All 14 replays matched 413 RAM/GX pairs, 3,440 player samples and save trees. |
| Phase 3/4 E1 WPAD outgoing commands | Linux 2027-01-01 | Codex | Reused ogws __SendData for read requests, status, callbacks, deadlines and rumble. Matched 704 CPU cases and 65,536 sanitizer sequences, both profiles with 862 SDK tests, 413 RAM/GX pairs, 3,440 player samples and 14 save trees. |
| Phase 3/4 E1 WPAD reset | Linux 2027-01-01 | Codex | Reused ogws controller reset in the native input and request records. Checked callback preservation, the two clock boundaries, 65,536 sanitizer sequences and 864 SDK checks per profile. All 14 replays matched 413 RAM/GX pairs, 3,440 player samples and save trees. |
| Phase 3/4 E1 Bluetooth HID | Linux 2027-01-01 | Codex | Adapted Broadcom hidh_conn.c from ogws for 16 native device records and the shared BT_HDR pool. Verified 320 CPU comparisons, 65,536 sanitizer sequences, 866 SDK tests per profile and 14 replays with 413 RAM/GX pairs, 3,440 player samples and matching saves. |
| Phase 3/4 E1 Bluetooth L2CAP | Linux 2027-01-01 | Codex | Reused Broadcom's L2CAP code from ogws for eight service records, ten channels, four links and the controller credit window. Verified 286 CPU comparisons per profile, 65,536 sanitizer sequences, 869 SDK tests per profile and 14 replays with 413 RAM/GX pairs, 3,440 player samples and matching saves. |
| Phase 3/4 E1 Bluetooth packet framing | Linux 2027-01-01 | Codex | Shared BT_HDR across HCI, HID and L2CAP. Reused Broadcom command, data and receive framing from ogws. Verified 338 CPU comparisons and 873 SDK tests per profile, 65,536 sanitizer sequences and 14 replays with 413 RAM/GX pairs, 3,440 player samples and matching saves. |
| Phase 3/4 E1 Bluetooth manager | Linux 2027-01-01 | Codex | Adapted Broadcom C from ogws for four ACL links, controller features, power requests and two listeners. Each profile passed 188 CPU comparisons and 876 SDK tests. All 14 replays matched 413 RAM/GX pairs, 3,440 player samples and saves. |
| Phase 3/4 E1 application HID host | Linux 2027-01-01 | Codex | Reused Broadcom BTA HID C from ogws for 16 native devices, the reverse map and typed requests. Each profile passed 616 CPU comparisons and 879 SDK tests. All 14 replays matched 413 RAM/GX pairs, 3,440 player samples and saves. |
| Phase 3/4 E1 Bluetooth peers and services | Linux 2027-01-01 | Codex | Adapted Broadcom C from ogws for 16 peer and 24 service records shared by registration, access and callbacks. Each profile passed 1,069 CPU comparisons and 883 SDK tests. All 14 replays matched 413 RAM/GX pairs, 3,440 player samples and saves. |
| Phase 4 E1 Bluetooth runtime | Linux 2027-01-01 | Codex | Shared BTM records at 256 access sites. All 38 callers passed 4,627 CPU comparisons in each mode. Both strict runs and 11 maps matched initially. All four 7-3 repeats matched despite the existing matrix write fault. |
| Phase 4 E1 camera matrix | Linux 2027-01-01 | Codex | Moved the rail camera and callback arguments into their original guest frame. Verified 4,096 inputs and 208 differential cases. Four 7-3 runs agreed without matrix faults. The PowerPC reference differed only in stack data and DVD timestamps at three checkpoints. |
| Phase 4 E1 HID and ACL records | Linux 2027-01-01 | Codex | Shared application, transport and ACL data across 379 generated view sites using 17 existing C routines. All 92 callers passed 8,913 comparisons in each mode. Both strict runs and 12 maps matched. |
| Phase 4 E1 HID SDP callback | Linux 2027-01-01 | Codex | Kept the message at r1+8 and restored three saved registers. Two notification failures cleared. At 160 seeds both modes matched 32,902 cases with three inconclusive routines. |
| Phase 4 E1 Bluetooth packets | Linux 2027-01-01 | Codex | Shared BT_HDR and HCI records across 682 view sites. Used Broadcom C for all 59 command headers and four queue reads. Corrected three overlapping buffers. All 192 routines passed at 40 seeds. |
| Phase 4 E1 L2CAP | Linux 2027-01-01 | Codex | Shared native links, channels, services and GAP callbacks at 275 sites. Reused the Broadcom allocator, PSM check and signaling writer. Paired callback copies cleared seven failures at 512 seeds. |
| Phase 3 E1 SDK single steps | Linux 2027-01-01 | Codex | Reused checked CPU operations and native SDK transfers at 60 E1 addresses. Across twelve map runs the interpreter count inside the SDK range fell from 6,934 to zero. The 23,061,809 interpreted instructions elsewhere were unchanged. |
| Phase 4 E1 WPAD command queues | Linux 2027-01-01 | Codex | Shared eight queue descriptors, the command decoder, counters and motor flags with the native SDK. Reused ogws queue operations. All 21 affected routines passed at 512 seeds, up from 17. |
| Phase 4 E1 WPAD and KPAD records | Linux 2027-01-01 | Codex | Converted 269 fields across three controller layouts and shared ogws input operations. All 85 comparison reports matched their baseline at 40, 160 and 512 seeds, including six routines with existing discrepancies. |
| Phase 4 E1 controller reports and filters | Linux 2027-01-01 | Codex | Corrected split report reads, rotation calls, acceleration limits and pointing arithmetic. The six affected routines went from 39 failures to zero at 2,048 seeds. All 85 controller routines passed at 512 seeds. |
| Phase 4 E1 IOS and ISFS records | Linux 2027-01-01 | Codex | Shared native request, queue, profile, heap, vector and filesystem records. Reused ogws IPC and allocation operations. All 49 routines passed at 512 seeds. The filesystem callback passed 2,048 checks after correcting release bounds and destination reloads. |
| Phase 4 E1 DVD command and file records | Linux 2027-01-01 | Codex | Reused ogws read and inquiry setup. Runtime, stream copy and direct SDK share command and file records. All 41 routines passed at 512 seeds. Corrected the sector shift and table reload in DVDFastOpen, which went from three failures to 2,048 valid matches. |
| Phase 4 E1 NAND records | Linux 2027-01-01 | Codex | Shared file and request records with ogws path, permission, status and banner helpers. Fixed three callback alias cases. All 58 routines passed at 512 seeds and the full gate matched 98 RAM hashes. |
| Phase 4 E1 GX light records | Linux 2027-01-01 | Codex | Shared native light colors and vectors. Reused ogws spotlight and distance attenuation. Corrected operation ordering and aliased direction reads. All 16 routines passed at 2,048 seeds and both repaired routines passed at 8,192. |
| Phase 4 E1 OS threads and mutexes | Linux 2027-01-01 | Codex | Shared thread, queue, context flag and mutex records. Reused ogws thread defaults and scheduler operations. Restored lock call and store order. Both locks passed at 8,192 seeds with zero flagged cases. Thread exit matched both RAM snapshots. |
| v0.0.1 testing | 2027-01-01 | Codex | Shared Windows and CachyOS BYOG prompt with disc validation and saved selection. Clean E1 replay matched 98 RAM and GX checkpoint pairs with empty generated tables. |
| Flagpole crash fix (`0x8013FCE0`) | Linux 2027-01-01 | Antigravity | Preserved `dAcPy_c::setDemoGoal` `r3` return value and `f1` double width, and switched `n_8013fce0` to `Kind::Word`. `diff-test` passed 512/512 seeds (2/2 branches), lockstep passed 133,378/0 through 1-1 flagpole to map, and direct mode + Vulkan EFB + autosave cleared 1-1 with 0 faults. |
| Slope collision fix (`0x800774A0`, `0x80077650`, `0x800776F0`) | Linux 2027-01-01 | Antigravity | Preserved the full 64-bit `r3:r4` `BGCheckData` pair across `dBg_c::CvtBgCheckFromUnitNo`, `GetBgCheckData`, and `GetUnitTypeInfo`, and moved their adapters to `HandKind::Pair`. `diff-test` (512 seeds) and `native-hooks` tests (114/114) passed; direct mode matched the interpreter up and down slopes in 1-2 and 1-1:0:5 (0 bodies disabled), and lockstep passed 132,530/0 (1-2) and 132,408/0 (1-1:0:5). |
| Expand E1 FPU-off integer-leaf fast path | Linux 2027-01-01 | Antigravity | Added FPU+EE-off direct/nested `PPCMfmsr`/`PPCMtmsr` (`0x801A9B20`/`0x801A9B30`), top-level checked sync dispatch (`GKI_*`, `OSSetCurrentContext`, etc.), checked `OSGetTime` (`0x801B5FB0`), and the 6 pure-integer 64-bit runtime leaves in `fp_off.rs`. `hle-os` (1,305/1,305) and `native-hooks` (114/114) tests passed; 7,200-frame 1-1 FPU-off skips dropped 66.3% (`13.23M` -> `4.46M`) with identical player positions vs `FP_LEAVES=0`. |
| Native AXFXDelay and FPU-off AX mixer helpers | Linux 2027-01-01 | Antigravity | Added bit-exact integer `AXFXDelayExpCallback` (`0x801A5C10`) and `AXFXDelayExpCallbackDpl2` (`0x801A6580`) in `crates/hle-os/src/axfx_delay.rs` via `replace()`, added six pure-integer AX/cache helpers (`0x801A08F0`, `0x801A0E90`, `0x801A2270`, `0x801A2B10`, `0x801AC4D0`, `0x801AC500`) to `fp_off::DOL`, and short-circuited `DC_LOOPS` in `call_in_place`. `hle-os` tests passed (1,310/1,310); muted 7,200-frame 1-1 cut total guest instructions 23.9% (`1.486B` -> `1.131B`), `native_sdk` 31.1% (`1.130B` -> `778.0M`), and `interpreted` 7.8% (`45.96M` -> `42.37M`) with bit-for-bit identical WAV output. |
| Second pass on E1 FPU-off skips | Linux 2027-01-01 | Antigravity | Added checked FPU+EE-off `USB_LOG` (`0x801EE9A0`), allowed top-level FPU+EE-off `WAKE_THREAD` (`0x801B5D80`), and added `0x801AB2F0`, `0x801F9C10`, `0x801FF91C`, `0x80225770` to `fp_off::DOL`. `hle-os` tests passed (1,310/1,310); muted 7,200-frame 1-1 cut `fpu_off` skips 30.2% (`4.225M` -> `2.949M`, -77.7% vs original `13.23M`) and `native_sdk` 7.2% (`778.0M` -> `722.2M`) with bit-for-bit identical WAV output. |
| Strip recomp features & game tweaks | Linux 2027-01-01 | Antigravity | Removed F10 egui Settings UI, in-game menu patches, clickable menus, gameplay tweaks/cheats, P1 character picker, practice tools/speed stretch, LAN/co-op camera/multi-window wiring, BT passthrough/Wii Remotes/motion toggles, and auto-updater UI while preserving display/graphics, audio, mods, keybinds (+ Smart Spin/Mouse Gyro/Reverse Tilt), and language settings. `hle-os` (1,305/1,305), `frontend` (170/170, 0 warnings), `ppc-recomp` (3/3), and muted 7,200-frame 1-1 smoke run passed. |
| Direct-mode E1 `strcmp` (`0x802E1AB4`) | Linux 2027-01-01 | Antigravity | Extended `crates/hle-os/src/nested_strcmp.rs` to exact volatile CPU parity (`r0`, `r3..=r8`, `cr0`, `ctr`, `xer`, cycles) for both top-level and nested direct-mode calls without slice-boundary fallbacks into PPC `strcmp`. `hle-os` (1,307/1,307) passed; muted 7,200-frame 1-1 removed all `strcmp` profile entries (`0x802e1bc0`/`0x802e1ba8`/`0x802e1b5c`, 2.8% -> 0.0%), cut `native_sdk` by 10.25M and wall time 5.0% (`56.53s` -> `53.73s`) with bit-for-bit identical WAV output. |
| Direct-mode E1 `OSLockMutex`/`OSUnlockMutex` & cross-thread IRQ mask | Linux 2027-01-01 | Antigravity | Enabled checked uncontended `OSLockMutex` (`0x801B2E60`) and `OSUnlockMutex` (`0x801B2F40`) for top-level/nested calls with `FP`/`EE` on or off (`poll_in_place()` across slice boundaries), and enabled `try_direct_interrupt_mask` (`0x801B1140`/`60`/`80`) on `other_thread` calls. `hle-os` (1,308/1,308) passed; muted 7,200-frame 1-1 cleared `0x801b2fec` (`1.3%` -> `0.0%`), cut `0x801b1140` (`0.8%` -> `0.5%`), `native_sdk` by 39.3M (`712.1M` -> `672.8M`), and `other_thread` skips 41.7% (`357.7k` -> `208.5k`). |
| Direct-mode E1 BT/WPAD periodic tick & GKI messaging | Linux 2027-01-01 | Antigravity | Added 15 pure-integer WPAD/USB/BT routines (`__wpadManageHandler` `0x801DEB70`, `_intrBlkCtrlIsoCb` `0x801EEC10`, `WUDiHidHostEventCallback` `0x801F6480`, etc.) to `fp_off::DOL`, enabled FPU-off Rust-to-Rust nested dispatch in `call_in_place()`, added checked `GKI_send_event` (`0x801F8670`), and extended `GKI_send_msg`/`bta_sys_sendmsg` for live `FP|EE` and `other_thread`. `hle-os` (1,309/1,309) passed; muted 7,200-frame 1-1 cleared `0x801df44c`/`0x801df0c0`/`0x801eecdc`/`0x801f692c`/`0x801b1194`/`0x802dcd98` (4.9% -> 0.0%), cut `native_sdk` by 55.3M (`672.8M` -> `617.4M`), `interpreted` by 1.56M, and `fpu_off` skips 16.6% (`2.916M` -> `2.431M`) with bit-for-bit identical WAV output. |
| Title-screen overlap fix (`0x800743D0`, `0x80073B40`) | Linux 2027-01-01 | Antigravity | Fixed `dBc_c::_checkObjWallLoop` (`0x800743D0`) and `dBc_c::_checkObjHeadLoop` (`0x80073B40`) in `src/stage/bc.rs` to return the `u32` collision hit flag in `r3` and switched `n_80073b40`/`n_800743d0` to `Kind::Word`. Muted 2,400-frame title-screen lockstep passed `108,723 / 0`, and direct nested mode restored exact 24.0-unit four-player formation matching the interpreter. |
| Direct-mode E1 PTMF thunk (`0x802DCBFC`) & native self-recursion | Linux 2027-01-01 | Antigravity | Added checked single-shot `__ptmf_scall` (`0x802DCBFC`) resolver chaining directly into `run_native(target)` and replaced the blanket `pc == native_frame.0` self-call block with a shim-only check plus `MAX_DIRECT_DEPTH = 128` cap so `nw4r::lyt::Pane` (`0x802ABA60`/`0x802ABD60`/`0x802ABE00`) and other recursive bodies recurse natively. `hle-os` (1,310/1,310) passed; muted 7,200-frame 1-1 cleared `0x802dcbfc`/`0x802dcc14`/`0x802abd14`/`0x802abe64`/`0x802abdbc` (2.8% -> 0.0%), cut `native_sdk` by 110.9M (`617.4M` -> `506.5M`), `interpreted` by 1.44M, and total guest instructions to `971.6M` (-74.1M). |
