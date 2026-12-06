//! Verifies E1 NW4R DVD stream reads and qualifies their guest AX ring copies.

use game_version::Version;
use hw::{
    ax::{FMT_ADPCM, FMT_PCM8, FMT_PCM16, FRAME, pb},
    brstm::{AdpcmChannel, Brstm, BrstmCodec, BrstmRing},
};

use crate::{native_memcpy::NativeCopy, System, CURRENT_THREAD, MEMCPY, MEMCPY_END};

const STAGING: u32 = 0x8041_2FA0;
const STAGING_BYTES: u32 = 0x4000;
const VPB_BYTES: u32 = 0x168;
const VPB_IMAGE: usize = 0x28;
const VPB_LOOP_DIRTY: u32 = 0x3800;
const VPB_ADPCM_LOOP_DIRTY: u32 = VPB_LOOP_DIRTY | 0x40108;
const VPB_ADDRESS_AND_DECODER_DIRTY: u32 = 0x8400;
const VPB_STEREO_MIX_DIRTY: u32 = 0x0080_0112;
const AX_STEREO_MIX_OWNER_GAINS: [u32; 4] = [0x1E, 0x20, 0x24, 0x26];
const AX_MANAGER: u32 = 0x803F_C810;
const AX_MANAGER_READY: u32 = 0x8042_ACEC;
const AX_ZERO_BUFFER: u32 = 0x803F_C500;
const AX_ZERO_BYTES: usize = 0x100;
const STREAM_MUTEX: u32 = 0x8041_6FA0;
const LOAD_STREAM_DATA: std::ops::Range<u32> = 0x8027_D960..0x8027_DBD0;
// Reviewed E1 StrmPlayer::Prepare and StrmPlayer::Stop. Both receive the
// player in r3 and change its FileStream lifetime (+0x808).
const STREAM_LIFETIME_ENTRIES: [u32; 2] = [0x8027_CD20, 0x8027_D160];
const DVD_FILE_READ: u32 = 0x8022_A1F0;
const LOCKED_DVD_FILE_READ: u32 = 0x8022_A750;

/// Registers at `StrmPlayer::LoadStreamData` and the observed virtual read result.
/// Capture the result before the staging buffer or ring slot is reused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct E1StreamRefill {
    /// `r3` before `LoadStreamData`.
    pub player: u32,
    /// `r4` before `LoadStreamData`.
    pub file_stream: u32,
    /// `r5` before adding the player's file offset prefix.
    pub offset: u32,
    /// `r7` before `LoadStreamData`.
    pub bytes_per_channel: u32,
    /// `r8` before `LoadStreamData`.
    pub slot: u32,
    /// Result of the FileStream read before either copy.
    pub bytes_read: u32,
}

pub type E1StereoRefill = E1StreamRefill;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerifiedStereoRefill {
    /// Byte address of the file in the mounted partition.
    pub partition_file_start: u64,
    pub block: usize,
    pub ring_buffers: [u32; 2],
}

struct E1VerifiedRead {
    partition_file_start: u64,
    block: usize,
    ring_buffers: [u32; 2],
    codec: BrstmCodec,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct E1ChannelBatch {
    first: usize,
    count: usize,
    file_channels: usize,
    active_channels: usize,
}

impl E1ChannelBatch {
    const MONO: Self = Self {
        first: 0,
        count: 1,
        file_channels: 1,
        active_channels: 1,
    };
    const STEREO: Self = Self {
        first: 0,
        count: 2,
        file_channels: 2,
        active_channels: 2,
    };

    fn new(
        first: usize,
        count: usize,
        file_channels: usize,
        active_channels: usize,
    ) -> Option<Self> {
        (first.is_multiple_of(2)
            && first < active_channels
            && active_channels <= file_channels
            && file_channels <= 16
            && count == (active_channels - first).min(2))
        .then_some(Self {
            first,
            count,
            file_channels,
            active_channels,
        })
    }

    fn matches_counts(self, player: &[u8]) -> bool {
        word(player, 0xC8) as usize == self.file_channels
            && word(player, 0x810) as usize == self.active_channels
    }

    fn read_offset(self, observed: E1StreamRefill, prefix: u32) -> Option<u32> {
        observed
            .offset
            .checked_add(prefix)?
            .checked_add(observed.bytes_per_channel.checked_mul(self.first as u32)?)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct E1AxRingObservation {
    player: u32,
    file_stream: u32,
    file_key: [u32; 3],
    slot: u32,
    block: usize,
    block_offset: usize,
    data_prefix: u16,
    width: usize,
    file_channels: usize,
    active_channels: usize,
    codec: BrstmCodec,
    generation: u64,
    ram_epoch: u32,
}

impl E1AxRingObservation {
    fn same_stream_as(self, other: Self) -> bool {
        Self {
            slot: other.slot,
            block: other.block,
            block_offset: other.block_offset,
            width: other.width,
            ..self
        } == other
    }
}

/// One observed E1 read and its copies, retained before staging is reused.
pub struct E1AxRingBatch {
    ring: E1AxRingObservation,
    channels: E1ChannelBatch,
    ring_buffers: [u32; 2],
    data: Box<[u8]>,
    voices: Vec<E1AxVoice>,
    pending_flags: [u8; 2],
    adpcm_predictor_update: bool,
}

/// Ordered slot-zero copy receipts observed before and after predictor publication.
pub struct E1AdpcmRefill<'a>(&'a [E1AxRingBatch]);

/// Clean live parameter blocks before the guest updates a mounted PCM16 pair.
pub struct E1Pcm16RunState<'a> {
    publication: &'a E1StereoAxPublication,
    period: u32,
    paused: bool,
    cpu: [[u8; pb::SIZE]; 2],
    dsp: [[u8; pb::SIZE]; 2],
    owner_mix: [Option<[u16; 4]>; 2],
}

impl E1AxRingBatch {
    fn same_stream_as(&self, other: &Self) -> bool {
        self.ring.same_stream_as(other.ring) && self.voices == other.voices
    }

    fn retain(&self) -> E1AxRetainedBatch {
        E1AxRetainedBatch {
            ring: self.ring,
            channels: self.channels,
            buffers: self.ring_buffers,
            data: self.data.clone(),
        }
    }
}

/// Expected CPU and DSP parameter blocks for the observed active prefix.
pub struct E1AxPublication<const N: usize> {
    ring: E1AxRingObservation,
    voices: [E1AxPublishedVoice; N],
    retained: Vec<E1AxRetainedBatch>,
    update: Option<E1AxPlaybackUpdate>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum E1AxPlaybackUpdate {
    AdpcmMountedHead,
    AdpcmRefillPredictor,
    SeekPrefill(u32),
    Pcm16RunState {
        period: u32,
        paused: bool,
        mix: Option<E1StereoMixBuses>,
    },
    TerminalStop(u32),
}

enum E1Pcm16Update {
    RunState(bool),
    Ratio(u32),
    Envelope,
    StereoMix { targets: [[u16; 4]; 2], buses: E1StereoMixBuses },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum E1StereoMixBuses {
    Main,
    MainAndAuxA,
}

impl E1StereoMixBuses {
    fn routes(self) -> usize {
        match self {
            Self::Main => 2,
            Self::MainAndAuxA => 4,
        }
    }

    fn control_mask(self) -> u32 {
        match self {
            Self::Main => 7,
            Self::MainAndAuxA => 0x0007_0007,
        }
    }
}

#[derive(Clone)]
struct E1AxRetainedBatch {
    ring: E1AxRingObservation,
    channels: E1ChannelBatch,
    buffers: [u32; 2],
    data: Box<[u8]>,
}

struct E1AxPublishedVoice {
    voice: E1AxVoice,
    buffer: u32,
    data: Box<[u8]>,
    source_image: [u8; pb::SIZE],
    dsp_image: [u8; pb::SIZE],
    loop_windows: Option<[std::ops::RangeInclusive<u32>; 2]>,
}

pub type E1StereoAxPublication = E1AxPublication<2>;

/// Every voice in the observation reached its expected CPU and DSP state.
pub struct VerifiedE1AxPublication<'a, const N: usize>(&'a E1AxPublication<N>);

pub type VerifiedE1StereoAxPublication<'a> = VerifiedE1AxPublication<'a, 2>;

impl<const N: usize> VerifiedE1AxPublication<'_, N> {
    pub fn parameter_blocks(&self) -> [u32; N] {
        std::array::from_fn(|i| self.0.voices[i].voice.destination)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct E1AxVoice {
    source: u32,
    destination: u32,
    ax_voice: u32,
    voice: u32,
    track: u32,
    row: u32,
}

pub(super) struct E1RingCopy {
    copy: NativeCopy,
    waiting: Option<E1QueuedRingCopy>,
    pending: Option<E1RingCopyBatch>,
}

impl E1RingCopy {
    pub(super) fn active(&self) -> bool {
        self.waiting.is_some() || self.pending.is_some()
    }

    fn retire_at_lifetime_entry(&mut self, pc: u32, player: u32) {
        if !STREAM_LIFETIME_ENTRIES.contains(&pc) {
            return;
        }
        // This only revokes a trial. The loaded PPC still owns every
        // teardown or prepare side effect, including at a patched entry.
        if self
            .waiting
            .as_ref()
            .is_some_and(|trial| trial.expected.player == player)
        {
            self.waiting = None;
        }
        if self
            .pending
            .as_ref()
            .is_some_and(|trial| trial.observed.player == player)
        {
            self.pending = None;
        }
    }
}

struct E1QueuedRingCopy {
    file: Box<[u8]>,
    expected: E1StreamRefill,
    channels: E1ChannelBatch,
    voices: Vec<E1AxVoice>,
    file_key: [u32; 3],
    epoch: u32,
    read: E1ReadState,
}

enum E1ReadState {
    Waiting,
    Returning(E1ReadFrame),
    Completed(E1ReadFrame),
}

#[derive(Clone, Copy)]
struct E1ReadFrame {
    return_pc: u32,
    thread: u32,
    stack: u32,
    descriptor: [u32; 4],
}

struct E1RingCopyBatch {
    observed: E1StreamRefill,
    channels: E1ChannelBatch,
    thread: u32,
    frame: u32,
    return_pc: u32,
    epoch: u32,
    codec: BrstmCodec,
    buffers: [u32; 2],
    voices: Vec<E1AxVoice>,
    file_identity: [u32; 4],
    staging: Box<[u8]>,
    next: usize,
}

impl System {
    /// Matches an observed, completed E1 two-channel copy to a validated BRSTM
    /// and its mounted DVD extent. Run after both guest copies and before any
    /// other read of the shared staging buffer. This diagnostic rereads the
    /// supplied file's extent in bounded chunks and leaves guest state intact.
    /// The caller records the actual read event and tracks slot generations.
    pub fn verify_e1_stereo_refill(
        &self,
        file: &[u8],
        observed: E1StereoRefill,
    ) -> Option<VerifiedStereoRefill> {
        let refill = self.verify_e1_ring_read(file, observed, E1ChannelBatch::STEREO)?;
        let width = observed.bytes_per_channel as usize;
        let staged = self.mem.ram(STAGING, 2 * width)?;
        for (i, addr) in refill.ring_buffers.into_iter().enumerate() {
            if self.mem.ram(addr, width)? != &staged[i * width..(i + 1) * width] {
                return None;
            }
        }
        Some(VerifiedStereoRefill {
            partition_file_start: refill.partition_file_start,
            block: refill.block,
            ring_buffers: refill.ring_buffers,
        })
    }

    fn verify_e1_ring_read(
        &self,
        file: &[u8],
        observed: E1StreamRefill,
        channels: E1ChannelBatch,
    ) -> Option<E1VerifiedRead> {
        if self.version != Version::E1 {
            return None;
        }
        let stream = BrstmRing::parse(file).ok()?;
        let codec = stream.codec();
        let p = self.mem.ram(observed.player, 0x850)?;
        let [vtable, position, file_words, length] =
            self.e1_file_identity(observed.player, observed.file_stream)?;
        self.e1_dvd_reader(vtable)?;
        if word(p, 0xC0) != e1_stream_mode(codec)
            || !channels.matches_counts(p)
            || stream.channel_count() != channels.file_channels
            || length as usize != file.len()
        {
            return None;
        }

        let data_prefix = u16::from_be_bytes(p[0xD0..0xD2].try_into().ok()?);
        let offset = channels.read_offset(observed, u32::from(data_prefix))?;
        let count = observed
            .bytes_per_channel
            .checked_mul(channels.count as u32)?;
        if observed.bytes_read != count
            || count > STAGING_BYTES
            || offset & 3 != 0
            || offset.checked_add(count)? != position
        {
            return None;
        }
        let staged = self.mem.ram(STAGING, count as usize)?;
        let width = observed.bytes_per_channel as usize;
        let block_offset = observed.offset.checked_add(u32::from(data_prefix))?;
        let block = stream.match_active_ring_batch(
            block_offset as usize,
            width,
            staged,
            channels.first,
            channels.active_channels,
        )?;
        let ring_buffers = self.e1_ring_targets(observed.player, observed.slot, width, channels)?;
        let partition_file_start = self.match_mounted_file(file, file_words)?;
        Some(E1VerifiedRead {
            partition_file_start,
            block,
            ring_buffers,
            codec,
        })
    }

    fn match_mounted_file(&self, file: &[u8], file_words: u32) -> Option<u64> {
        let hw = self.hw.try_borrow().ok()?;
        let disc = &hw.ios.disc;
        let fst = disc.fst();
        let entries = word(fst, 8) as usize;
        if !fst
            .get(..entries.checked_mul(12)?)?
            .as_chunks::<12>()
            .0
            .iter()
            .any(|entry| {
                entry[0] == 0
                    && word(entry, 4) == file_words
                    && word(entry, 8) as usize == file.len()
            })
        {
            return None;
        }
        let partition_file_start = u64::from(file_words) << 2;
        let mut chunk = [0; 0x4000];
        for (i, expected) in file.chunks(chunk.len()).enumerate() {
            let byte_offset = partition_file_start + (i * chunk.len()) as u64;
            let actual = &mut chunk[..expected.len()];
            if !disc.read(byte_offset, actual) || actual != expected {
                return None;
            }
        }
        Some(partition_file_start)
    }

    /// Arms only the first and second copy calls of one observed E1 refill.
    /// Call with the guest stopped at the first memcpy entry, after the actual
    /// FileStream completion. With the stream mutex held in the same guest
    /// frame, both calls are checked against the validated file and AX owners.
    /// [`Self::run_field`] accounts eligible copies and runs every other guest
    /// operation through the ordinary dispatcher. A declined copy disarms the
    /// batch and executes the guest body. Restoring a checkpoint also disarms it.
    pub fn arm_e1_stereo_ring_copy(
        &mut self,
        file: &[u8],
        observed: E1StereoRefill,
        sources: [u32; 2],
    ) -> bool {
        if !self.can_arm_e1_ring_copy() {
            return false;
        }
        let Some(batch) = self.plan_e1_ring_copy(file, observed, E1ChannelBatch::STEREO, &sources)
        else {
            return false;
        };
        self.e1_ring_copy_state().pending = Some(batch);
        true
    }

    /// Waits for the next matching E1 FileStream read and first ring copy
    /// during [`Self::run_field`]. The supplied binding names the stream,
    /// expected slot and read length, and both source VPBs in file order.
    /// `expected.bytes_read` is compared with the observed virtual return.
    /// The first qualified copy consumes the binding. Discard it explicitly
    /// when the caller changes stream generations or abandons the load.
    pub fn queue_e1_stereo_ring_copy(
        &mut self,
        file: &[u8],
        expected: E1StereoRefill,
        sources: [u32; 2],
    ) -> bool {
        self.queue_e1_ring_copy(file, expected, E1ChannelBatch::STEREO, &sources)
    }

    /// Queues one E1 mono BRSTM refill, with the source VPB for channel zero.
    /// The reader must return exactly one full channel stride. [`Self::run_field`]
    /// qualifies only the single ring copy following the observed read.
    pub fn queue_e1_mono_ring_copy(
        &mut self,
        file: &[u8],
        expected: E1StreamRefill,
        source: u32,
    ) -> bool {
        self.queue_e1_ring_copy(file, expected, E1ChannelBatch::MONO, &[source])
    }

    /// Queues a caller-supplied binding after matching its captured partition
    /// byte address and BRSTM snapshot to the currently mounted E1 disc.
    pub fn queue_e1_mounted_ring_copy(
        &mut self,
        partition_file_start: u64,
        file: &[u8],
        expected: E1StreamRefill,
        sources: &[u32],
    ) -> Result<(), &'static str> {
        let channels = E1ChannelBatch::new(0, sources.len(), sources.len(), sources.len())
            .ok_or("expected one or two source VPBs")?;
        self.queue_e1_mounted_ring_batch(partition_file_start, file, expected, channels, sources)
    }

    /// Queues one captured E1 loader batch from a multichannel BRSTM.
    /// `first_channel` is the zero-based file channel at an even batch boundary.
    /// The supplied VPBs must match the entire batch in file order. The refill
    /// offset still names the block and the observed read count names the batch.
    /// For a configured active prefix, the block offset still uses the full file width.
    pub fn queue_e1_mounted_channel_batch_ring_copy(
        &mut self,
        partition_file_start: u64,
        file: &[u8],
        expected: E1StreamRefill,
        first_channel: usize,
        sources: &[u32],
    ) -> Result<(), &'static str> {
        let stream = BrstmRing::parse(file).map_err(|_| "invalid or unsupported BRSTM")?;
        let player = self
            .mem
            .ram(expected.player, 0x814)
            .ok_or("the stream player is outside guest RAM")?;
        let channels = E1ChannelBatch::new(
            first_channel,
            sources.len(),
            stream.channel_count(),
            word(player, 0x810) as usize,
        )
        .ok_or("source VPBs do not cover an E1 loader batch")?;
        self.queue_e1_mounted_ring_batch(partition_file_start, file, expected, channels, sources)
    }

