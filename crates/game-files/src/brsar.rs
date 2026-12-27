//! The sound archive (`Sound/wii_mj2d_sound.brsar`, `RSAR`) and the files
//! inside it: wave sounds (`RWSD`), instrument banks (`RBNK`), sequences
//! (`RSEQ`) and their wave archives (`RWAR` of `RWAV`).
//!
//! Layouts follow these public descriptions (no code is copied):
//! * ogws, `include/nw4r/snd/snd_{SoundArchiveFile,Util,WsdFile,BankFile,
//!   SeqFile,WaveFile}.h` and the matching `.cpp` (github.com/kiwi515/ogws,
//!   CC0-1.0);
//! * RhythmRevolution, `docs/specs/{soundArchive,waveSoundData,bank,
//!   waveArchive}.md` (github.com/Gota7/RhythmRevolution, no licence file:
//!   read for facts only).
//!
//! The `LABL` block of a sequence is in neither; its layout here is what the
//! game's own files hold. Only the versions this game ships are read for
//! `RWSD` (1.3) and `RBNK` (1.2), which keep their waves in an `RWAR`. The
//! name lookup trees of the symbol block are not read.

use crate::Error;

/// Checked big-endian reads: nothing here may panic on a damaged file.
#[derive(Clone, Copy)]
pub(crate) struct Bytes<'a>(pub &'a [u8]);

impl<'a> Bytes<'a> {
    pub fn slice(self, at: usize, len: usize) -> Result<&'a [u8], Error> {
        at.checked_add(len)
            .and_then(|end| self.0.get(at..end))
            .ok_or_else(|| {
                Error(format!(
                    "{len} bytes at {at:#x} pass the end ({:#x})",
                    self.0.len()
                ))
            })
    }
    pub fn u8(self, at: usize) -> Result<u8, Error> {
        Ok(self.slice(at, 1)?[0])
    }
    pub fn u16(self, at: usize) -> Result<u16, Error> {
        Ok(u16::from_be_bytes(crate::array(self.slice(at, 2)?, 0)))
    }
    pub fn u32(self, at: usize) -> Result<u32, Error> {
        Ok(u32::from_be_bytes(crate::array(self.slice(at, 4)?, 0)))
    }
    pub fn f32(self, at: usize) -> Result<f32, Error> {
        Ok(f32::from_bits(self.u32(at)?))
    }
    /// A `u32` used as an offset or size.
    pub fn at(self, at: usize) -> Result<usize, Error> {
        Ok(self.u32(at)? as usize)
    }
    /// A count at `at` of records of `stride` bytes that must follow it.
    pub fn count(self, at: usize, stride: usize) -> Result<usize, Error> {
        let n = self.at(at)?;
        self.slice(at + 4, n.saturating_mul(stride))?;
        Ok(n)
    }
    /// The zero-terminated string at `at`.
    pub fn string(self, at: usize) -> Result<String, Error> {
        let rest = self.0.get(at..).unwrap_or(&[]);
        let len = rest
            .iter()
            .position(|&c| c == 0)
            .ok_or_else(|| Error(format!("unterminated string at {at:#x}")))?;
        Ok(String::from_utf8_lossy(&rest[..len]).into_owned())
    }
}

/// A file header: magic, byte order mark and version.
fn header(b: Bytes, magic: &[u8; 4]) -> Result<u16, Error> {
    if b.slice(0, 4)? != magic || b.u16(4)? != 0xfeff {
        return Err(Error(format!(
            "not a {} file",
            String::from_utf8_lossy(magic)
        )));
    }
    b.u16(6)
}

/// The block whose offset and size are stored at `at`, checked for `magic`.
fn block<'a>(b: Bytes<'a>, at: usize, magic: &[u8; 4]) -> Result<Bytes<'a>, Error> {
    let block = Bytes(b.slice(b.at(at)?, b.at(at + 4)?)?);
    if block.slice(0, 4)? != magic {
        return Err(Error(format!(
            "block {} missing",
            String::from_utf8_lossy(magic)
        )));
    }
    Ok(block)
}

/// A block's body: what offsets inside it count from.
fn body(block: Bytes) -> Result<Bytes, Error> {
    Ok(Bytes(block.slice(8, block.0.len().saturating_sub(8))?))
}