    fn queue_e1_mounted_ring_batch(
        &mut self,
        partition_file_start: u64,
        file: &[u8],
        expected: E1StreamRefill,
        channels: E1ChannelBatch,
        sources: &[u32],
    ) -> Result<(), &'static str> {
        let disc_version = self
            .hw
            .try_borrow()
            .ok()
            .and_then(|hw| Version::from_boot_bin(&hw.ios.disc.header));
        if disc_version != Some(Version::E1) {
            return Err("the mounted disc is outside E1");
        }
        let [_, _, file_words, length] = self
            .e1_file_identity(expected.player, expected.file_stream)
            .ok_or("the captured FileStream is not the player's live DVD descriptor")?;
        if u64::from(file_words) << 2 != partition_file_start || length as usize != file.len() {
            return Err("the captured DVD file extent differs from the live descriptor");
        }
        if self.match_mounted_file(file, file_words) != Some(partition_file_start) {
            return Err("the BRSTM snapshot differs from the file at the mounted FST extent");
        }
        if self
            .e1_ring_targets(
                expected.player,
                expected.slot,
                expected.bytes_per_channel as usize,
                channels,
            )
            .is_none()
            || !self.queue_e1_ring_copy(file, expected, channels, sources)
        {
            return Err("the live ring, read length, or source VPBs did not qualify");
        }
        Ok(())
    }

    fn queue_e1_ring_copy(
        &mut self,
        file: &[u8],
        expected: E1StreamRefill,
        channels: E1ChannelBatch,
        sources: &[u32],
    ) -> bool {
        if !self.can_arm_e1_ring_copy()
            || expected.bytes_read == 0
            || expected.bytes_read > STAGING_BYTES
            || expected.bytes_per_channel.checked_mul(sources.len() as u32)
                != Some(expected.bytes_read)
            || !BrstmRing::parse(file)
                .is_ok_and(|stream| stream.channel_count() == channels.file_channels)
        {
            return false;
        }
        let (Some(voices), Some(descriptor)) = (
            self.e1_ax_voices(expected.player, channels, sources),
            self.e1_file_identity(expected.player, expected.file_stream),
        ) else {
            return false;
        };
        if descriptor[3] as usize != file.len() || self.e1_dvd_reader(descriptor[0]).is_none() {
            return false;
        }
        let epoch = self.mem.code_epoch();
        self.e1_ring_copy_state().waiting = Some(E1QueuedRingCopy {
            file: file.into(),
            expected,
            channels,
            voices,
            file_key: e1_dvd_file_key(descriptor),
            epoch,
            read: E1ReadState::Waiting,
        });
        true
    }

    fn e1_ring_copy_state(&mut self) -> &mut E1RingCopy {
        if self.e1_ring_copy.is_none() {
            self.blocks.add_stops(&STREAM_LIFETIME_ENTRIES);
        }
        self.e1_ring_copy.get_or_insert_with(|| E1RingCopy {
            copy: NativeCopy::new(MEMCPY.0..MEMCPY_END),
            waiting: None,
            pending: None,
        })
    }

    fn can_arm_e1_ring_copy(&self) -> bool {
        self.version == Version::E1
            && self.recomp.is_none()
            && self.memcpy_validator.is_none()
            && !self.in_native
            && !self.e1_ring_copy.as_ref().is_some_and(E1RingCopy::active)
    }

    pub(super) fn observe_e1_ring_lifetime(&mut self, pc: u32) {
        if let Some(copy) = self.e1_ring_copy.as_mut() {
            copy.retire_at_lifetime_entry(pc, self.cpu.gpr[3]);
        }
    }

    pub(super) fn observe_e1_ring_read(&mut self, pc: u32) {
        let Some(copy) = self.e1_ring_copy.as_mut() else {
            return;
        };
        copy.retire_at_lifetime_entry(pc, self.cpu.gpr[3]);
        let Some(waiting) = copy.waiting.as_ref() else {
            return;
        };
        if self.mem.code_epoch() != waiting.epoch {
            copy.waiting = None;
            return;
        }
        if pc != MEMCPY.0
            && !matches!(pc, DVD_FILE_READ | LOCKED_DVD_FILE_READ)
            && !matches!(&waiting.read, E1ReadState::Returning(frame) if pc == frame.return_pc)
        {
            return;
        }
        let mut waiting = copy.waiting.take().unwrap();
        let expected = waiting.expected;
        let Some(descriptor) = self.e1_file_identity(expected.player, expected.file_stream) else {
            return;
        };
        if e1_dvd_file_key(descriptor) != waiting.file_key {
            return;
        }
        if let Some(frame) = self.e1_read_entry(pc, &waiting, descriptor) {
            waiting.read = E1ReadState::Returning(frame);
        } else {
            match &waiting.read {
                E1ReadState::Returning(frame)
                    if pc == frame.return_pc && self.e1_read_frame_matches(frame) =>
                {
                    waiting.read = if self.cpu.gpr[3] == waiting.expected.bytes_read {
                        E1ReadState::Completed(*frame)
                    } else {
                        E1ReadState::Waiting
                    };
                }
                E1ReadState::Completed(frame)
                    if pc == MEMCPY.0 && self.e1_read_frame_matches(frame) =>
                {
                    let mut completed = frame.descriptor;
                    completed[1] += waiting.expected.bytes_read;
                    if descriptor == completed {
                        let sources: Vec<_> =
                            waiting.voices.iter().map(|voice| voice.source).collect();
                        if let Some(batch) = self.plan_e1_ring_copy(
                            &waiting.file,
                            waiting.expected,
                            waiting.channels,
                            &sources,
                        ) {
                            if batch.voices == waiting.voices {
                                self.e1_ring_copy_state().pending = Some(batch);
                            }
                            return;
                        }
                    }
                }
                _ => {}
            }
        }
        self.e1_ring_copy_state().waiting = Some(waiting);
    }

    fn e1_read_entry(
        &self,
        pc: u32,
        waiting: &E1QueuedRingCopy,
        descriptor: [u32; 4],
    ) -> Option<E1ReadFrame> {
        let expected = waiting.expected;
        if !matches!(pc, DVD_FILE_READ | LOCKED_DVD_FILE_READ)
            || self.cpu.gpr[3..6] != [expected.file_stream, STAGING, expected.bytes_read]
        {
            return None;
        }
        let return_pc = self.cpu.lr;
        let site = return_pc.checked_sub(4)?;
        if site & 3 != 0
            || !LOAD_STREAM_DATA.contains(&site)
            || word(self.mem.ram(site, 4)?, 0) != 0x4E80_0421
        // bctrl through the FileStream vtable
        {
            return None;
        }
        let prefix = word(self.mem.ram(expected.player.checked_add(0xD0)?, 4)?, 0) >> 16;
        let offset = waiting.channels.read_offset(expected, prefix)?;
        if self.e1_dvd_reader(descriptor[0])? != pc
            || descriptor[1] != offset
            || offset.checked_add(expected.bytes_read)? > descriptor[3]
        {
            return None;
        }
        Some(E1ReadFrame {
            return_pc,
            thread: self.e1_stream_mutex_owner()?,
            stack: self.cpu.gpr[1],
            descriptor,
        })
    }

    fn e1_read_frame_matches(&self, frame: &E1ReadFrame) -> bool {
        self.cpu.gpr[1] == frame.stack && self.e1_stream_mutex_owner() == Some(frame.thread)
    }

    /// Stops attributing copies to an armed refill, for example when the
    /// capture caller observes that the guest aborted the load.
    pub fn cancel_e1_ring_copy(&mut self) {
        if let Some(copy) = self.e1_ring_copy.as_mut() {
            copy.waiting = None;
            copy.pending = None;
        }
    }

    /// Number of guest copy calls and bytes committed by the armed E1 route.
    pub fn e1_ring_copy_commits(&self) -> (u64, u64) {
        self.e1_ring_copy
            .as_ref()
            .map_or((0, 0), |copy| copy.copy.commits())
    }

    fn plan_e1_ring_copy(
        &self,
        file: &[u8],
        observed: E1StreamRefill,
        channels: E1ChannelBatch,
        sources: &[u32],
    ) -> Option<E1RingCopyBatch> {
        let return_pc = self.cpu.lr;
        let call_site = return_pc.checked_sub(4)?;
        if self.cpu.pc != MEMCPY.0 || call_site & 3 != 0 || !LOAD_STREAM_DATA.contains(&call_site) {
            return None;
        }
        let call = word(self.mem.ram(call_site, 4)?, 0);
        if call != (0x4800_0001 | (MEMCPY.0.wrapping_sub(call_site) & 0x03FF_FFFC)) {
            return None;
        }
        let thread = self.e1_stream_mutex_owner()?;
        let frame = self.cpu.gpr[1];
        if frame == 0 || frame & 7 != 0 {
            return None;
        }
        self.mem.ram(frame, 8)?;
        let width = observed.bytes_per_channel;
        let buffers =
            self.e1_ring_targets(observed.player, observed.slot, width as usize, channels)?;
        if self.cpu.gpr[3..6] != [buffers[0], STAGING, width] {
            return None;
        }
        let verified = self.verify_e1_ring_read(file, observed, channels)?;
        let voices = self.e1_ax_voices(observed.player, channels, sources)?;
        let batch = E1RingCopyBatch {
            observed,
            channels,
            thread,
            frame,
            return_pc,
            epoch: self.mem.code_epoch(),
            codec: verified.codec,
            buffers: verified.ring_buffers,
            voices,
            file_identity: self.e1_file_identity(observed.player, observed.file_stream)?,
            staging: self.mem.ram(STAGING, observed.bytes_read as usize)?.into(),
            next: 0,
        };
        self.e1_ring_copy_matches(&batch).then_some(batch)
    }

    fn e1_stream_mutex_owner(&self) -> Option<u32> {
        let thread = word(self.mem.ram(CURRENT_THREAD, 4)?, 0);
        let mutex = self.mem.ram(STREAM_MUTEX, 16)?;
        (thread != 0 && word(mutex, 8) == thread && word(mutex, 0xC) != 0).then_some(thread)
    }

    fn e1_file_identity(&self, player: u32, file_stream: u32) -> Option<[u32; 4]> {
        // Prepare stores the FileStream at +0x808 and the refill scheduler
        // takes the stream pointer from that field.
        let owned = word(self.mem.ram(player.checked_add(0x808)?, 4)?, 0);
        if file_stream == 0 || file_stream != owned {
            return None;
        }
        let dvd = self.mem.ram(file_stream, 0x60)?;
        Some([0, 0x18, 0x58, 0x5C].map(|offset| word(dvd, offset)))
    }

    fn e1_dvd_reader(&self, vtable: u32) -> Option<u32> {
        let reader = match vtable {
            0x8034_CC40 => DVD_FILE_READ,
            0x8034_CCA8 => LOCKED_DVD_FILE_READ,
            _ => return None,
        };
        (word(self.mem.ram(vtable + 0x14, 4)?, 0) == reader).then_some(reader)
    }

    fn e1_ring_copy_matches(&self, batch: &E1RingCopyBatch) -> bool {
        let width = batch.observed.bytes_per_channel;
        let player = batch.observed.player;
        if self.mem.code_epoch() != batch.epoch
            || self.cpu.gpr[1] != batch.frame
            || self.cpu.lr != batch.return_pc
            || self.e1_stream_mutex_owner() != Some(batch.thread)
            || self.e1_file_identity(player, batch.observed.file_stream)
                != Some(batch.file_identity)
            || player
                .checked_add(0xC0)
                .and_then(|addr| self.mem.ram(addr, 4))
                .is_none_or(|info| word(info, 0) != e1_stream_mode(batch.codec))
            || self.cpu.gpr[3..6]
                != [
                    batch.buffers[batch.next],
                    STAGING + width * batch.next as u32,
                    width,
                ]
            || self.e1_ring_targets(player, batch.observed.slot, width as usize, batch.channels)
                != Some(batch.buffers)
            || self.mem.ram(STAGING, batch.staging.len()) != Some(batch.staging.as_ref())
        {
            return false;
        }
        batch.voices.iter().enumerate().all(|(i, voice)| {
            let buffer = batch.buffers[i];
            let Some(dsp) = self.mem.ram(voice.destination, pb::SIZE) else {
                return false;
            };
            self.mem.is_untracked_ram_range(buffer, width as usize)
                && self.e1_ax_voice(player, voice.source, (batch.channels.first + i) as u8)
                    == Some(*voice)
                && (half(dsp, pb::RUNNING) == 0
                    || (half(dsp, pb::RUNNING) == 1
                        && half(dsp, pb::FORMAT) == e1_ax_format(batch.codec)
                        && !e1_ax_slot(batch.codec, buffer, width)
                            .contains(&word(dsp, pb::CUR_ADDR as usize))))
        })
    }

    pub(super) fn try_e1_ring_copy(&mut self, end: u64) -> Option<u64> {
        let mut batch = self.e1_ring_copy.as_mut()?.pending.take()?;
        if !self.link_calls.is_empty()
            || self.display.watching()
            || self.native_pending.is_some()
            || self.native_body(MEMCPY.0).is_some()
            || self
                .gx_trace_sites
                .iter()
                .any(|pc| (MEMCPY.0..MEMCPY_END).contains(pc))
            || !self.e1_ring_copy_matches(&batch)
        {
            return None;
        }
        let copy = self.e1_ring_copy.as_mut()?;
        let retired = copy
            .copy
            .try_copy(&mut self.cpu, &mut self.mem, end, &self.addrs.special)?;
        batch.next += 1;
        if batch.next < batch.voices.len() {
            copy.pending = Some(batch);
        }
        Some(retired)
    }

    /// Retains verified copy bytes and ownership before another read reuses staging.
    /// Capture immediately after the guest copies; the caller tracks the slot generation.
    pub fn capture_e1_ax_ring_batch(
        &self,
        file: &[u8],
        observed: E1StreamRefill,
        first: usize,
        generation: u64,
        sources: &[u32],
    ) -> Option<E1AxRingBatch> {
        let player = self.mem.ram(observed.player, 0x814)?;
        let channels = E1ChannelBatch::new(
            first,
            sources.len(),
            BrstmRing::parse(file).ok()?.channel_count(),
            word(player, 0x810) as usize,
        )?;
        let read = self.verify_e1_ring_read(file, observed, channels)?;
        let data = self.mem.ram(STAGING, observed.bytes_read as usize)?;
        let width = observed.bytes_per_channel as usize;
        for i in 0..channels.count {
            if self.mem.ram(read.ring_buffers[i], width)? != &data[i * width..(i + 1) * width] {
                return None;
            }
        }
        let descriptor = self.e1_file_identity(observed.player, observed.file_stream)?;
        let data_prefix = half(player, 0xD0);
        // LoadStreamData(r9 != 0) leaves pending predictors from the first
        // byte of each channel after the mounted read and copies complete.
        let adpcm_predictor_update = read.codec == BrstmCodec::DspAdpcm
            && channels == E1ChannelBatch::STEREO
            && observed.slot == 0
            && player[0x10B..0x10D] == [0, 1]
            && (0..2).all(|i| {
                self.e1_adpcm_refill_predictor(observed.player, i)
                    == Some(u16::from(data[i * width]))
            });
        Some(E1AxRingBatch {
            ring: E1AxRingObservation {
                player: observed.player,
                file_stream: observed.file_stream,
                file_key: e1_dvd_file_key(descriptor),
                slot: observed.slot,
                block: read.block,
                block_offset: observed.offset.checked_add(u32::from(data_prefix))? as usize,
                data_prefix,
                width,
                file_channels: channels.file_channels,
                active_channels: channels.active_channels,
                codec: read.codec,
                generation,
                ram_epoch: self.mem.code_epoch(),
            },
            channels,
            ring_buffers: read.ring_buffers,
            data: data.into(),
            voices: self.e1_ax_voices(observed.player, channels, sources)?,
            pending_flags: player[0x10B..0x10D].try_into().ok()?,
            adpcm_predictor_update,
        })
    }

    /// Captures all active VPBs after the caller observes their copied batches
    /// and before AX service. Batches must cover the same slot, file block and
    /// scheduler generation in file channel order.
    pub fn capture_e1_active_ax_publication<const N: usize>(
        &self,
        file: &[u8],
        batches: &[E1AxRingBatch],
        generation: u64,
    ) -> Option<E1AxPublication<N>> {
        let ring = batches.first()?.ring;
        if file.len() != ring.file_key[2] as usize
            || self.match_mounted_file(file, ring.file_key[1]).is_none()
        {
            return None;
        }
        self.capture_e1_ax_publication(BrstmRing::parse(file).ok()?, batches, generation)
    }

    /// Captures a stereo publication while the verified stereo read is current.
    /// The scheduler changes generation whenever the slot is republished or
    /// assigned to a new voice.
    pub fn capture_e1_stereo_ax_publication(
        &self,
        file: &[u8],
        observed: E1StereoRefill,
        generation: u64,
        sources: [u32; 2],
    ) -> Option<E1StereoAxPublication> {
        let batch = self.capture_e1_ax_ring_batch(file, observed, 0, generation, &sources)?;
        if batch.ring.file_channels != 2 {
            return None;
        }
        self.capture_e1_ax_publication(BrstmRing::parse(file).ok()?, &[batch], generation)
    }

    /// Observes an explicit PCM16 sample seek at the initial full AX copy.
    /// Each stereo receipt covers one full prefetched row, starting at physical
    /// slot zero. The caller owns the observation time before guest AX service.
    pub fn capture_e1_stereo_pcm16_seek_publication(
        &self,
        file: &[u8],
        prefilled: &[E1AxRingBatch],
        generation: u64,
    ) -> Option<E1StereoAxPublication> {
        self.capture_e1_stereo_prefilled_seek(file, prefilled, generation, BrstmCodec::Pcm16)
    }

    /// Observes a nonzero, block-aligned ADPCM seek at the initial full AX
    /// copy. The mounted ADPC row must match the player cache and both VPBs.
    pub fn capture_e1_stereo_adpcm_seek_publication(
        &self,
        file: &[u8],
        prefilled: &[E1AxRingBatch],
        generation: u64,
    ) -> Option<E1StereoAxPublication> {
        self.capture_e1_stereo_prefilled_seek(file, prefilled, generation, BrstmCodec::DspAdpcm)
    }