/// The eight-byte reference at `at`: its data type and its offset from the
/// block body, `None` if null. Only offset references occur in files.
fn reference(b: Bytes, at: usize) -> Result<Option<(u8, usize)>, Error> {
    let (absolute, kind, value) = (b.u8(at)? == 0, b.u8(at + 1)?, b.at(at + 4)?);
    match (value, absolute) {
        (0, _) => Ok(None),
        (_, true) => Err(Error(format!("address reference at {at:#x}"))),
        _ => Ok(Some((kind, value))),
    }
}

fn required(b: Bytes, at: usize) -> Result<usize, Error> {
    reference(b, at)?
        .map(|r| r.1)
        .ok_or_else(|| Error(format!("null reference at {at:#x}")))
}

/// Reads each entry of the reference table at `at`.
fn table<T>(
    b: Bytes,
    at: usize,
    mut read: impl FnMut(usize) -> Result<T, Error>,
) -> Result<Vec<T>, Error> {
    (0..b.count(at, 8)?)
        .map(|i| read(required(b, at + 4 + 8 * i)?))
        .collect()
}

/// An id that may be absent (`0xffffffff`).
fn optional(id: u32) -> Option<u32> {
    (id != u32::MAX).then_some(id)
}

// ---------------------------------------------------------------- archive

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound3d {
    pub flags: u32,
    pub decay_curve: u8,
    pub decay_ratio: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SoundKind {
    /// Starts `data_offset` bytes into its sequence's data.
    Sequence {
        data_offset: u32,
        bank_id: u32,
        alloc_track: u32,
        channel_priority: u8,
        release_priority_fix: u8,
    },
    /// The sound's file has the stream's path.
    Stream,
    /// Entry `index` of its `RWSD`.
    Wave {
        index: u32,
        alloc_track: u32,
        channel_priority: u8,
        release_priority_fix: u8,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sound {
    pub name: Option<u32>,
    pub file_id: u32,
    pub player_id: u32,
    pub param_3d: Sound3d,
    pub volume: u8,
    pub player_priority: u8,
    pub remote_filter: u8,
    pub kind: SoundKind,
    pub user_params: [u32; 2],
    pub pan_mode: u8,
    pub pan_curve: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bank {
    pub name: Option<u32>,
    pub file_id: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Player {
    pub name: Option<u32>,
    pub max_sounds: u8,
    pub heap_size: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilePosition {
    pub group: u32,
    pub item: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    pub size: u32,
    pub wave_size: u32,
    /// Set for a file outside the archive, relative to the archive's folder.
    pub external_path: Option<String>,
    pub positions: Vec<FilePosition>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupItem {
    pub file_id: u32,
    pub offset: u32,
    pub size: u32,
    pub wave_offset: u32,
    pub wave_size: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub name: Option<u32>,
    /// Where the group's files and its waves start in the archive.
    pub offset: u32,
    pub size: u32,
    pub wave_offset: u32,
    pub wave_size: u32,
    pub items: Vec<GroupItem>,
}

/// How many of each the game may play at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Limits {
    pub sequences: u16,
    pub sequence_tracks: u16,
    pub streams: u16,
    pub stream_tracks: u16,
    pub stream_channels: u16,
    pub waves: u16,
    pub wave_tracks: u16,
}

/// A file's bytes and its wave data (empty if it has none).
pub type FileData<'a> = (&'a [u8], &'a [u8]);

#[derive(Clone, Debug)]
pub struct SoundArchive<'a> {
    data: &'a [u8],
    pub version: u16,
    /// The labels that `name` fields index.
    pub names: Vec<String>,
    pub sounds: Vec<Sound>,
    pub banks: Vec<Bank>,
    pub players: Vec<Player>,
    pub files: Vec<FileEntry>,
    pub groups: Vec<Group>,
    pub limits: Limits,
}

impl<'a> SoundArchive<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self, Error> {
        let b = Bytes(data);
        let version = header(b, b"RSAR")?;

        let symbols = body(block(b, 0x10, b"SYMB")?)?;
        let at = symbols.at(0)?;
        let names = (0..symbols.count(at, 4)?)
            .map(|i| symbols.string(symbols.at(at + 4 + 4 * i)?))
            .collect::<Result<Vec<_>, _>>()?;

        let info = body(block(b, 0x18, b"INFO")?)?;
        let named = |at: usize| -> Result<Option<u32>, Error> {
            let id = optional(info.u32(at)?);
            match id {
                Some(i) if i as usize >= names.len() => {
                    Err(Error(format!("name {i} of {}", names.len())))
                }
                _ => Ok(id),
            }
        };
        let part = |i: usize| required(info, 8 * i);

        let sounds = table(info, part(0)?, |s| {
            let detail = required(info, s + 0x18)?;
            let kind = match info.u8(s + 0x16)? {
                1 => SoundKind::Sequence {
                    data_offset: info.u32(detail)?,
                    bank_id: info.u32(detail + 4)?,
                    alloc_track: info.u32(detail + 8)?,
                    channel_priority: info.u8(detail + 0xc)?,
                    release_priority_fix: info.u8(detail + 0xd)?,
                },
                2 => SoundKind::Stream,
                3 => SoundKind::Wave {
                    index: info.u32(detail)?,
                    alloc_track: info.u32(detail + 4)?,
                    channel_priority: info.u8(detail + 8)?,
                    release_priority_fix: info.u8(detail + 9)?,
                },
                other => return Err(Error(format!("sound type {other}"))),
            };
            let p = required(info, s + 0xc)?;
            Ok(Sound {
                name: named(s)?,
                file_id: info.u32(s + 4)?,
                player_id: info.u32(s + 8)?,
                param_3d: Sound3d {
                    flags: info.u32(p)?,
                    decay_curve: info.u8(p + 4)?,
                    decay_ratio: info.u8(p + 5)?,
                },
                volume: info.u8(s + 0x14)?,
                player_priority: info.u8(s + 0x15)?,
                remote_filter: info.u8(s + 0x17)?,
                kind,
                user_params: [info.u32(s + 0x20)?, info.u32(s + 0x24)?],
                pan_mode: info.u8(s + 0x28)?,
                pan_curve: info.u8(s + 0x29)?,
            })
        })?;
        let banks = table(info, part(1)?, |s| {
            Ok(Bank {
                name: named(s)?,
                file_id: info.u32(s + 4)?,
            })
        })?;
        let players = table(info, part(2)?, |s| {
            Ok(Player {
                name: named(s)?,
                max_sounds: info.u8(s + 4)?,
                heap_size: info.u32(s + 8)?,
            })
        })?;
        let files = table(info, part(3)?, |s| {
            Ok(FileEntry {
                size: info.u32(s)?,
                wave_size: info.u32(s + 4)?,
                external_path: reference(info, s + 0xc)?
                    .map(|(_, at)| info.string(at))
                    .transpose()?,
                positions: match reference(info, s + 0x14)? {
                    Some((_, at)) => table(info, at, |p| {
                        Ok(FilePosition {
                            group: info.u32(p)?,
                            item: info.u32(p + 4)?,
                        })
                    })?,
                    None => Vec::new(),
                },
            })
        })?;
        let groups = table(info, part(4)?, |s| {
            Ok(Group {
                name: named(s)?,
                offset: info.u32(s + 0x10)?,
                size: info.u32(s + 0x14)?,
                wave_offset: info.u32(s + 0x18)?,
                wave_size: info.u32(s + 0x1c)?,
                items: table(info, required(info, s + 0x20)?, |e| {
                    Ok(GroupItem {
                        file_id: info.u32(e)?,
                        offset: info.u32(e + 4)?,
                        size: info.u32(e + 8)?,
                        wave_offset: info.u32(e + 0xc)?,
                        wave_size: info.u32(e + 0x10)?,
                    })
                })?,
            })
        })?;
        let l = part(5)?;
        let limits = Limits {
            sequences: info.u16(l)?,
            sequence_tracks: info.u16(l + 2)?,
            streams: info.u16(l + 4)?,
            stream_tracks: info.u16(l + 6)?,
            stream_channels: info.u16(l + 8)?,
            waves: info.u16(l + 10)?,
            wave_tracks: info.u16(l + 12)?,
        };
        Ok(Self {
            data,
            version,
            names,
            sounds,
            banks,
            players,
            files,
            groups,
            limits,
        })
    }

    pub fn name(&self, id: Option<u32>) -> Option<&str> {
        self.names.get(id? as usize).map(String::as_str)
    }

    /// A group item's file and its wave data (empty if it has none).
    pub fn item_data(&self, group: &Group, item: &GroupItem) -> Result<FileData<'a>, Error> {
        let part = |base: u32, offset: u32, size: u32| {
            if size == 0 {
                return Ok(&[][..]);
            }
            Bytes(self.data).slice(
                (base as usize).saturating_add(offset as usize),
                size as usize,
            )
        };
        Ok((
            part(group.offset, item.offset, item.size)?,
            part(group.wave_offset, item.wave_offset, item.wave_size)?,
        ))
    }

    /// The file and wave data of `file_id`, from the first group that holds
    /// it; `None` for an external file or an unknown id.
    pub fn file_data(&self, file_id: u32) -> Result<Option<FileData<'a>>, Error> {
        let Some(position) = self
            .files
            .get(file_id as usize)
            .and_then(|f| f.positions.first())
        else {
            return Ok(None);
        };
        let group = self.groups.get(position.group as usize);
        let found = group.and_then(|g| Some((g, g.items.get(position.item as usize)?)));
        let (group, item) = found.ok_or_else(|| Error(format!("file {file_id}: bad position")))?;
        self.item_data(group, item).map(Some)
    }
}

// ---------------------------------------------------------------- RWSD

/// How one wave is played, in a wave sound or an instrument.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// Index into the file's wave archive; negative plays nothing.
    pub wave: i32,
    /// Attack, decay, sustain, release.
    pub envelope: [u8; 4],
    pub hold: u8,
    pub original_key: u8,
    pub volume: u8,
    pub pan: u8,
    pub pitch: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoteEvent {
    pub position: f32,
    pub length: f32,
    pub note: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WaveSound {
    pub pitch: f32,
    pub pan: u8,
    pub surround_pan: u8,
    pub fx_send: [u8; 3],
    pub main_send: u8,
    pub tracks: Vec<Vec<NoteEvent>>,
    pub notes: Vec<Note>,
}

/// The note record shared by `RWSD` and `RBNK`. Byte 9 (in a bank: how the
/// wave is named) has to be 0, an index.
fn note(b: Bytes, at: usize) -> Result<Note, Error> {
    Ok(Note {
        wave: b.u32(at)? as i32,
        envelope: crate::array(b.slice(at + 4, 4)?, 0),
        hold: b.u8(at + 8)?,
        original_key: b.u8(at + 0xc)?,
        volume: b.u8(at + 0xd)?,
        pan: b.u8(at + 0xe)?,
        pitch: b.f32(at + 0x10)?,
    })
}

/// The wave sounds of an `RWSD` 1.3.
pub fn wave_sounds(data: &[u8]) -> Result<Vec<WaveSound>, Error> {
    let file = Bytes(data);
    let version = header(file, b"RWSD")?;
    if version != 0x0103 {
        return Err(Error(format!("RWSD version {version:#06x}")));
    }
    let b = body(block(file, 0x10, b"DATA")?)?;
    table(b, 0, |w| {
        let info = required(b, w)?;
        let tracks = table(b, required(b, w + 8)?, |t| {
            table(b, required(b, t)?, |e| {
                Ok(NoteEvent {
                    position: b.f32(e)?,
                    length: b.f32(e + 4)?,
                    note: b.u32(e + 8)?,
                })
            })
        })?;
        Ok(WaveSound {
            pitch: b.f32(info)?,
            pan: b.u8(info + 4)?,
            surround_pan: b.u8(info + 5)?,
            fx_send: crate::array(b.slice(info + 6, 3)?, 0),
            main_send: b.u8(info + 9)?,
            tracks,
            notes: table(b, required(b, w + 0x10)?, |n| note(b, n))?,
        })
    })
}

// ---------------------------------------------------------------- RBNK

/// An instrument, or a key region inside one.
#[derive(Clone, Debug, PartialEq)]
pub enum Region {
    Empty,
    Note(Note),
    /// Each child covers the keys (then velocities) up to its limit.
    Ranges(Vec<(u8, Region)>),
    /// One child per key (then velocity) from `first` on.
    Indexed {
        first: u8,
        regions: Vec<Region>,
    },
}

impl Region {
    fn child(&self, at: u8) -> Option<&Region> {
        match self {
            Region::Empty => None,
            Region::Note(_) => Some(self),
            Region::Ranges(list) => list.iter().find(|(limit, _)| at <= *limit).map(|r| &r.1),
            Region::Indexed { first, regions } => regions.get(usize::from(at.checked_sub(*first)?)),
        }
    }

    /// The note this instrument plays for `key` at `velocity`.
    pub fn note(&self, key: u8, velocity: u8) -> Option<&Note> {
        match self.child(key)?.child(velocity)? {
            Region::Note(n) if n.wave >= 0 => Some(n),
            _ => None,
        }
    }

    /// Every note anywhere under this region.
    pub fn notes<'s>(&'s self, out: &mut Vec<&'s Note>) {
        match self {
            Region::Empty => {}
            Region::Note(n) => out.push(n),
            Region::Ranges(list) => list.iter().for_each(|r| r.1.notes(out)),
            Region::Indexed { regions, .. } => regions.iter().for_each(|r| r.notes(out)),
        }
    }
}

/// The region the reference at `at` names. Instruments split by key, then by
/// velocity: `depth` is how many splits may still follow.
fn region(b: Bytes, at: usize, depth: u8) -> Result<Region, Error> {
    let Some((kind, to)) = reference(b, at)? else {
        return Ok(Region::Empty);
    };
    Ok(match kind {
        1 => {
            if b.u8(to + 9)? != 0 {
                return Err(Error(format!("wave named by address at {to:#x}")));
            }
            Region::Note(note(b, to)?)
        }
        2 if depth > 0 => {
            let count = usize::from(b.u8(to)?);
            let limits = b.slice(to + 1, count)?;
            let refs = to + (count + 1).next_multiple_of(4);
            let list = limits.iter().enumerate();
            Region::Ranges(
                list.map(|(i, &l)| Ok((l, region(b, refs + 8 * i, depth - 1)?)))
                    .collect::<Result<_, Error>>()?,
            )
        }
        3 if depth > 0 => {
            let (first, last) = (b.u8(to)?, b.u8(to + 1)?);
            let count = (usize::from(last) + 1).saturating_sub(usize::from(first));
            let regions = (0..count)
                .map(|i| region(b, to + 4 + 8 * i, depth - 1))
                .collect::<Result<_, _>>()?;
            Region::Indexed { first, regions }
        }
        0 | 4 => Region::Empty,
        other => return Err(Error(format!("instrument region type {other}"))),
    })
}

/// The instruments (by program number) of an `RBNK` 1.2.
pub fn instruments(data: &[u8]) -> Result<Vec<Region>, Error> {
    let file = Bytes(data);
    let version = header(file, b"RBNK")?;
    if version != 0x0102 {
        return Err(Error(format!("RBNK version {version:#06x}")));
    }
    let b = body(block(file, 0x10, b"DATA")?)?;
    (0..b.count(0, 8)?)
        .map(|i| region(b, 4 + 8 * i, 2))
        .collect()
}

// ---------------------------------------------------------------- RSEQ

mod events;
pub use events::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sequence<'a> {
    /// The command bytes; a sound's `data_offset` and a label's offset point
    /// into them.
    pub commands: &'a [u8],
    pub labels: Vec<(String, u32)>,
}