    fn capture_e1_stereo_prefilled_seek(
        &self,
        file: &[u8],
        prefilled: &[E1AxRingBatch],
        generation: u64,
        codec: BrstmCodec,
    ) -> Option<E1StereoAxPublication> {
        let first = prefilled.first()?;
        let ring = first.ring;
        if first.channels != E1ChannelBatch::STEREO
            || ring.codec != codec
            || ring.slot != 0
            || !self.e1_ax_ring_is_current(ring, generation)
            || file.len() != ring.file_key[2] as usize
            || self.match_mounted_file(file, ring.file_key[1]).is_none()
        {
            return None;
        }
        let stream = BrstmRing::parse(file).ok()?;
        let player = self.mem.ram(ring.player, 0x154)?;
        let stride = word(player, 0x11C);
        let slots = word(player, 0x120);
        let period = word(player, 0x134);
        let slot_samples = word(player, 0xE8);
        let sample = word(player, 0x150);
        let file_row = sample.checked_div(slot_samples)?;
        let in_row = sample % slot_samples;
        let row_bytes = match codec {
            BrstmCodec::Pcm16 => slot_samples.checked_mul(2)?,
            BrstmCodec::DspAdpcm if in_row == 0 && slot_samples.is_multiple_of(14) => {
                (slot_samples / 14).checked_mul(8)?
            }
            _ => return None,
        };
        if player[0x102..0x104] != [1, 1]
            || word(player, 0x138) != 0
            || word(player, 0x13C) != file_row
            || word(player, 0x14C) != 0
            || sample == 0
            || sample >= word(player, 0xD8)
            || ring.block != file_row as usize
            || !(3..=slots).contains(&period)
            || period as usize != prefilled.len()
            || stride as usize != ring.width
            || row_bytes != stride
        {
            return None;
        }
        for (slot, row) in prefilled.iter().enumerate() {
            if !first.same_stream_as(row)
                || row.channels != first.channels
                || row.ring.slot != slot as u32
                || row.ring.block != ring.block.checked_add(slot)?
                || row.ring.width != ring.width
                || !self.e1_ax_batch_matches(&stream, row)
            {
                return None;
            }
            for (channel, &buffer) in row.ring_buffers.iter().enumerate() {
                let window = stream
                    .ax_block_window(row.ring.block, channel, &self.mem, buffer)
                    .ok()?;
                if window.samples != slot_samples {
                    return None;
                }
            }
        }
        let [left, right] = first.voices.as_slice() else {
            return None;
        };
        if left.destination == right.destination {
            return None;
        }
        let last = prefilled.last()?;
        let adpcm = if codec == BrstmCodec::DspAdpcm {
            Some(Brstm::parse(file).ok()?)
        } else {
            None
        };
        let mut voices = Vec::with_capacity(2);
        for (channel, &voice) in first.voices.iter().enumerate() {
            let buffer = first.ring_buffers[channel];
            let window = stream
                .ax_block_window(ring.block, channel, &self.mem, buffer)
                .ok()?;
            let first_data = window
                .start
                .checked_add(if adpcm.is_some() { 2 } else { 0 })?;
            let end = stream
                .ax_block_window(
                    last.ring.block,
                    channel,
                    &self.mem,
                    last.ring_buffers[channel],
                )
                .ok()?
                .end;
            let cursor = first_data.checked_add(in_row)?;
            let source = self.mem.ram(voice.source, VPB_BYTES as usize)?;
            if word(source, 0x1C) & 0x8000_0000 == 0 {
                return None;
            }
            let (source_image, dsp_image) = self.e1_ax_images(voice, codec, first_data..=end)?;
            if word(&source_image, pb::CUR_ADDR as usize) != cursor
                || word(&source_image, pb::LOOP_ADDR as usize) != first_data
                || half(&source_image, pb::LOOPING) != 1
                || half(&source_image, pb::IS_STREAM) != 1
            {
                return None;
            }
            let data = &first.data[channel * ring.width..(channel + 1) * ring.width];
            if let Some(adpcm) = &adpcm {
                let (recent, previous) = adpcm.adpc_block_history(ring.block, channel).ok()?;
                let authored = adpcm.channels().get(channel)?;
                let cached = self
                    .mem
                    .ram(ring.player.checked_add(0x840 + 0x34 * channel as u32)?, 4)?;
                if half(cached, 0) != recent as u16
                    || half(cached, 2) != previous as u16
                    || half(&source_image, pb::ADPCM_GAIN) != 0
                    || half(&source_image, pb::PRED_SCALE) != u16::from(data[0])
                    || half(&source_image, pb::YN1) != recent as u16
                    || half(&source_image, pb::YN2) != previous as u16
                    || half(&source_image, pb::LOOP_PRED_SCALE) != authored.on_loop.predictor_scale
                    || half(&source_image, pb::LOOP_YN1) != authored.on_loop.recent as u16
                    || half(&source_image, pb::LOOP_YN2) != authored.on_loop.previous as u16
                    || authored
                        .coefficients
                        .iter()
                        .enumerate()
                        .any(|(i, &coefficient)| {
                            half(&source_image, pb::COEFS + 2 * i as u32) != coefficient as u16
                        })
                {
                    return None;
                }
            }
            voices.push(E1AxPublishedVoice {
                voice,
                buffer,
                data: data.into(),
                source_image,
                dsp_image,
                loop_windows: Some([cursor..=end, first_data..=cursor]),
            });
        }
        Some(E1AxPublication {
            ring,
            voices: voices.try_into().ok()?,
            retained: prefilled[1..].iter().map(E1AxRingBatch::retain).collect(),
            update: Some(E1AxPlaybackUpdate::SeekPrefill(period)),
        })
    }

    fn capture_e1_ax_publication<const N: usize>(
        &self,
        stream: BrstmRing<'_>,
        batches: &[E1AxRingBatch],
        generation: u64,
    ) -> Option<E1AxPublication<N>> {
        let ring = batches.first()?.ring;
        if ring.active_channels != N
            || stream.channel_count() != ring.file_channels
            || stream.codec() != ring.codec
            || !self.e1_ax_ring_is_current(ring, generation)
        {
            return None;
        }
        let mut voices: Vec<E1AxPublishedVoice> = Vec::with_capacity(N);
        for batch in batches {
            let first = voices.len();
            if batch.ring != ring
                || batch.channels.first != first
                || !self.e1_ax_batch_matches(&stream, batch)
            {
                return None;
            }
            for (i, &voice) in batch.voices.iter().enumerate() {
                let data = &batch.data[i * ring.width..(i + 1) * ring.width];
                let buffer = batch.ring_buffers[i];
                let channel = first + i;
                if voices
                    .iter()
                    .any(|other| other.voice.destination == voice.destination)
                {
                    return None;
                }
                let window = stream
                    .ax_block_window(ring.block, channel, &self.mem, buffer)
                    .ok()?;
                let (source_image, dsp_image) =
                    self.e1_ax_images(voice, ring.codec, window.start..=window.end)?;
                voices.push(E1AxPublishedVoice {
                    voice,
                    buffer,
                    data: data.into(),
                    source_image,
                    dsp_image,
                    loop_windows: None,
                });
            }
        }
        Some(E1AxPublication {
            ring,
            voices: voices.try_into().ok()?,
            retained: Vec::new(),
            update: None,
        })
    }

    /// Observes the exact loop-only VPB publication for a running stereo PCM
    /// stream. The caller captures the terminal and successor slots and owns
    /// the observation time while the DSP cursor is in the terminal slot.
    pub fn capture_e1_pcm_loop_publication(
        &self,
        file: &[u8],
        terminal: &E1AxRingBatch,
        successor: &E1AxRingBatch,
        generation: u64,
    ) -> Option<E1StereoAxPublication> {
        if terminal.channels != E1ChannelBatch::STEREO {
            return None;
        }
        self.capture_e1_loop_slots(
            file,
            std::slice::from_ref(terminal),
            std::slice::from_ref(successor),
            None,
            None,
            generation,
        )
    }

    /// Observes the loop-only VPB publication while the running cursor is
    /// still in the immediately preceding full block recorded by the guest.
    /// The caller retains the three completed copy observations for this
    /// publication generation.
    pub fn capture_e1_pcm_preemptive_loop_publication(
        &self,
        file: &[u8],
        playing: &E1AxRingBatch,
        terminal: &E1AxRingBatch,
        successor: &E1AxRingBatch,
        generation: u64,
    ) -> Option<E1StereoAxPublication> {
        if terminal.channels != E1ChannelBatch::STEREO {
            return None;
        }
        self.capture_e1_active_pcm_preemptive_loop_publication(
            file,
            std::slice::from_ref(playing),
            std::slice::from_ref(terminal),
            std::slice::from_ref(successor),
            generation,
        )
    }

    /// Observes the guest's PCM loop address update across its active prefix.
    /// Each retained slot must contain all completed pair/singleton batches
    /// in file-channel order and belong to the same scheduler generation.
    pub fn capture_e1_active_pcm_preemptive_loop_publication<const N: usize>(
        &self,
        file: &[u8],
        playing: &[E1AxRingBatch],
        terminal: &[E1AxRingBatch],
        successor: &[E1AxRingBatch],
        generation: u64,
    ) -> Option<E1AxPublication<N>> {
        self.capture_e1_loop_slots(file, terminal, successor, Some(playing), None, generation)
    }

    /// Observes E1's transition from a running stereo ADPCM stream to a normal
    /// looping voice, with the mounted HEAD histories and the three retained
    /// slots from the immediately preceding file block through the successor.
    pub fn capture_e1_adpcm_preemptive_loop_publication(
        &self,
        file: &[u8],
        playing: &E1AxRingBatch,
        terminal: &E1AxRingBatch,
        successor: &E1AxRingBatch,
        generation: u64,
    ) -> Option<E1StereoAxPublication> {
        if terminal.channels != E1ChannelBatch::STEREO {
            return None;
        }
        self.capture_e1_active_adpcm_preemptive_loop_publication(
            file,
            std::slice::from_ref(playing),
            std::slice::from_ref(terminal),
            std::slice::from_ref(successor),
            generation,
        )
    }

    /// Observes E1 switching every active ADPCM voice to normal looping.
    /// Each retained row needs all pair/singleton batches in file order, and
    /// each voice must publish its selected file channel's HEAD loop history.
    pub fn capture_e1_active_adpcm_preemptive_loop_publication<const N: usize>(
        &self,
        file: &[u8],
        playing: &[E1AxRingBatch],
        terminal: &[E1AxRingBatch],
        successor: &[E1AxRingBatch],
        generation: u64,
    ) -> Option<E1AxPublication<N>> {
        let brstm = Brstm::parse(file).ok()?;
        self.capture_e1_loop_slots(
            file,
            terminal,
            successor,
            Some(playing),
            Some(brstm.channels()),
            generation,
        )
    }

    /// Observes E1 rearming stereo ADPCM streaming after a verified file wrap.
    /// The guest has advanced into the last physical slot and consumed the
    /// predictor update from a completed refill of slot zero. The caller
    /// observes this publication before AX service.
    pub fn capture_e1_adpcm_stream_resume_publication(
        &self,
        file: &[u8],
        looped: &VerifiedE1StereoAxPublication<'_>,
        refill: &E1AxRingBatch,
        generation: u64,
    ) -> Option<E1StereoAxPublication> {
        if !refill.adpcm_predictor_update {
            return None;
        }
        self.capture_e1_adpcm_resume(file, looped, std::slice::from_ref(refill), generation)
    }

    /// Qualifies a complete slot-zero ADPCM refill after the guest publishes
    /// pending predictors. Capture each copy before staging is reused and
    /// before the predictor update is published for the entire row.
    pub fn verify_e1_active_adpcm_refill<'a>(
        &self,
        file: &[u8],
        batches: &'a [E1AxRingBatch],
        generation: u64,
    ) -> Option<E1AdpcmRefill<'a>> {
        let ring = batches.first()?.ring;
        if ring.codec != BrstmCodec::DspAdpcm
            || ring.slot != 0
            || !self.e1_ax_ring_is_current(ring, generation)
            || file.len() != ring.file_key[2] as usize
            || self.match_mounted_file(file, ring.file_key[1]).is_none()
            || self.mem.ram(ring.player.checked_add(0x10B)?, 2)? != [0, 1]
        {
            return None;
        }
        let stream = BrstmRing::parse(file).ok()?;
        let mut first = 0;
        for batch in batches {
            if batch.ring != ring
                || batch.pending_flags != [0, 0]
                || batch.channels.first != first
                || !self.e1_ax_batch_matches(&stream, batch)
                || !(0..batch.channels.count).all(|i| {
                    self.e1_adpcm_refill_predictor(ring.player, first + i)
                        == Some(u16::from(batch.data[i * ring.width]))
                })
            {
                return None;
            }
            first += batch.channels.count;
        }
        (first == ring.active_channels).then_some(E1AdpcmRefill(batches))
    }

    /// Observes the stream-type publication after the guest consumes the
    /// qualified refill while the active voices play the last physical slot.
    pub fn capture_e1_active_adpcm_stream_resume_publication<const N: usize>(
        &self,
        file: &[u8],
        looped: &VerifiedE1AxPublication<'_, N>,
        refill: &E1AdpcmRefill<'_>,
        generation: u64,
    ) -> Option<E1AxPublication<N>> {
        self.capture_e1_adpcm_resume(file, looped, refill.0, generation)
    }

    fn capture_e1_adpcm_resume<const N: usize>(
        &self,
        file: &[u8],
        looped: &VerifiedE1AxPublication<'_, N>,
        refills: &[E1AxRingBatch],
        generation: u64,
    ) -> Option<E1AxPublication<N>> {
        let previous = looped.0;
        let last_row = previous.retained.get(..refills.len())?;
        let last = last_row.first()?.ring;
        let ring = refills.first()?.ring;
        if previous.update != Some(E1AxPlaybackUpdate::AdpcmMountedHead)
            || !previous.ring.same_stream_as(ring)
            || !last.same_stream_as(ring)
            || ring.active_channels != N
            || !self.e1_ax_ring_is_current(ring, generation)
            || file.len() != ring.file_key[2] as usize
            || self.match_mounted_file(file, ring.file_key[1]).is_none()
        {
            return None;
        }
        let stream = BrstmRing::parse(file).ok()?;
        let loop_blocks = stream.block_aligned_loop()?;
        let player = self.mem.ram(ring.player, 0x148)?;
        let (stride, slots, period) = (
            word(player, 0x11C),
            word(player, 0x120),
            word(player, 0x134),
        );
        let slot_samples = word(player, 0xE8);
        if player[0xC4] == 0
            || player[0x10B..0x10D] != [0, 0]
            || !(4..=slots).contains(&period)
            || previous.ring.slot != period - 2
            || last.slot != period - 1
            || ring.slot != 0
            || word(player, 0x138) != last.slot
            || word(player, 0x13C) as usize != last.block
            || word(player, 0x140) as usize != *loop_blocks.start()
            || word(player, 0x144) as usize != *loop_blocks.end()
            || previous.ring.block != *loop_blocks.end()
            || last.block != *loop_blocks.start()
            || ring.block != last.block + 1
            || ring.block >= *loop_blocks.end()
            || ring.width != stride as usize
            || last.width != ring.width
            || !slot_samples.is_multiple_of(14)
            || (slot_samples / 14).checked_mul(8) != Some(stride)
        {
            return None;
        }

        let mut voices = Vec::with_capacity(N);
        for (retained, refill) in last_row.iter().zip(refills) {
            let first = voices.len();
            if retained.ring != last
                || refill.ring != ring
                || refill.channels.first != first
                || refill.channels != retained.channels
                || !self.e1_ax_retained_batch_matches(retained, generation)
                || !self.e1_ax_batch_matches(&stream, refill)
            {
                return None;
            }
            for (i, &voice) in refill.voices.iter().enumerate() {
                let channel = first + i;
                let old = previous.voices.get(channel)?;
                let buffer = refill.ring_buffers[i];
                let wrapped = stream
                    .ax_block_window(ring.block, channel, &self.mem, buffer)
                    .ok()?;
                let live = stream
                    .ax_block_window(last.block, channel, &self.mem, retained.buffers[i])
                    .ok()?;
                let loop_addr = wrapped.start.checked_add(2)?;
                let live_start = live.start.checked_add(2)?;
                let source = self.mem.ram(voice.source, VPB_BYTES as usize)?;
                let mut cpu: [u8; pb::SIZE] = source[VPB_IMAGE..].try_into().ok()?;
                let mut dsp: [u8; pb::SIZE] =
                    self.mem.ram(voice.destination, pb::SIZE)?.try_into().ok()?;
                let cur = word(&dsp, pb::CUR_ADDR as usize);
                let predictor = u16::from(refill.data[i * ring.width]);
                if voice != old.voice
                    || word(source, 0x1C) != VPB_ADPCM_LOOP_DIRTY
                    || word(&cpu, 4) != voice.destination
                    || word(&dsp, 4) != voice.destination
                    || half(&dsp, pb::RUNNING) != 1
                    || !e1_ax_static_fields_match(&dsp, &old.dsp_image)
                    || !(live_start..=live.end).contains(&cur)
                    || cur & 15 == 1
                    || live.samples != slot_samples
                    || wrapped.samples != slot_samples
                    || half(&cpu, pb::IS_STREAM) != 1
                    || half(&cpu, pb::LOOPING) != 1
                    || word(&cpu, pb::LOOP_ADDR as usize) != loop_addr
                    || word(&cpu, pb::END_ADDR as usize) != live.end
                    || self.e1_adpcm_refill_predictor(ring.player, channel) != Some(predictor)
                    || half(&cpu, pb::LOOP_PRED_SCALE) != predictor
                    || word(&cpu, pb::LOOP_YN1 as usize) != 0
                {
                    return None;
                }
                e1_project_loop_images(&mut cpu, &mut dsp, true);
                voices.push(E1AxPublishedVoice {
                    voice,
                    buffer,
                    data: refill.data[i * ring.width..(i + 1) * ring.width].into(),
                    source_image: cpu,
                    dsp_image: dsp,
                    loop_windows: Some([live_start..=live.end, loop_addr..=wrapped.end]),
                });
            }
        }
        Some(E1AxPublication {
            ring,
            voices: voices.try_into().ok()?,
            retained: last_row.to_vec(),
            update: Some(E1AxPlaybackUpdate::AdpcmRefillPredictor),
        })
    }

    /// Observes the clean StopAtPoint update for an already running stereo
    /// nonlooping stream. The caller supplies both completed copies while AX
    /// still reads the block immediately before the terminal slot.
    pub fn capture_e1_stereo_ax_terminal_stop(
        &self,
        file: &[u8],
        playing: &E1AxRingBatch,
        terminal: &E1AxRingBatch,
        generation: u64,
    ) -> Option<E1StereoAxPublication> {
        if terminal.channels != E1ChannelBatch::STEREO {
            return None;
        }
        self.capture_e1_active_ax_terminal_stop(
            file,
            std::slice::from_ref(playing),
            std::slice::from_ref(terminal),
            generation,
        )
    }

    /// Observes StopAtPoint for a running stream's entire active prefix.
    /// Both slots need all completed pair/singleton batches in file-channel
    /// order, retained while AX still plays the preceding block.
    pub fn capture_e1_active_ax_terminal_stop<const N: usize>(
        &self,
        file: &[u8],
        playing: &[E1AxRingBatch],
        terminal: &[E1AxRingBatch],
        generation: u64,
    ) -> Option<E1AxPublication<N>> {
        let ring = terminal.first()?.ring;
        let prior = playing.first()?.ring;
        if ring.active_channels != N
            || playing.len() != terminal.len()
            || !ring.same_stream_as(prior)
            || !self.e1_ax_ring_is_current(ring, generation)
            || file.len() != ring.file_key[2] as usize
            || self.match_mounted_file(file, ring.file_key[1]).is_none()
        {
            return None;
        }
        let stream = BrstmRing::parse(file).ok()?;
        let player = self.mem.ram(ring.player, 0x148)?;
        let (slots, period) = (word(player, 0x120), word(player, 0x134));
        if stream.channel_count() != ring.file_channels
            || stream.codec() != ring.codec
            || stream.nonloop_terminal_block() != Some(ring.block)
            || word(player, 0x144) as usize != ring.block
            || word(player, 0x13C) as usize != prior.block
            || word(player, 0x138) != prior.slot
            || prior.block + 1 != ring.block
            || prior.slot + 1 != ring.slot
            || !(2..=slots).contains(&period)
            || ring.slot >= period
        {
            return None;
        }
        let stop = self.e1_terminal_stop_cursor(ring.player, ring.codec)?;
        let adpcm = match ring.codec {
            BrstmCodec::DspAdpcm => Some(Brstm::parse(file).ok()?),
            _ => None,
        };
        let mut voices = Vec::with_capacity(N);
        for (playing, terminal) in playing.iter().zip(terminal) {
            let first = voices.len();
            if terminal.ring != ring
                || playing.ring != prior
                || terminal.channels.first != first
                || terminal.channels != playing.channels
                || !terminal.same_stream_as(playing)
                || !self.e1_ax_batch_matches(&stream, playing)
                || !self.e1_ax_batch_matches(&stream, terminal)
            {
                return None;
            }
            for (i, &voice) in terminal.voices.iter().enumerate() {
                if voices
                    .iter()
                    .any(|other: &E1AxPublishedVoice| other.voice.destination == voice.destination)
                {
                    return None;
                }
                let channel = first + i;
                let buffer = terminal.ring_buffers[i];
                let prior_buffer = playing.ring_buffers[i];
                let before = stream
                    .ax_block_window(prior.block, channel, &self.mem, prior_buffer)
                    .ok()?;
                let tail = stream
                    .ax_block_window(ring.block, channel, &self.mem, buffer)
                    .ok()?;
                let source = self.mem.ram(voice.source, VPB_BYTES as usize)?;
                let mut cpu: [u8; pb::SIZE] = source[VPB_IMAGE..].try_into().ok()?;
                let mut dsp: [u8; pb::SIZE] =
                    self.mem.ram(voice.destination, pb::SIZE)?.try_into().ok()?;
                let cur = word(&dsp, pb::CUR_ADDR as usize);
                let coefficients = adpcm
                    .as_ref()
                    .map_or(&[0; 16], |stream| &stream.channels()[channel].coefficients);
                if before.end.checked_add(1) != Some(tail.start)
                    || before.samples != word(player, 0xE8)
                    || tail.samples != word(player, 0xF0)
                    || !(before.start..=before.end).contains(&cur)
                    || (adpcm.is_some() && cur & 15 == 1)
                    || word(source, 0x1C) != VPB_LOOP_DIRTY
                    || word(&cpu, 4) != voice.destination
                    || word(&dsp, 4) != voice.destination
                    || half(&dsp, pb::FORMAT) != e1_ax_format(ring.codec)
                    || half(&dsp, pb::ADPCM_GAIN) != e1_pcm_gain(ring.codec).unwrap_or(0)
                    || coefficients
                        .iter()
                        .enumerate()
                        .any(|(j, &coef)| half(&dsp, pb::COEFS + 2 * j as u32) != coef as u16)
                    || half(&dsp, pb::RUNNING) != 1
                    || half(&dsp, pb::IS_STREAM) != 1
                    || half(&cpu, pb::LOOPING) != 0
                    || word(&cpu, pb::LOOP_ADDR as usize) != stop
                    || word(&cpu, pb::END_ADDR as usize) != tail.end
                    || [(prior_buffer, prior.width), (buffer, ring.width)]
                        .into_iter()
                        .any(|(at, len)| {
                            let start = (at & 0x1FFF_FFFF) as usize;
                            let zero = (AX_ZERO_BUFFER & 0x1FFF_FFFF) as usize;
                            start < zero + AX_ZERO_BYTES && zero < start + len
                        })
                {
                    return None;
                }
                e1_project_loop_images(&mut cpu, &mut dsp, false);
                voices.push(E1AxPublishedVoice {
                    voice,
                    buffer,
                    data: terminal.data[i * ring.width..(i + 1) * ring.width].into(),
                    source_image: cpu,
                    dsp_image: dsp,
                    loop_windows: None,
                });
            }
        }
        Some(E1AxPublication {
            ring,
            voices: voices.try_into().ok()?,
            retained: playing.iter().map(E1AxRingBatch::retain).collect(),
            update: Some(E1AxPlaybackUpdate::TerminalStop(stop)),
        })
    }

    fn e1_terminal_stop_cursor(&self, player: u32, codec: BrstmCodec) -> Option<u32> {
        let state = self.mem.ram(player, 0x10E)?;
        let manager = self.mem.ram(AX_MANAGER, 0x19)?;
        if state[0xC4] != 0
            || state[0x10D] != 1
            || self.mem.ram(AX_MANAGER_READY, 1)? != [1]
            || manager[0x18] != 1
            || word(manager, 4) != AX_ZERO_BUFFER
            || self
                .mem
                .ram(AX_ZERO_BUFFER, AX_ZERO_BYTES)?
                .iter()
                .any(|&byte| byte != 0)
        {
            return None;
        }
        let zero = AX_ZERO_BUFFER & 0x1FFF_FFFF;
        Some(match codec {
            BrstmCodec::Pcm8 => zero,
            BrstmCodec::Pcm16 => zero / 2,
            BrstmCodec::DspAdpcm => zero * 2 + 2,
        })
    }

    fn capture_e1_loop_slots<const N: usize>(
        &self,
        file: &[u8],
        terminal: &[E1AxRingBatch],
        successor: &[E1AxRingBatch],
        playing: Option<&[E1AxRingBatch]>,
        adpcm: Option<&[AdpcmChannel]>,
        generation: u64,
    ) -> Option<E1AxPublication<N>> {
        let ring = terminal.first()?.ring;
        let next = successor.first()?.ring;
        let is_adpcm = adpcm.is_some();
        if is_adpcm != (ring.codec == BrstmCodec::DspAdpcm)
            || adpcm.is_some_and(|channels| channels.len() != ring.file_channels)
            || !ring.same_stream_as(next)
            || ring.active_channels != N
            || terminal.len() != successor.len()
            || playing.is_some_and(|row| row.len() != terminal.len())
            || !self.e1_ax_ring_is_current(ring, generation)
            || file.len() != ring.file_key[2] as usize
            || self.match_mounted_file(file, ring.file_key[1]).is_none()
        {
            return None;
        }
        let stream = BrstmRing::parse(file).ok()?;
        if stream.codec() != ring.codec || stream.channel_count() != ring.file_channels {
            return None;
        }
        let loop_blocks = stream.block_aligned_loop()?;
        let p = self.mem.ram(ring.player, 0x148)?;
        let (stride, slots, period) = (word(p, 0x11C), word(p, 0x120), word(p, 0x134));
        let slot_samples = word(p, 0xE8);
        let tail_samples = word(p, 0xF0);
        let slot_bytes = match ring.codec {
            BrstmCodec::Pcm8 => Some(slot_samples),
            BrstmCodec::Pcm16 => slot_samples.checked_mul(2),
            BrstmCodec::DspAdpcm if slot_samples.is_multiple_of(14) => {
                (slot_samples / 14).checked_mul(8)
            }
            BrstmCodec::DspAdpcm => None,
        };
        if p[0xC4] == 0
            || word(p, 0x140) as usize != next.block
            || word(p, 0x144) as usize != ring.block
            || next.block != *loop_blocks.start()
            || ring.block != *loop_blocks.end()
            || slot_bytes != Some(stride)
            || !(2..=slots).contains(&period)
            || ring.slot >= period
            || next.slot != (ring.slot + 1) % period
        {
            return None;
        }
        // UpdatePlayingBlockIndex supplies playing column + 1 when the
        // current file row is immediately before the terminal block.
        let prior = playing.and_then(|row| row.first()).map(|batch| batch.ring);
        if prior.is_some_and(|prior| {
            !ring.same_stream_as(prior)
                || prior.slot != word(p, 0x138)
                || prior.block != word(p, 0x13C) as usize
                || prior.slot + 1 != ring.slot
                || prior.block + 1 != ring.block
                || prior.slot == next.slot
        }) {
            return None;
        }

        let mut voices: Vec<E1AxPublishedVoice> = Vec::with_capacity(N);
        for (batch_index, (terminal, successor)) in terminal.iter().zip(successor).enumerate() {
            let first = voices.len();
            let playing = playing.and_then(|row| row.get(batch_index));
            if terminal.ring != ring
                || successor.ring != next
                || terminal.channels.first != first
                || terminal.channels != successor.channels
                || !terminal.same_stream_as(successor)
                || !self.e1_ax_batch_matches(&stream, terminal)
                || !self.e1_ax_batch_matches(&stream, successor)
                || playing.is_some_and(|playing| {
                    Some(playing.ring) != prior
                        || playing.channels != terminal.channels
                        || !terminal.same_stream_as(playing)
                        || !self.e1_ax_batch_matches(&stream, playing)
                })
            {
                return None;
            }
            for (i, &voice) in terminal.voices.iter().enumerate() {
                if voices
                    .iter()
                    .any(|other| other.voice.destination == voice.destination)
                {
                    return None;
                }
                let channel = first + i;
                let buffer = terminal.ring_buffers[i];
                let current = stream
                    .ax_block_window(ring.block, channel, &self.mem, buffer)
                    .ok()?;
                let next = stream
                    .ax_block_window(next.block, channel, &self.mem, successor.ring_buffers[i])
                    .ok()?;
                if current.samples != tail_samples {
                    return None;
                }
                let live = if let Some(playing) = playing {
                    let prior = stream
                        .ax_block_window(
                            playing.ring.block,
                            channel,
                            &self.mem,
                            playing.ring_buffers[i],
                        )
                        .ok()?;
                    if prior.end.checked_add(1) != Some(current.start) {
                        return None;
                    }
                    prior.start..=prior.end
                } else {
                    current.start..=current.end
                };
                let source = self.mem.ram(voice.source, VPB_BYTES as usize)?;
                let mut cpu: [u8; pb::SIZE] = source[VPB_IMAGE..].try_into().ok()?;
                let mut dsp: [u8; pb::SIZE] =
                    self.mem.ram(voice.destination, pb::SIZE)?.try_into().ok()?;
                let cur = word(&dsp, pb::CUR_ADDR as usize);
                // E1 targets the first data nibble after the successor's header.
                let loop_addr = next.start.checked_add(if is_adpcm { 2 } else { 0 })?;
                let flags = if is_adpcm {
                    VPB_ADPCM_LOOP_DIRTY
                } else {
                    VPB_LOOP_DIRTY
                };
                if word(source, 0x1C) != flags
                    || word(&cpu, 4) != voice.destination
                    || word(&dsp, 4) != voice.destination
                    || half(&dsp, pb::FORMAT) != e1_ax_format(ring.codec)
                    || half(&dsp, pb::ADPCM_GAIN) != e1_pcm_gain(ring.codec).unwrap_or(0)
                    || half(&dsp, pb::RUNNING) != 1
                    || half(&dsp, pb::IS_STREAM) != 1
                    || !live.contains(&cur)
                    || (is_adpcm && cur & 15 == 1)
                    || half(&cpu, pb::LOOPING) != 1
                    || loop_addr > next.end
                    || word(&cpu, pb::LOOP_ADDR as usize) != loop_addr
                    || word(&cpu, pb::END_ADDR as usize) != current.end
                {
                    return None;
                }
                if let Some(channels) = adpcm {
                    let authored = channels.get(channel)?;
                    let head = self.e1_adpcm_loop_head(ring.player, channel)?;
                    let histories = pb::LOOP_PRED_SCALE as usize..pb::LPF as usize;
                    if half(&cpu, pb::IS_STREAM) != 0
                        || half(head, 0) != authored.on_loop.predictor_scale
                        || half(head, 2) != authored.on_loop.recent as u16
                        || half(head, 4) != authored.on_loop.previous as u16
                        || cpu[histories.clone()] != *head
                        || authored
                            .coefficients
                            .iter()
                            .enumerate()
                            .any(|(j, &coef)| half(&dsp, pb::COEFS + 2 * j as u32) != coef as u16)
                    {
                        return None;
                    }
                }
                e1_project_loop_images(&mut cpu, &mut dsp, is_adpcm);
                voices.push(E1AxPublishedVoice {
                    voice,
                    buffer,
                    data: terminal.data[i * ring.width..(i + 1) * ring.width].into(),
                    source_image: cpu,
                    dsp_image: dsp,
                    loop_windows: Some([*live.start()..=current.end, loop_addr..=next.end]),
                });
            }
        }
        Some(E1AxPublication {
            ring,
            voices: voices.try_into().ok()?,
            retained: successor
                .iter()
                .chain(playing.into_iter().flatten())
                .map(E1AxRingBatch::retain)
                .collect(),
            update: is_adpcm.then_some(E1AxPlaybackUpdate::AdpcmMountedHead),
        })
    }

    fn e1_adpcm_loop_head(&self, player: u32, channel: usize) -> Option<&[u8]> {
        self.mem
            .ram(player.checked_add(0x844 + 0x34 * channel as u32)?, 6)
    }

    fn e1_adpcm_refill_predictor(&self, player: u32, channel: usize) -> Option<u16> {
        Some(half(
            self.mem
                .ram(player.checked_add(0x84A + 0x34 * channel as u32)?, 2)?,
            0,
        ))
    }

    fn e1_ax_batch_matches(&self, stream: &BrstmRing<'_>, batch: &E1AxRingBatch) -> bool {
        let ring = batch.ring;
        let first = batch.channels.first;
        stream.match_active_ring_batch(
            ring.block_offset,
            ring.width,
            &batch.data,
            first,
            ring.active_channels,
        ) == Some(ring.block)
            && self.e1_ring_targets(ring.player, ring.slot, ring.width, batch.channels)
                == Some(batch.ring_buffers)
            && batch.voices.iter().enumerate().all(|(i, &voice)| {
                self.e1_ax_voice(ring.player, voice.source, (first + i) as u8) == Some(voice)
                    && self.mem.ram(batch.ring_buffers[i], ring.width)
                        == Some(&batch.data[i * ring.width..(i + 1) * ring.width])
            })
    }

    fn e1_ax_images(
        &self,
        voice: E1AxVoice,
        codec: BrstmCodec,
        window: std::ops::RangeInclusive<u32>,
    ) -> Option<([u8; pb::SIZE], [u8; pb::SIZE])> {
        let source = self.mem.ram(voice.source, VPB_BYTES as usize)?;
        let flags = word(source, 0x1C);
        let image: [u8; pb::SIZE] = source[VPB_IMAGE..].try_into().ok()?;
        let cursor = word(&image, pb::CUR_ADDR as usize);
        let pcm_gain = e1_pcm_gain(codec);
        if word(&image, 4) != voice.destination
            || half(&image, pb::FORMAT) != e1_ax_format(codec)
            || !window.contains(&cursor)
            || (codec == BrstmCodec::DspAdpcm && cursor & 15 == 1)
            || word(&image, pb::END_ADDR as usize) != *window.end()
            || pcm_gain.is_some_and(|gain| {
                half(&image, pb::ADPCM_GAIN) != gain
                    || image[pb::COEFS as usize..pb::ADPCM_GAIN as usize]
                        .iter()
                        .any(|&byte| byte != 0)
            })
        {
            return None;
        }
        if flags & 0x8000_0000 != 0 {
            return (half(&image, pb::RUNNING) == 1).then_some((image, image));
        }
        if flags != VPB_ADDRESS_AND_DECODER_DIRTY || pcm_gain.is_none() {
            return None;
        }
        let mut dsp: [u8; pb::SIZE] = self.mem.ram(voice.destination, pb::SIZE)?.try_into().ok()?;
        if word(&dsp, 4) != voice.destination
            || half(&dsp, pb::FORMAT) != e1_ax_format(codec)
            || half(&dsp, pb::RUNNING) != 1
        {
            return None;
        }
        // __AXServiceVPB reads back RUNNING before publishing the dirty
        // AXPBADDR and the PCM decoder fields into the live DSP block.
        let mut cpu = image;
        let running = pb::RUNNING as usize..pb::RUNNING as usize + 2;
        cpu[running.clone()].copy_from_slice(&dsp[running]);
        let address_and_decoder = pb::LOOPING as usize..pb::RATIO as usize;
        dsp[address_and_decoder.clone()].copy_from_slice(&image[address_and_decoder]);
        Some((cpu, dsp))
    }

    /// Captures a flags-zero, read-back PCM16 pair before a guest update.
    pub fn capture_e1_stereo_pcm16_run_state<'a>(
        &self,
        published: &VerifiedE1StereoAxPublication<'a>,
        generation: u64,
    ) -> Option<E1Pcm16RunState<'a>> {
        let publication = published.0;
        let (period, paused) = match publication.update? {
            E1AxPlaybackUpdate::SeekPrefill(period) => (period, false),
            E1AxPlaybackUpdate::Pcm16RunState { period, paused, .. } => (period, paused),
            _ => return None,
        };
        if publication.ring.codec != BrstmCodec::Pcm16
            || !self.e1_pcm16_pause_applied(publication, paused)
            || !self.verify_e1_ax_readback(published, generation)
        {
            return None;
        }
        let mut cpu = [[0; pb::SIZE]; 2];
        let mut dsp = [[0; pb::SIZE]; 2];
        let mut owner_mix = [None; 2];
        for (i, recorded) in publication.voices.iter().enumerate() {
            let source = self.mem.ram(recorded.voice.source, VPB_BYTES as usize)?;
            let live = self.mem.ram(recorded.voice.destination, pb::SIZE)?;
            if word(source, 0x20) != 0 || half(live, pb::RUNNING) != u16::from(!paused) {
                return None;
            }
            cpu[i].copy_from_slice(&source[VPB_IMAGE..]);
            dsp[i].copy_from_slice(live);
            let owner = self.mem.ram(recorded.voice.ax_voice, 0x36)?;
            if word(owner, 4) == 0 && owner[0x1C] == 0 && e1_stereo_mix_owner_only(owner) {
                owner_mix[i] = Some(AX_STEREO_MIX_OWNER_GAINS.map(|offset| half(owner, offset)));
            }
        }
        Some(E1Pcm16RunState {
            publication,
            period,
            paused,
            cpu,
            dsp,
            owner_mix,
        })
    }

    /// Checks the clean 0x104 state and envelope update before guest AX service.
    /// Both preimages, the full retained ring and ownership must still match.
    pub fn capture_e1_stereo_pcm16_run_publication(
        &self,
        before: &E1Pcm16RunState<'_>,
        paused: bool,
        generation: u64,
    ) -> Option<E1StereoAxPublication> {
        if paused == before.paused {
            return None;
        }
        self.capture_e1_stereo_pcm16_update(before, E1Pcm16Update::RunState(paused), generation)
    }

    /// Checks the running PCM16 0x20100 ratio and envelope publication.
    /// `ratio` is the caller-observed Q16 value after guest pitch conversion.
    pub fn capture_e1_stereo_pcm16_ratio_publication(
        &self,
        before: &E1Pcm16RunState<'_>,
        ratio: u32,
        generation: u64,
    ) -> Option<E1StereoAxPublication> {
        if before.paused {
            return None;
        }
        self.capture_e1_stereo_pcm16_update(before, E1Pcm16Update::Ratio(ratio), generation)
    }

    /// Checks the running PCM16 0x100 envelope update before guest AX service.
    /// The source gain and signed delta must match the guest AxVoice owner.
    pub fn capture_e1_stereo_pcm16_envelope_publication(
        &self,
        before: &E1Pcm16RunState<'_>,
        generation: u64,
    ) -> Option<E1StereoAxPublication> {
        if before.paused {
            return None;
        }
        self.capture_e1_stereo_pcm16_update(before, E1Pcm16Update::Envelope, generation)
    }

    /// Checks the E1 stereo main mix update with AUX, surround and remote disabled.
    /// Targets are the guest's converted main L/R words per voice, in ring order.
    pub fn capture_e1_stereo_pcm16_main_mix_publication(
        &self,
        before: &E1Pcm16RunState<'_>,
        targets: [[u16; 2]; 2],
        generation: u64,
    ) -> Option<E1StereoAxPublication> {
        if before.paused {
            return None;
        }
        self.capture_e1_stereo_pcm16_update(
            before,
            E1Pcm16Update::StereoMix {
                targets: targets.map(|[left, right]| [left, right, 0, 0]),
                buses: E1StereoMixBuses::Main,
            },
            generation,
        )
    }

    /// Checks an E1 main and AUX A stereo update before guest AX service.
    /// Each voice supplies the guest-converted main L/R and AUX A L/R targets.
    pub fn capture_e1_stereo_pcm16_aux_a_mix_publication(
        &self,
        before: &E1Pcm16RunState<'_>,
        targets: [[u16; 4]; 2],
        generation: u64,
    ) -> Option<E1StereoAxPublication> {
        if before.paused {
            return None;
        }
        self.capture_e1_stereo_pcm16_update(
            before,
            E1Pcm16Update::StereoMix {
                targets,
                buses: E1StereoMixBuses::MainAndAuxA,
            },
            generation,
        )
    }

    fn capture_e1_stereo_pcm16_update(
        &self,
        before: &E1Pcm16RunState<'_>,
        update: E1Pcm16Update,
        generation: u64,
    ) -> Option<E1StereoAxPublication> {
        let previous = before.publication;
        let (dirty, paused, fields): (u32, bool, &[(u32, u32)]) = match update {
            E1Pcm16Update::RunState(paused) => (0x104, paused, &[(pb::RUNNING, pb::IS_STREAM)]),
            E1Pcm16Update::Ratio(_) => (0x20100, false, &[(pb::RATIO, pb::FRAC)]),
            E1Pcm16Update::Envelope => (0x100, false, &[]),
            E1Pcm16Update::StereoMix { .. } => (
                VPB_STEREO_MIX_DIRTY,
                false,
                &[
                    (pb::MIXER_CONTROL, pb::RUNNING),
                    (pb::MIXER, pb::MIXER + 0x30),
                    (pb::REMOTE, pb::REMOTE + 2),
                ],
            ),
        };
        if !self.e1_pcm16_pause_applied(previous, paused) {
            return None;
        }
        let mut voices = Vec::with_capacity(2);
        let envelope = pb::VOL_ENV as usize..pb::LOOPING as usize;
        if !self.e1_ax_blocks_match(previous, generation, dirty, |recorded, source, dsp| {
            let i = voices.len();
            let Some(vpb) = self.mem.ram(recorded.voice.source, VPB_BYTES as usize) else {
                return false;
            };
            let Some(sync) = self.mem.ram(recorded.voice.ax_voice + 4, 8) else {
                return false;
            };
            if dsp != before.dsp[i]
                || half(source, pb::RUNNING) != u16::from(!paused)
                || word(vpb, 0x20) != u32::from(paused)
                || source[envelope.clone()] != sync[4..]
            {
                return false;
            }
            match update {
                E1Pcm16Update::Ratio(ratio)
                    if word(source, pb::RATIO as usize) != ratio
                        || recorded
                            .voice
                            .voice
                            .checked_add(0xA2)
                            .and_then(|address| self.mem.ram(address, 2))
                            .is_none_or(|flags| half(flags, 0) & 4 != 0) =>
                {
                    return false;
                }
                E1Pcm16Update::Envelope if word(sync, 0) != 0 => return false,
                E1Pcm16Update::StereoMix { targets, buses } => {
                    let Some(original) = before.owner_mix[i] else {
                        return false;
                    };
                    let Some(owner) = self.mem.ram(recorded.voice.ax_voice, 0x36) else {
                        return false;
                    };
                    if !e1_ax_stereo_mix_only(&before.cpu[i], buses)
                        || !e1_pcm16_stereo_mix_matches(
                            source, dsp, owner, original, targets[i], buses,
                        )
                        || recorded
                            .voice
                            .voice
                            .checked_add(0xBC)
                            .and_then(|address| self.mem.ram(address, 4))
                            .is_none_or(|mode| {
                                let output = word(mode, 0);
                                output >= 2
                                    || (buses == E1StereoMixBuses::MainAndAuxA && output != 1)
                            })
                    {
                        return false;
                    }
                }
                _ => {}
            }
            let mut expected_cpu = before.cpu[i];
            let mut expected_dsp = before.dsp[i];
            for (start, end) in fields.iter().copied().chain([(pb::VOL_ENV, pb::LOOPING)]) {
                let fields = start as usize..end as usize;
                expected_cpu[fields.clone()].copy_from_slice(&source[fields.clone()]);
                expected_dsp[fields.clone()].copy_from_slice(&source[fields]);
            }
            if source != expected_cpu {
                return false;
            }
            voices.push(E1AxPublishedVoice {
                voice: recorded.voice,
                buffer: recorded.buffer,
                data: recorded.data.clone(),
                source_image: expected_cpu,
                dsp_image: expected_dsp,
                loop_windows: recorded.loop_windows.clone(),
            });
            true
        }) {
            return None;
        }
        Some(E1AxPublication {
            ring: previous.ring,
            voices: voices.try_into().ok()?,
            retained: previous.retained.clone(),
            update: Some(E1AxPlaybackUpdate::Pcm16RunState {
                period: before.period,
                paused,
                mix: match update {
                    E1Pcm16Update::StereoMix { buses, .. } => Some(buses),
                    _ => None,
                },
            }),
        })
    }

    fn e1_pcm16_pause_applied<const N: usize>(
        &self,
        publication: &E1AxPublication<N>,
        paused: bool,
    ) -> bool {
        let Some(paused_flags) = publication
            .ring
            .player
            .checked_add(0x107)
            .and_then(|address| self.mem.ram(address, 3))
        else {
            return false;
        };
        let state = u8::from(paused);
        (paused_flags[0] != 0 || paused_flags[2] != 0) == paused
            && paused_flags[1] == state
            && publication.voices.iter().all(|recorded| {
                recorded
                    .voice
                    .voice
                    .checked_add(0x9C)
                    .and_then(|address| self.mem.ram(address, 8))
                    .is_some_and(|flags| {
                        flags[..5] == [1, 1, 1, state, state] && half(flags, 6) & 2 == 0
                    })
            })
    }

    /// Checks all images after guest service clears the dirty flags and before
    /// submission of the associated DSP mailbox command.
    pub fn verify_e1_ax_published<'a, const N: usize>(
        &self,
        publication: &'a E1AxPublication<N>,
        generation: u64,
    ) -> Option<VerifiedE1AxPublication<'a, N>> {
        self.e1_ax_blocks_match(publication, generation, 0, |expected, source, dsp| {
            source == expected.source_image && dsp == expected.dsp_image
        })
        .then_some(VerifiedE1AxPublication(publication))
    }

    pub fn verify_e1_stereo_ax_published<'a>(
        &self,
        publication: &'a E1StereoAxPublication,
        generation: u64,
    ) -> Option<VerifiedE1StereoAxPublication<'a>> {
        self.verify_e1_ax_published(publication, generation)
    }

    /// Verifies the flags-zero E1 readback of RUNNING, volume and the cursor.
    /// For terminal stops, observe the halted voice at the zero buffer
    /// before the guest completion callback releases it.
    pub fn verify_e1_ax_readback<const N: usize>(
        &self,
        published: &VerifiedE1AxPublication<'_, N>,
        generation: u64,
    ) -> bool {
        self.e1_ax_blocks_match(published.0, generation, 0, |recorded, source, dsp| {
            if let Some(E1AxPlaybackUpdate::TerminalStop(stop)) = published.0.update {
                if half(dsp, pb::RUNNING) != 0 || word(dsp, pb::CUR_ADDR as usize) != stop {
                    return false;
                }
            }
            if let Some(E1AxPlaybackUpdate::Pcm16RunState { paused, mix, .. }) = published.0.update
            {
                if half(dsp, pb::RUNNING) != u16::from(!paused)
                    || word(dsp, pb::RATIO as usize)
                        != word(&recorded.dsp_image, pb::RATIO as usize)
                    || half(dsp, pb::VOL_ENV + 2) != half(&recorded.dsp_image, pb::VOL_ENV + 2)
                    || (paused && dsp != recorded.dsp_image)
                    || mix.is_some_and(|buses| {
                        !e1_ax_stereo_mix_only(dsp, buses)
                            || word(dsp, pb::MIXER_CONTROL as usize)
                                != word(&recorded.dsp_image, pb::MIXER_CONTROL as usize)
                            || (0..buses.routes()).any(|route| {
                                let delta = pb::MIXER + 4 * route as u32 + 2;
                                half(dsp, delta) != half(&recorded.dsp_image, delta)
                            })
                    })
                {
                    return false;
                }
            }
            if recorded.loop_windows.as_ref().is_some_and(|windows| {
                let cursor = word(dsp, pb::CUR_ADDR as usize);
                (published.0.ring.codec == BrstmCodec::DspAdpcm && cursor & 15 == 1)
                    || windows.iter().all(|window| !window.contains(&cursor))
            }) {
                return false;
            }
            let mut expected = recorded.source_image;
            if !e1_ax_static_fields_match(dsp, &recorded.dsp_image) {
                return false;
            }
            for (offset, size) in [(pb::RUNNING, 2), (pb::VOL_ENV, 2), (pb::CUR_ADDR, 4)] {
                let range = offset as usize..offset as usize + size;
                expected[range.clone()].copy_from_slice(&dsp[range]);
            }
            source == expected
        })
    }

    pub fn verify_e1_stereo_ax_readback(
        &self,
        published: &VerifiedE1StereoAxPublication<'_>,
        generation: u64,
    ) -> bool {
        self.verify_e1_ax_readback(published, generation)
    }

    fn e1_ax_ring_is_current(&self, ring: E1AxRingObservation, generation: u64) -> bool {
        let player = self.mem.ram(ring.player, 0x814);
        self.version == Version::E1
            && ring.generation == generation
            && ring.ram_epoch == self.mem.code_epoch()
            && self
                .e1_file_identity(ring.player, ring.file_stream)
                .is_some_and(|descriptor| e1_dvd_file_key(descriptor) == ring.file_key)
            && player.is_some_and(|player| {
                word(player, 0xC0) == e1_stream_mode(ring.codec)
                    && word(player, 0xC8) as usize == ring.file_channels
                    && word(player, 0x810) as usize == ring.active_channels
                    && half(player, 0xD0) == ring.data_prefix
            })
    }

    fn e1_ax_blocks_match<const N: usize>(
        &self,
        publication: &E1AxPublication<N>,
        generation: u64,
        expected_dirty: u32,
        mut compare: impl FnMut(&E1AxPublishedVoice, &[u8], &[u8]) -> bool,
    ) -> bool {
        let ring = publication.ring;
        if !self.e1_ax_ring_is_current(ring, generation) {
            return false;
        }
        if publication
            .retained
            .iter()
            .any(|batch| !self.e1_ax_retained_batch_matches(batch, generation))
        {
            return false;
        }
        match publication.update {
            Some(E1AxPlaybackUpdate::AdpcmRefillPredictor) => {
                if ring
                    .player
                    .checked_add(0x10B)
                    .and_then(|flags| self.mem.ram(flags, 2))
                    != Some(&[0, 0])
                {
                    return false;
                }
            }
            Some(E1AxPlaybackUpdate::TerminalStop(stop))
                if self.e1_terminal_stop_cursor(ring.player, ring.codec) != Some(stop) =>
            {
                return false;
            }
            Some(
                E1AxPlaybackUpdate::SeekPrefill(period)
                | E1AxPlaybackUpdate::Pcm16RunState { period, .. },
            ) if ring
                .player
                .checked_add(0x134)
                .and_then(|address| self.mem.ram(address, 4))
                .is_none_or(|bytes| word(bytes, 0) != period) =>
            {
                return false;
            }
            _ => {}
        }
        let run_state = match publication.update {
            Some(E1AxPlaybackUpdate::Pcm16RunState { paused, .. }) if expected_dirty == 0 => {
                if !self.e1_pcm16_pause_applied(publication, paused) {
                    return false;
                }
                true
            }
            _ => false,
        };
        let loop_history = pb::LOOP_PRED_SCALE as usize..pb::LPF as usize;
        publication
            .voices
            .chunks(2)
            .enumerate()
            .all(|(index, voices)| {
                let first = index * 2;
                let Some(channels) =
                    E1ChannelBatch::new(first, voices.len(), ring.file_channels, N)
                else {
                    return false;
                };
                let Some(buffers) =
                    self.e1_ring_targets(ring.player, ring.slot, ring.width, channels)
                else {
                    return false;
                };
                voices.iter().enumerate().all(|(i, recorded)| {
                    let voice = recorded.voice;
                    let (Some(source), Some(dsp)) = (
                        self.mem.ram(voice.source, VPB_BYTES as usize),
                        self.mem.ram(voice.destination, pb::SIZE),
                    ) else {
                        return false;
                    };
                    let history_matches = match publication.update {
                        Some(E1AxPlaybackUpdate::AdpcmMountedHead) => {
                            self.e1_adpcm_loop_head(ring.player, first + i)
                                == Some(&recorded.dsp_image[loop_history.clone()])
                        }
                        Some(E1AxPlaybackUpdate::AdpcmRefillPredictor) => {
                            self.e1_adpcm_refill_predictor(ring.player, first + i)
                                == Some(half(&recorded.dsp_image, pb::LOOP_PRED_SCALE))
                        }
                        _ => true,
                    };
                    buffers[i] == recorded.buffer
                        && word(source, 0x1C) == expected_dirty
                        && (!run_state || word(source, 0x20) == 0)
                        && history_matches
                        && self.e1_ax_voice(ring.player, voice.source, (first + i) as u8)
                            == Some(voice)
                        && self.mem.ram(recorded.buffer, ring.width) == Some(recorded.data.as_ref())
                        && compare(recorded, &source[VPB_IMAGE..], dsp)
                })
            })
    }

    fn e1_ax_retained_batch_matches(&self, batch: &E1AxRetainedBatch, generation: u64) -> bool {
        let ring = batch.ring;
        self.e1_ax_ring_is_current(ring, generation)
            && self.e1_ring_targets(ring.player, ring.slot, ring.width, batch.channels)
                == Some(batch.buffers)
            && batch.buffers[..batch.channels.count]
                .iter()
                .enumerate()
                .all(|(i, &buffer)| {
                    self.mem.ram(buffer, ring.width)
                        == Some(&batch.data[i * ring.width..(i + 1) * ring.width])
                })
    }

    fn e1_ring_targets(
        &self,
        player: u32,
        slot: u32,
        width: usize,
        channels: E1ChannelBatch,
    ) -> Option<[u32; 2]> {
        let ring_table_end = 0x818 + 0x34 * (channels.active_channels - 1) + 4;
        let p = self.mem.ram(player, ring_table_end)?;
        let (slots, stride) = (word(p, 0x120), word(p, 0x11C));
        if !(4..=32).contains(&slots)
            || ((channels.file_channels > 2 || channels.active_channels != channels.file_channels)
                && !channels.matches_counts(p))
            || slot >= slots
            || stride > STAGING_BYTES / 2
            || width > stride as usize
        {
            return None;
        }
        let slot_offset = stride.checked_mul(slot)?;
        let ring_size = stride.checked_mul(slots)? as usize;
        let base = |channel| word(p, 0x818 + 0x34 * channel);
        let physical = |address| (address & 0x1FFF_FFFFu32) as usize;
        let mut buffers = [0; 2];
        for (channel, result) in (channels.first..channels.first + channels.count).zip(&mut buffers)
        {
            let addr = base(channel);
            let buffer = addr.checked_add(slot_offset)?;
            if addr & 7 != 0 || !matches!(addr >> 29, 0 | 4 | 6) || buffer & 7 != 0 {
                return None;
            }
            self.mem.ram(addr, ring_size)?;
            if (0..channels.active_channels).any(|other| {
                other != channel && physical(addr).abs_diff(physical(base(other))) < ring_size
            }) {
                return None;
            }
            let start = physical(buffer);
            let stage = physical(STAGING);
            if start < stage + channels.count * width && stage < start + width {
                return None;
            }
            *result = buffer;
        }
        Some(buffers)
    }

    fn e1_ax_voices(
        &self,
        player: u32,
        channels: E1ChannelBatch,
        sources: &[u32],
    ) -> Option<Vec<E1AxVoice>> {
        sources
            .iter()
            .enumerate()
            .map(|(channel, &source)| {
                self.e1_ax_voice(player, source, (channels.first + channel) as u8)
            })
            .collect()
    }

    fn e1_ax_voice(&self, player: u32, source: u32, channel: u8) -> Option<E1AxVoice> {
        if self.cpu.gpr[13] != 0x8042_F680 {
            return None;
        }
        // r13-0x5078: DSP PBs, r13-0x5070: source VPBs, r13-0x506C: count.
        let table = self.mem.ram(0x8042_A608, 16)?;
        let (pbs, vpbs, count) = (word(table, 0), word(table, 8), word(table, 12));
        let vpb = self.mem.ram(source, VPB_BYTES as usize)?;
        let index = word(vpb, 0x18);
        if pbs == 0
            || vpbs == 0
            || count > 128
            || index >= count
            || source != vpbs.checked_add(index * VPB_BYTES)?
            || word(vpb, 0x10) != 0x8026_26F0
        // AxVoice::VoiceCallback
        {
            return None;
        }
        let (pb_len, vpb_len) = (
            count as usize * pb::SIZE,
            count as usize * VPB_BYTES as usize,
        );
        let (pb_base, vpb_base) = (
            self.mem.ram(pbs, pb_len)?.as_ptr().addr(),
            self.mem.ram(vpbs, vpb_len)?.as_ptr().addr(),
        );
        if pb_base < vpb_base + vpb_len && vpb_base < pb_base + pb_len {
            return None;
        }
        let destination = pbs.checked_add(index * pb::SIZE as u32)?;
        let ax_voice = word(vpb, 0x14);
        let ax = self.mem.ram(ax_voice, 0x40)?;
        if ax_voice == 0 || word(ax, 0) != source || word(ax, 0x38) != 0x8028_1EF0 {
            return None;
        }
        let voice = word(ax, 0x3C);
        let v = self.mem.ram(voice, 0x9C)?;
        if voice == 0 || word(v, 0x94) != 0x8027_EEF0 {
            return None;
        }
        let track = word(v, 0x98);
        let track_offset = track.checked_sub(player.checked_add(0xB58)?)?;
        let tracks = word(self.mem.ram(player.checked_add(0x80C)?, 4)?, 0);
        if tracks > 8 || track_offset % 0x38 != 0 || track_offset / 0x38 >= tracks {
            return None;
        }
        let t = self.mem.ram(track, 0x12)?;
        let (rows, cols) = (word(v, 0x8C), word(v, 0x90));
        if t[0] == 0
            || word(t, 4) != voice
            || !(1..=2).contains(&rows)
            || !(1..=4).contains(&cols)
            || word(t, 0xC) != rows
        {
            return None;
        }
        let mut found = None;
        for row in 0..rows {
            for col in 0..cols {
                if word(v, (0xC + 0x10 * row + 4 * col) as usize) == ax_voice {
                    if t[0x10 + row as usize] != channel || found.is_some() {
                        return None;
                    }
                    found = Some(row);
                }
            }
        }
        Some(E1AxVoice {
            source,
            destination,
            ax_voice,
            voice,
            track,
            row: found?,
        })
    }
}