pub fn sequence(data: &[u8]) -> Result<Sequence<'_>, Error> {
    let file = Bytes(data);
    let version = header(file, b"RSEQ")?;
    if version != 0x0100 {
        return Err(Error(format!("RSEQ version {version:#06x}")));
    }
    let block_data = block(file, 0x10, b"DATA")?;
    let start = block_data.at(8)?;
    let commands = block_data.slice(start, block_data.0.len().saturating_sub(start))?;
    let b = body(block(file, 0x18, b"LABL")?)?;
    let labels = (0..b.count(0, 4)?)
        .map(|i| {
            let at = b.at(4 + 4 * i)?;
            let name = String::from_utf8_lossy(b.slice(at + 8, b.at(at + 4)?)?).into_owned();
            Ok((name, b.u32(at)?))
        })
        .collect::<Result<_, Error>>()?;
    Ok(Sequence { commands, labels })
}

// ---------------------------------------------------------------- RWAR

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wave<'a> {
    /// The whole `RWAV` file.
    pub file: &'a [u8],
    /// 0: PCM8, 1: PCM16, 2: DSP ADPCM.
    pub format: u8,
    pub looped: bool,
    pub channels: u8,
    pub sample_rate: u32,
    /// As stored: DSP addresses (nibbles for ADPCM), not sample numbers.
    pub loop_start: u32,
    pub loop_end: u32,
}