fn e1_stream_mode(codec: BrstmCodec) -> u32 {
    // E1 LoadHeader writes these NW4R SampleFormat values at player + 0xC0.
    match codec {
        BrstmCodec::Pcm8 => 2,
        BrstmCodec::Pcm16 => 1,
        BrstmCodec::DspAdpcm => 3,
    }
}

fn e1_ax_format(codec: BrstmCodec) -> u16 {
    match codec {
        BrstmCodec::Pcm8 => FMT_PCM8,
        BrstmCodec::Pcm16 => FMT_PCM16,
        BrstmCodec::DspAdpcm => FMT_ADPCM,
    }
}

fn e1_ax_stereo_mix_only(pb_image: &[u8], buses: E1StereoMixBuses) -> bool {
    word(pb_image, pb::MIXER_CONTROL as usize) & !buses.control_mask() == 0
        && half(pb_image, pb::REMOTE) == 0
        && pb_image[pb::MIXER as usize + 4 * buses.routes()..(pb::MIXER + 0x30) as usize]
            .iter()
            .all(|&v| v == 0)
}

fn e1_stereo_mix_owner_only(owner: &[u8]) -> bool {
    half(owner, 0x22) == 0 && owner[0x28..].iter().all(|&v| v == 0)
}

fn e1_pcm16_stereo_mix_matches(
    source: &[u8],
    dsp: &[u8],
    owner: &[u8],
    original: [u16; 4],
    targets: [u16; 4],
    buses: E1StereoMixBuses,
) -> bool {
    let routes = buses.routes();
    if !e1_ax_stereo_mix_only(source, buses)
        || !e1_ax_stereo_mix_only(dsp, buses)
        || word(owner, 4) != 0
        || owner[0x1C] != 0
        || !e1_stereo_mix_owner_only(owner)
        || original[routes..].iter().any(|&gain| gain != 0)
        || AX_STEREO_MIX_OWNER_GAINS[routes..]
            .iter()
            .any(|&offset| half(owner, offset) != 0)
    {
        return false;
    }
    let mut control = 0;
    for (channel, (&owner_gain, (initial, target))) in AX_STEREO_MIX_OWNER_GAINS[..routes]
        .iter()
        .zip(original.into_iter().zip(targets))
        .enumerate()
    {
        let gain = pb::MIXER + channel as u32 * 4;
        let slope = if target == 0 {
            0
        } else {
            (i32::from(target) - i32::from(initial)) / FRAME as i32
        };
        let endpoint = if slope == 0 {
            target
        } else {
            (i32::from(initial) + slope * FRAME as i32) as u16
        };
        if half(dsp, gain) != initial
            || half(source, gain) != initial
            || half(source, gain + 2) != slope as u16
            || half(owner, owner_gain) != endpoint
        {
            return false;
        }
        // SetVoiceMix uses one shared ramp bit for each stereo bus.
        let enable = 1 << (channel % 2);
        let lane = if slope != 0 {
            enable | 4
        } else if initial != 0 {
            enable
        } else {
            0
        };
        control |= lane << (16 * (channel / 2));
    }
    word(source, pb::MIXER_CONTROL as usize) == control
}

fn e1_ax_static_fields_match(dsp: &[u8], recorded: &[u8; pb::SIZE]) -> bool {
    [
        pb::IS_STREAM..pb::IS_STREAM + 2,
        pb::LOOPING..pb::CUR_ADDR,
        pb::COEFS..pb::PRED_SCALE,
        pb::LOOP_PRED_SCALE..pb::LPF,
    ]
    .into_iter()
    .all(|fields| {
        let fields = fields.start as usize..fields.end as usize;
        dsp[fields.clone()] == recorded[fields]
    })
}

fn e1_project_loop_images(cpu: &mut [u8; pb::SIZE], dsp: &mut [u8; pb::SIZE], adpcm: bool) {
    // AX service reads back RUNNING and CUR_ADDR for both loop dirty masks.
    for field in [pb::RUNNING..pb::IS_STREAM, pb::CUR_ADDR..pb::COEFS] {
        let field = field.start as usize..field.end as usize;
        cpu[field.clone()].copy_from_slice(&dsp[field]);
    }
    for field in [pb::LOOPING..pb::FORMAT, pb::LOOP_ADDR..pb::CUR_ADDR] {
        let field = field.start as usize..field.end as usize;
        dsp[field.clone()].copy_from_slice(&cpu[field]);
    }
    if adpcm {
        for field in [
            pb::IS_STREAM..pb::IS_STREAM + 2,
            pb::VOL_ENV..pb::LOOPING,
            pb::LOOP_PRED_SCALE..pb::LPF,
        ] {
            let field = field.start as usize..field.end as usize;
            dsp[field.clone()].copy_from_slice(&cpu[field]);
        }
    }
}

fn e1_pcm_gain(codec: BrstmCodec) -> Option<u16> {
    match codec {
        BrstmCodec::Pcm8 => Some(0x0100),
        BrstmCodec::Pcm16 => Some(0x0800),
        BrstmCodec::DspAdpcm => None,
    }
}

fn e1_ax_slot(codec: BrstmCodec, buffer: u32, width: u32) -> std::ops::Range<u32> {
    let start = buffer & 0x1FFF_FFFF;
    // Include terminal padding, since the copy writes it too.
    match codec {
        BrstmCodec::Pcm8 => start..start + width,
        BrstmCodec::Pcm16 => start / 2..start / 2 + width.div_ceil(2),
        BrstmCodec::DspAdpcm => start * 2..(start + width) * 2,
    }
}

fn e1_dvd_file_key([vtable, _, start, length]: [u32; 4]) -> [u32; 3] {
    [vtable, start, length]
}

fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

fn half(bytes: &[u8], offset: u32) -> u16 {
    let offset = offset as usize;
    u16::from_be_bytes(bytes[offset..offset + 2].try_into().unwrap())
}