fn wave(file: &[u8]) -> Result<Wave<'_>, Error> {
    let f = Bytes(file);
    header(f, b"RWAV")?;
    let b = body(block(f, 0x10, b"INFO")?)?;
    let format = b.u8(0)?;
    if format > 2 {
        return Err(Error(format!("wave format {format}")));
    }
    Ok(Wave {
        file,
        format,
        looped: b.u8(1)? != 0,
        channels: b.u8(2)?,
        sample_rate: u32::from(b.u8(3)?) << 16 | u32::from(b.u16(4)?),
        loop_start: b.u32(8)?,
        loop_end: b.u32(0xc)?,
    })
}

/// The waves of an `RWAR`, the wave data of an `RWSD` or `RBNK`.
pub fn waves(data: &[u8]) -> Result<Vec<Wave<'_>>, Error> {
    let file = Bytes(data);
    header(file, b"RWAR")?;
    let table = body(block(file, 0x10, b"TABL")?)?;
    // Wave offsets count from the start of the block, not its body.
    let waves_block = block(file, 0x18, b"DATA")?;
    (0..table.count(0, 12)?)
        .map(|i| {
            let at = 4 + 12 * i;
            wave(waves_block.slice(required(table, at)?, table.at(at + 8)?)?)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(list: &[u32]) -> Vec<u8> {
        list.iter().flat_map(|w| w.to_be_bytes()).collect()
    }

    /// A file of the given blocks, their offsets and sizes in the header.
    fn file(magic: &[u8; 4], version: u16, blocks: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
        let mut out = magic.to_vec();
        out.extend([0xfe, 0xff]);
        out.extend(version.to_be_bytes());
        out.resize(0x40, 0);
        for (i, (name, body)) in blocks.iter().enumerate() {
            let (at, size) = (out.len() as u32, body.len() as u32 + 8);
            out[0x10 + 8 * i..0x18 + 8 * i].copy_from_slice(&words(&[at, size]));
            out.extend(*name);
            out.extend(words(&[size]));
            out.extend(body);
        }
        out
    }

    const REF: u32 = 0x0100_0000;

    #[test]
    fn archive_tables_and_group_data() {
        // Offsets below are from each block's body.
        let mut symbols = words(&[4, 1, 0xc]);
        symbols.extend(b"ONE\0");
        let mut info = vec![0; 0x30];
        let mut put = |part: Option<usize>, list: &[u32]| {
            let at = info.len() as u32;
            info.extend(words(list));
            if let Some(i) = part {
                info[8 * i..8 * i + 8].copy_from_slice(&words(&[REF, at]));
            }
            at
        };
        let param = put(None, &[7, 0x0102_0000]);
        let detail = put(None, &[5, 9, 0x4001_0000]);
        let sound = put(
            None,
            &[
                0,
                0,
                2,
                REF,
                param,
                0x6040_0301,
                REF,
                detail,
                11,
                12,
                0x0100_0000,
            ],
        );
        put(Some(0), &[1, REF, sound]);
        put(Some(1), &[0]);
        put(Some(2), &[0]);
        let position = put(None, &[0, 0]);
        let positions = put(None, &[1, REF, position]);
        let entry = put(None, &[4, 2, u32::MAX, 0, 0, REF, positions]);
        put(Some(3), &[1, REF, entry]);
        let item = put(None, &[0, 1, 4, 0, 2, 0]);
        let items = put(None, &[1, REF, item]);
        // Past both blocks.
        let data_at = 0x400;
        let group = put(
            None,
            &[
                u32::MAX,
                u32::MAX,
                0,
                0,
                data_at as u32,
                5,
                data_at as u32 + 5,
                2,
                REF,
                items,
            ],
        );
        put(Some(4), &[1, REF, group]);
        put(
            Some(5),
            &[0x0001_0002, 0x0003_0004, 0x0005_0006, 0x0007_0000],
        );
        let mut data = file(b"RSAR", 0x0104, &[(b"SYMB", symbols), (b"INFO", info)]);
        assert!(data.len() <= data_at);
        data.resize(data_at, 0);
        data.extend(b"-FILEwv");

        let a = SoundArchive::parse(&data).unwrap();
        let s = &a.sounds[0];
        assert_eq!(
            (a.name(s.name), s.volume, s.user_params, s.pan_mode),
            (Some("ONE"), 0x60, [11, 12], 1)
        );
        assert_eq!(
            s.kind,
            SoundKind::Wave {
                index: 5,
                alloc_track: 9,
                channel_priority: 0x40,
                release_priority_fix: 1
            }
        );
        assert_eq!(a.limits.wave_tracks, 7);
        assert_eq!(a.file_data(0).unwrap(), Some((&b"FILE"[..], &b"wv"[..])));
        assert_eq!(a.file_data(1).unwrap(), None);
        for end in 0..0x100 {
            assert!(SoundArchive::parse(&data[..end]).is_err(), "{end}");
        }
    }

    #[test]
    fn wave_sound_reads_tracks_and_notes() {
        let mut b = words(&[1, REF, 12]); // table at 0, sound at 12
        b.extend(words(&[REF, 36, REF, 68, REF, 108])); // sound
        b.extend(words(&[
            0x3f80_0000,
            0x4000_0000,
            0x007f_0000,
            0,
            0,
            0,
            0,
            0,
        ])); // info at 36
        b.extend(words(&[1, REF, 80, REF, 88, 0, 1, REF, 92, 0])); // tracks at 68
        b.truncate(80);
        b.extend(words(&[REF, 88, 1, REF, 100])); // track at 80, events at 88
        b.extend(words(&[0, 0x3f80_0000, 0])); // event at 100
        let notes_at = b.len() as u32;
        b.extend(words(&[1, REF, notes_at + 12]));
        b.extend(words(&[3, 0x7f7f_7f7f, 0, 0x3c7f_4000, 0x3f80_0000]));
        // The track table and note table sit where the sound says.
        b[12 + 12..12 + 16].copy_from_slice(&words(&[68]));
        b[68..80].copy_from_slice(&words(&[1, REF, 80]));
        b[12 + 20..12 + 24].copy_from_slice(&words(&[notes_at]));
        let data = file(b"RWSD", 0x0103, &[(b"DATA", b)]);
        let w = &wave_sounds(&data).unwrap()[0];
        assert_eq!((w.pitch, w.pan, w.main_send), (1.0, 0x40, 0x7f));
        assert_eq!(
            w.tracks,
            [vec![NoteEvent {
                position: 0.0,
                length: 1.0,
                note: 0
            }]]
        );
        assert_eq!(
            (w.notes[0].wave, w.notes[0].original_key, w.notes[0].volume),
            (3, 0x3c, 0x7f)
        );
    }

    #[test]
    fn bank_splits_by_key_then_velocity() {
        let mut b = words(&[2, 0x0102_0000, 20, 0, 0]); // one split, one empty
        b.extend([2, 59, 127, 0]); // key ranges at 20
        b.extend(words(&[0x0101_0000, 40, 0x0103_0000, 88]));
        b.extend(words(&[1, 0, 0, 0x3c7f_4000, 0x3f80_0000])); // note at 40
        b.resize(88, 0);
        b.extend([100, 101, 0, 0]); // velocities 100..=101
        b.extend(words(&[0x0101_0000, 40, 0, 0]));
        let data = file(b"RBNK", 0x0102, &[(b"DATA", b)]);
        let list = instruments(&data).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].note(59, 0).unwrap().wave, 1);
        assert_eq!(list[0].note(60, 100).unwrap().wave, 1);
        assert_eq!(list[0].note(60, 101), None);
        assert_eq!(list[0].note(60, 99), None);
        assert_eq!(list[1], Region::Empty);
    }

    #[test]
    fn sequence_data_and_labels() {
        let mut commands = words(&[12]);
        commands.extend([0x81, 0xff, 0, 0]);
        let mut labels = words(&[1, 8, 1, 3]);
        labels.extend(b"SE_\0");
        let data = file(b"RSEQ", 0x0100, &[(b"DATA", commands), (b"LABL", labels)]);
        let s = sequence(&data).unwrap();
        assert_eq!(&s.commands[..2], [0x81, 0xff]);
        assert_eq!(s.labels, [("SE_".to_string(), 1)]);
    }

    #[test]
    fn wave_archive_headers() {
        let mut info = vec![2, 1, 1, 0, 0x7d, 0, 0, 0];
        info.extend(words(&[2, 100]));
        let wav = file(b"RWAV", 0x0102, &[(b"INFO", info)]);
        let table = words(&[1, REF, 8, wav.len() as u32]);
        let data = file(b"RWAR", 0x0100, &[(b"TABL", table), (b"DATA", wav.clone())]);
        let w = waves(&data).unwrap();
        assert_eq!(
            (w[0].sample_rate, w[0].looped, w[0].loop_end, w[0].file),
            (32000, true, 100, &wav[..])
        );
        assert!(waves(&data[..data.len() - 1]).is_err());
    }
}
