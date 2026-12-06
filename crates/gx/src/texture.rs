//! Texture formats: tiled GX texels to linear RGBA8, and a cache keyed by
//! address, format and a hash of the bytes, so each texture is decoded and
//! uploaded once while its contents stay the same.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::ops::Range;
use std::sync::Arc;

/// A fast non-cryptographic hasher for the cache's small keys (the default
/// SipHash showed up in profiles).
#[derive(Default, Clone, Copy)]
pub struct FxHasher(u64);

impl FxHasher {
    fn add(&mut self, w: u64) {
        self.0 = (self.0.rotate_left(5) ^ w).wrapping_mul(0x517C_C1B7_2722_0A95);
    }
}

impl Hasher for FxHasher {
    fn write(&mut self, bytes: &[u8]) {
        for c in bytes.chunks(8) {
            let mut b = [0u8; 8];
            b[..c.len()].copy_from_slice(c);
            self.add(u64::from_le_bytes(b));
        }
    }
    fn write_u8(&mut self, i: u8) {
        self.add(u64::from(i));
    }
    fn write_u16(&mut self, i: u16) {
        self.add(u64::from(i));
    }
    fn write_u32(&mut self, i: u32) {
        self.add(u64::from(i));
    }
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

pub type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<FxHasher>>;

pub const I4: u32 = 0x0;
pub const I8: u32 = 0x1;
pub const IA4: u32 = 0x2;
pub const IA8: u32 = 0x3;
pub const RGB565: u32 = 0x4;
pub const RGB5A3: u32 = 0x5;
pub const RGBA8: u32 = 0x6;
pub const C4: u32 = 0x8;
pub const C8: u32 = 0x9;
pub const C14X2: u32 = 0xA;
pub const CMPR: u32 = 0xE;

pub(crate) fn is_direct(fmt: u32) -> bool {
    matches!(fmt, I4 | I8 | IA4 | IA8 | RGB565 | RGB5A3 | RGBA8 | CMPR)
}

/// (block width, block height, bytes per block).
pub fn block(fmt: u32) -> (usize, usize, usize) {
    match fmt {
        I4 | C4 | CMPR => (8, 8, 32),
        I8 | IA4 | C8 => (8, 4, 32),
        RGBA8 => (4, 4, 64),
        _ => (4, 4, 32),
    }
}

/// Bytes one mip level of `w` x `h` occupies in memory.
pub fn level_size(fmt: u32, w: usize, h: usize) -> usize {
    let (bw, bh, bytes) = block(fmt);
    w.div_ceil(bw) * h.div_ceil(bh) * bytes
}

/// Dimensions of an authored chain whose level count has been validated.
pub(crate) fn mip_dimensions(
    [width, height]: [u16; 2],
    levels: u8,
) -> impl Iterator<Item = [usize; 2]> {
    (0..levels).map(move |level| {
        [
            (usize::from(width) >> level).max(1),
            (usize::from(height) >> level).max(1),
        ]
    })
}

/// GXTexFilter enumeration to the minification bits in BP texture MODE0.
pub(crate) fn gx_min_filter(filter: u32) -> Option<u32> {
    [0, 4, 1, 5, 2, 6].get(filter as usize).copied()
}

/// Checks the authored levels of an indexed GX image against one palette.
/// The caller supplies the complete, sized chain.
pub(crate) fn palette_chain_fits(
    format: u32,
    size: [u16; 2],
    level_count: u8,
    mut data: &[u8],
    entries: usize,
) -> bool {
    mip_dimensions(size, level_count).all(|[width, height]| {
        let (level, rest) = data.split_at(level_size(format, width, height));
        data = rest;
        palette_indices_fit(format, width, height, level, entries)
    })
}

pub fn is_paletted(fmt: u32) -> bool {
    matches!(fmt, C4 | C8 | C14X2)
}

/// Palette entries a paletted format can index.
pub fn palette_entries(fmt: u32) -> usize {
    match fmt {
        C4 => 16,
        C8 => 256,
        _ => 16384,
    }
}

/// Checks the declared image pixels against the palette, ignoring texels that
/// only pad the edge blocks. The caller supplies a complete, sized GX level.
pub(crate) fn palette_indices_fit(
    fmt: u32,
    width: usize,
    height: usize,
    data: &[u8],
    entries: usize,
) -> bool {
    let (bw, bh, bytes) = block(fmt);
    let columns = width.div_ceil(bw);
    let mut tiles = data.chunks_exact(bytes);
    for block_y in 0..height.div_ceil(bh) {
        let visible_height = (height - block_y * bh).min(bh);
        for block_x in 0..columns {
            let visible_width = (width - block_x * bw).min(bw);
            let Some(tile) = tiles.next() else {
                return false;
            };
            for y in 0..visible_height {
                for x in 0..visible_width {
                    let i = y * bw + x;
                    let index = match fmt {
                        C4 => usize::from((tile[i / 2] >> if i % 2 == 0 { 4 } else { 0 }) & 0xf),
                        C8 => usize::from(tile[i]),
                        C14X2 => {
                            usize::from(u16::from_be_bytes([tile[2 * i], tile[2 * i + 1]]) & 0x3fff)
                        }
                        _ => return false,
                    };
                    if index >= entries {
                        return false;
                    }
                }
            }
        }
    }
    true
}

fn x5(v: u16) -> u8 {
    let v = (v & 0x1F) as u8;
    (v << 3) | (v >> 2)
}

fn x6(v: u16) -> u8 {
    let v = (v & 0x3F) as u8;
    (v << 2) | (v >> 4)
}

fn x4(v: u16) -> u8 {
    (v & 0xF) as u8 * 17
}

fn x3(v: u16) -> u8 {
    let v = (v & 7) as u8;
    (v << 5) | (v << 2) | (v >> 1)
}

fn rgb565(v: u16) -> [u8; 4] {
    [x5(v >> 11), x6(v >> 5), x5(v), 255]
}

fn rgb5a3(v: u16) -> [u8; 4] {
    if v & 0x8000 != 0 {
        [x5(v >> 10), x5(v >> 5), x5(v), 255]
    } else {
        [x4(v >> 8), x4(v >> 4), x4(v), x3(v >> 12)]
    }
}

fn ia8(v: u16) -> [u8; 4] {
    let (a, i) = ((v >> 8) as u8, v as u8);
    [i, i, i, a]
}

/// One palette entry in TLUT format `tlut_fmt` (0 IA8, 1 RGB565, 2 RGB5A3).
fn palette(tlut: &[u8], tlut_fmt: u32, i: usize) -> [u8; 4] {
    let v = tlut.get(2 * i..2 * i + 2).map_or(0, |b| u16::from_be_bytes([b[0], b[1]]));
    match tlut_fmt {
        0 => ia8(v),
        1 => rgb565(v),
        _ => rgb5a3(v),
    }
}

/// Decodes one level to RGBA8 (`w * h * 4` bytes). Missing input reads as zero.
pub fn decode(fmt: u32, w: usize, h: usize, data: &[u8], tlut: &[u8], tlut_fmt: u32) -> Vec<u8> {
    let mut out = vec![0u8; w * h * 4];
    let (bw, bh, bytes) = block(fmt);
    let bx_count = w.div_ceil(bw);
    let byte = |i: usize| data.get(i).copied().unwrap_or(0);
    let half = |i: usize| u16::from_be_bytes([byte(i), byte(i + 1)]);
    let mut put = |x: usize, y: usize, px: [u8; 4]| {
        if x < w && y < h {
            out[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&px);
        }
    };
    for by in 0..h.div_ceil(bh) {
        for bx in 0..bx_count {
            let base = (by * bx_count + bx) * bytes;
            let (x0, y0) = (bx * bw, by * bh);
            match fmt {
                CMPR => {
                    for sub in 0..4 {
                        let s = base + sub * 8;
                        let (c0, c1) = (half(s), half(s + 2));
                        let (a, b) = (rgb565(c0), rgb565(c1));
                        let mix = |p: u16, q: u16, d: u16| -> [u8; 4] {
                            let m = |i: usize| ((u16::from(a[i]) * p + u16::from(b[i]) * q) / d) as u8;
                            [m(0), m(1), m(2), 255]
                        };
                        let colors = if c0 > c1 { [a, b, mix(2, 1, 3), mix(1, 2, 3)] } else { [a, b, mix(1, 1, 2), [0, 0, 0, 0]] };
                        let (sx, sy) = (x0 + (sub & 1) * 4, y0 + (sub >> 1) * 4);
                        for row in 0..4 {
                            let bits = byte(s + 4 + row);
                            for col in 0..4 {
                                put(sx + col, sy + row, colors[((bits >> (6 - 2 * col)) & 3) as usize]);
                            }
                        }
                    }
                }
                RGBA8 => {
                    for i in 0..16 {
                        let (ar, gb) = (half(base + 2 * i), half(base + 32 + 2 * i));
                        put(x0 + i % 4, y0 + i / 4, [ar as u8, (gb >> 8) as u8, gb as u8, (ar >> 8) as u8]);
                    }
                }
                _ => {
                    for i in 0..bw * bh {
                        let (x, y) = (x0 + i % bw, y0 + i / bw);
                        let px = match fmt {
                            I4 | C4 => {
                                let n = (byte(base + i / 2) >> if i % 2 == 0 { 4 } else { 0 }) & 0xF;
                                if fmt == C4 {
                                    palette(tlut, tlut_fmt, n as usize)
                                } else {
                                    let v = n * 17;
                                    [v, v, v, v]
                                }
                            }
                            I8 => {
                                let v = byte(base + i);
                                [v, v, v, v]
                            }
                            C8 => palette(tlut, tlut_fmt, byte(base + i) as usize),
                            IA4 => {
                                let v = byte(base + i);
                                let (a, l) = ((v >> 4) * 17, (v & 0xF) * 17);
                                [l, l, l, a]
                            }
                            IA8 => ia8(half(base + 2 * i)),
                            RGB565 => rgb565(half(base + 2 * i)),
                            RGB5A3 => rgb5a3(half(base + 2 * i)),
                            C14X2 => palette(tlut, tlut_fmt, (half(base + 2 * i) & 0x3FFF) as usize),
                            _ => [255, 0, 255, 255],
                        };
                        put(x, y, px);
                    }
                }
            }
        }
    }
    out
}

/// Encodes RGBA8 texels (`w * h * 4` bytes, as [`decode`] produces them)
/// into GX texture format `fmt`: the bytes an EFB copy leaves in RAM.
/// Intensity formats take red as the intensity. Paletted and CMPR formats
/// are not copy targets.
pub fn encode(fmt: u32, w: usize, h: usize, rgba: &[u8]) -> Vec<u8> {
    let (bw, bh, bytes) = block(fmt);
    let (bx_count, by_count) = (w.div_ceil(bw), h.div_ceil(bh));
    let mut out = vec![0u8; bx_count * by_count * bytes];
    let px = |x: usize, y: usize| -> [u8; 4] {
        if x < w && y < h {
            let i = (y * w + x) * 4;
            [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
        } else {
            [0; 4]
        }
    };
    let rgb565 = |p: [u8; 4]| (u16::from(p[0] >> 3) << 11) | (u16::from(p[1] >> 2) << 5) | u16::from(p[2] >> 3);
    let rgb5a3 = |p: [u8; 4]| {
        if p[3] >= 0xE0 {
            0x8000 | (u16::from(p[0] >> 3) << 10) | (u16::from(p[1] >> 3) << 5) | u16::from(p[2] >> 3)
        } else {
            (u16::from(p[3] >> 5) << 12) | (u16::from(p[0] >> 4) << 8) | (u16::from(p[1] >> 4) << 4) | u16::from(p[2] >> 4)
        }
    };
    for by in 0..by_count {
        for bx in 0..bx_count {
            let base = (by * bx_count + bx) * bytes;
            let (x0, y0) = (bx * bw, by * bh);
            if fmt == RGBA8 {
                for i in 0..16 {
                    let p = px(x0 + i % 4, y0 + i / 4);
                    out[base + 2 * i] = p[3];
                    out[base + 2 * i + 1] = p[0];
                    out[base + 32 + 2 * i] = p[1];
                    out[base + 32 + 2 * i + 1] = p[2];
                }
                continue;
            }
            for i in 0..bw * bh {
                let p = px(x0 + i % bw, y0 + i / bw);
                match fmt {
                    I4 => out[base + i / 2] |= (p[0] >> 4) << if i % 2 == 0 { 4 } else { 0 },
                    I8 => out[base + i] = p[0],
                    IA4 => out[base + i] = (p[3] & 0xF0) | (p[0] >> 4),
                    IA8 => {
                        out[base + 2 * i] = p[3];
                        out[base + 2 * i + 1] = p[0];
                    }
                    RGB565 => out[base + 2 * i..base + 2 * i + 2].copy_from_slice(&rgb565(p).to_be_bytes()),
                    RGB5A3 => out[base + 2 * i..base + 2 * i + 2].copy_from_slice(&rgb5a3(p).to_be_bytes()),
                    _ => {}
                }
            }
        }
    }
    out
}

/// Where an EFB copy of `w` x `h` texels in format `fmt` lies in RAM, from
/// its address: each row of blocks' offset and length. The rows follow each
/// other unless `stride` (bytes from one row of blocks to the next, BP 0x4D)
/// is wider: the copy then patches part of a wider texture.
pub fn copy_rows(fmt: u32, w: usize, h: usize, stride: usize) -> impl Iterator<Item = (usize, usize)> {
    let (bw, bh, bytes) = block(fmt);
    let row = w.div_ceil(bw) * bytes;
    let step = stride.max(row);
    (0..h.div_ceil(bh)).map(move |r| (r * step, row))
}

/// The RAM bytes an EFB copy covers ([`copy_rows`]), its rows one after
/// another: what its texels encode to. `None` if a row is outside RAM.
pub fn copy_bytes(mem: &dyn guest_mem::Ram, addr: u32, fmt: u32, w: usize, h: usize, stride: usize) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for (at, len) in copy_rows(fmt, w, h, stride) {
        out.extend_from_slice(mem.ram(addr.wrapping_add(at as u32), len)?);
    }
    Some(out)
}

/// The texture format an EFB copy in copy format `fmt` (BP 0x52, after
/// unscrambling) leaves in RAM.
pub fn copy_texture_format(fmt: u32) -> u32 {
    match fmt {
        0 => I4,
        1 | 7..=10 => I8,
        2 => IA4,
        3 | 11 | 12 => IA8,
        4 => RGB565,
        5 => RGB5A3,
        _ => RGBA8,
    }
}

/// 64-bit hash of texture bytes (not cryptographic; collisions only cost a
/// stale texture).
pub fn hash(data: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325 ^ data.len() as u64;
    let mut chunks = data.chunks_exact(8);
    for c in &mut chunks {
        h = (h.rotate_left(5) ^ u64::from_le_bytes(c.try_into().unwrap())).wrapping_mul(0x517C_C1B7_2722_0A95);
    }
    for &b in chunks.remainder() {
        h = (h.rotate_left(5) ^ u64::from(b)).wrapping_mul(0x517C_C1B7_2722_0A95);
    }
    h
}

/// What identifies a texture in memory, apart from its contents.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TexKey {
    /// Physical address of level 0.
    pub addr: u32,
    pub width: u16,
    pub height: u16,
    pub format: u32,
    pub levels: u8,
    /// TMEM offset and format of the palette (paletted formats only).
    pub tlut: u32,
    pub tlut_format: u32,
}

/// A decoded texture for the renderer to upload under `id`.
#[derive(Clone)]
pub struct NewTexture {
    pub id: u32,
    pub width: u32,
    pub height: u32,
    /// RGBA8 levels, largest first (none when replaced).
    pub levels: Vec<Vec<u8>>,
    /// A texture pack's image to upload instead, at its own size
    /// ([`crate::replace`]).
    pub replacement: Option<std::sync::Arc<crate::replace::Image>>,
}

/// A registered base-level texture in the renderer's texture ID space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureBinding {
    pub id: u32,
    pub width: u16,
    pub height: u16,
}

/// A caller-owned upload. Its ID is allocated in the same space as FIFO textures.
pub struct HostTexture {
    binding: TextureBinding,
}

/// Keeps a group of live host texture uploads resident.
#[derive(Clone)]
pub struct HostTextureUse(Arc<Range<u32>>);

impl HostTextureUse {
    pub(crate) fn retain_in(&self, uses: &mut Vec<Self>) {
        if !uses.iter().any(|other| Arc::ptr_eq(&self.0, &other.0)) {
            uses.push(self.clone());
        }
    }
}

impl HostTexture {
    pub fn binding(&self) -> TextureBinding {
        self.binding
    }

    /// Releases the texture after the last output that uses it. Pass the same
    /// GPU that registered the texture.
    pub fn release(self, gpu: &mut crate::Gpu) {
        let id = self.binding.id;
        gpu.textures.release_host_ids(id..id + 1);
    }
}

/// Textures at least this large are hashed in pieces, one per
/// [`guest_mem::CHUNK`] of RAM they cover, each hashed again only when that
/// chunk has been written ([`guest_mem::RamView::chunk_gen`]): a course's
/// tile atlases are megabytes, and a few written bytes (an animated tile
/// copied into one) used to mean hashing all of it again.
pub const CHUNKED: usize = 128 << 10;

/// One piece of a large texture ([`CHUNKED`]): the chunk's write generation
/// when it was hashed, its hash, the generation (frame) it was hashed in, and
/// the last one it was used in.
#[derive(Clone, Copy)]
struct Piece {
    gen: u32,
    digest: u64,
    hashed: u64,
    used: u64,
}

/// EFB copy destinations at least this large have their hash kept
/// ([`Cache::range_hash`]).
const RANGE_MEMO: usize = 16 << 10;

/// A kept [`hash`] of RAM ([`Cache::range_hash`]): the write generations of
/// the chunks it covers when it was taken, and the generation (frame) it was
/// taken in and last used in.
struct RangeMemo {
    gens: Vec<u32>,
    hash: u64,
    hashed: u64,
    used: u64,
}

/// An EFB copy kept on the GPU as texture `id`, standing in for the bytes at
/// its destination while those bytes are unchanged.
struct EfbCopy {
    id: u32,
    width: u16,
    height: u16,
    ram_hash: u64,
}

#[derive(Default)]
pub struct Cache {
    /// (key, content hash) -> (id, generation last used).
    by_content: FastMap<(TexKey, u64), (u32, u64)>,
    /// Keys whose contents were hashed this generation -> (id, palette hash).
    checked: FastMap<TexKey, (u32, u64)>,
    efb_copies: FastMap<u32, EfbCopy>,
    /// Each key's texture as last decided (id, generation), for EFB copies
    /// that patch part of one ([`Cache::patch_targets`]).
    live: FastMap<TexKey, (u32, u64)>,
    /// Changes whenever a lookup's answer could change (new generation, EFB
    /// copy, writeback, TMEM load); callers may memoise results per epoch.
    pub epoch: u64,
    next_id: u32,
    generation: u64,
    pub new: Vec<NewTexture>,
    pub evicted: Vec<u32>,
    pub decoded_bytes: u64,
    /// One reference per live layout; the handle and dependent outputs share it.
    host_textures: Vec<HostTextureUse>,
    /// The texture pack in use: new contents are looked up in it.
    pack: Option<Box<crate::replace::Pack>>,
    /// Ids uploaded from the pack instead of the game's bytes.
    replaced: std::collections::HashSet<u32, BuildHasherDefault<FxHasher>>,
    /// Ids drawn from the game's texture while their pack file is read:
    /// the pack's key, and the texture's size.
    waiting: FastMap<u32, (crate::replace::Key, u16, u16)>,
    /// Pieces of large textures by (RAM offset, length), and the
    /// generation each chunk was first watched in ([`Cache::content_hash`]).
    pieces: FastMap<(usize, usize), Piece>,
    watched: FastMap<usize, u64>,
    /// Hashes of EFB copy destinations by (RAM offset, span, row stride).
    ranges: FastMap<(usize, usize, usize), RangeMemo>,
    /// Bytes hashed for texture lookups since the last take.
    pub hashed_bytes: u64,
}

/// Generations a texture may go unused before the renderer drops it.
const KEEP_GENERATIONS: u64 = 600;

impl Cache {
    pub fn alloc_id(&mut self) -> u32 {
        self.reserve_ids(1).expect("GX texture IDs exhausted").start
    }

    pub(crate) fn reserve_ids(&mut self, count: usize) -> Option<std::ops::Range<u32>> {
        let last = self.next_id.checked_add(u32::try_from(count).ok()?)?;
        if last == crate::NO_TEXTURE {
            return None;
        }
        let first = self.next_id + 1;
        self.next_id = last;
        Some(first..last + 1)
    }

    /// Registers one complete, validated chain of consecutively tiled GX levels.
    pub(crate) fn register_host_levels(
        &mut self,
        size: [u16; 2],
        format: u32,
        level_count: u8,
        data: &[u8],
        palette: (&[u8], u32),
    ) -> Option<HostTexture> {
        let id = self.reserve_ids(1)?.start;
        let binding = self.queue_host_levels(id, size, format, level_count, data, palette);
        Some(HostTexture { binding })
    }

    /// Queues a complete, validated chain under a previously reserved ID.
    pub(crate) fn queue_host_levels(
        &mut self,
        id: u32,
        size: [u16; 2],
        format: u32,
        level_count: u8,
        mut data: &[u8],
        palette: (&[u8], u32),
    ) -> TextureBinding {
        if level_count == 1 {
            return self.queue_host_level(id, size, format, data, palette);
        }
        let [width, height] = size;
        let levels = mip_dimensions(size, level_count)
            .map(|[w, h]| {
                let (level, rest) = data.split_at(level_size(format, w, h));
                data = rest;
                decode(format, w, h, level, palette.0, palette.1)
            })
            .collect();
        self.new.push(NewTexture {
            id,
            width: u32::from(width),
            height: u32::from(height),
            levels,
            replacement: None,
        });
        TextureBinding { id, width, height }
    }

    fn queue_host_level(
        &mut self,
        id: u32,
        [width, height]: [u16; 2],
        format: u32,
        data: &[u8],
        (palette, palette_format): (&[u8], u32),
    ) -> TextureBinding {
        let rgba = decode(
            format,
            usize::from(width),
            usize::from(height),
            data,
            palette,
            palette_format,
        );
        self.new.push(NewTexture {
            id,
            width: u32::from(width),
            height: u32::from(height),
            levels: vec![rgba],
            replacement: None,
        });
        TextureBinding { id, width, height }
    }

    pub(crate) fn release_host_ids(&mut self, ids: std::ops::Range<u32>) {
        self.new.retain(|upload| !ids.contains(&upload.id));
        self.evicted.extend(ids);
    }

    pub(crate) fn track_host_textures(&mut self, ids: Range<u32>) -> HostTextureUse {
        let textures = HostTextureUse(Arc::new(ids));
        self.host_textures.push(textures.clone());
        textures
    }

    pub(crate) fn owns_host_textures(&self, textures: &HostTextureUse) -> bool {
        self.host_textures
            .iter()
            .any(|set| Arc::ptr_eq(&set.0, &textures.0))
    }

    pub(crate) fn finish_host_textures(&mut self, uses: &mut Vec<HostTextureUse>) {
        let retired: Vec<_> = self
            .host_textures
            .extract_if(.., |set| Arc::get_mut(&mut set.0).is_some())
            .collect();
        for set in retired {
            self.release_host_ids(set.0.as_ref().clone());
        }
        // An upload-only field may still be queued when its handle is dropped.
        for set in &self.host_textures {
            if self.new.iter().any(|upload| set.0.contains(&upload.id)) {
                set.retain_in(uses);
            }
        }
    }

    /// Starts a new frame: contents are hashed again on next use, textures
    /// unused for a while are dropped, and the pack's files read since are
    /// uploaded under the ids waiting for them.
    pub fn next_generation(&mut self) {
        self.generation += 1;
        self.epoch += 1;
        self.checked.clear();
        if let Some(pack) = &mut self.pack {
            let loaded = pack.take_loaded();
            if !loaded.is_empty() {
                let (new, replaced) = (&mut self.new, &mut self.replaced);
                self.waiting.retain(|&id, (at, width, height)| match loaded.iter().find(|(k, _)| k == at) {
                    Some((_, Some(image))) => {
                        new.push(NewTexture { id, width: u32::from(*width), height: u32::from(*height), levels: Vec::new(), replacement: Some(image.clone()) });
                        replaced.insert(id);
                        false
                    }
                    Some((_, None)) => false,
                    None => true,
                });
            }
        }
        if self.generation.is_multiple_of(60) {
            let g = self.generation;
            let (evicted, replaced, waiting) = (&mut self.evicted, &mut self.replaced, &mut self.waiting);
            self.by_content.retain(|_, (id, last)| {
                let keep = g - *last < KEEP_GENERATIONS;
                if !keep {
                    evicted.push(*id);
                    replaced.remove(id);
                    waiting.remove(id);
                }
                keep
            });
            self.live.retain(|_, (_, last)| g - *last < 60);
            self.pieces.retain(|_, p| g - p.used < 60);
            self.ranges.retain(|_, r| g - r.used < 60);
        }
    }

    /// Uses `pack` for textures from now on (`None`: the game's own). Every
    /// texture is decoded again on its next use.
    pub fn set_pack(&mut self, pack: Option<crate::replace::Pack>) {
        self.pack = pack.map(Box::new);
        self.evicted.extend(self.by_content.drain().map(|(_, (id, _))| id));
        self.checked.clear();
        self.replaced.clear();
        self.waiting.clear();
        self.epoch += 1;
    }

    /// Whether texture `id` came from the pack.
    pub fn is_replaced(&self, id: u32) -> bool {
        self.replaced.contains(&id)
    }

    /// Records an EFB copy to `addr` that the renderer keeps as texture `id`.
    /// `ram_hash` is [`hash`] of the destination's bytes.
    pub fn add_efb_copy(&mut self, addr: u32, width: u16, height: u16, ram_hash: u64) -> u32 {
        let id = self.alloc_id();
        self.epoch += 1;
        if let Some(old) = self.efb_copies.insert(addr, EfbCopy { id, width, height, ram_hash }) {
            self.evicted.push(old.id);
        }
        self.checked.retain(|k, _| k.addr != addr);
        id
    }

    /// The renderer wrote an EFB copy's texels back to RAM at `addr`: the GPU
    /// copy stays valid for those bytes.
    pub fn note_writeback(&mut self, addr: u32, ram: &[u8]) {
        self.epoch += 1;
        if let Some(c) = self.efb_copies.get_mut(&addr) {
            c.ram_hash = hash(ram);
        }
    }

    /// Chunk `chunk`'s generation, watching it from now on if it was not;
    /// and the generation (frame) it has been watched since.
    fn chunk(&mut self, view: &guest_mem::RamView, chunk: usize) -> (u32, u64) {
        let g = self.generation;
        let watched = *self.watched.entry(chunk).or_insert_with(|| {
            view.watch(chunk);
            g
        });
        (view.chunk_gen(chunk), watched)
    }

    /// [`hash`] of RAM at `addr` (`span` bytes there, or rows of them `stride`
    /// apart: an EFB copy's destination), as `hash_bytes` takes it, and the
    /// number of bytes it hashed. The hash from the last time is used again
    /// if no chunk in the span has been written since (the same rules as
    /// [`Cache::content_hash`]): a copy's destination is hashed when the copy
    /// is made and each frame its texture is drawn, and most copies (the
    /// screen for depth of field, light textures) go to the same RAM every
    /// frame, which nothing else writes. The hash is the plain one: the game
    /// thread compares it with the bytes when the texels come back.
    pub fn range_hash(&mut self, addr: u32, span: usize, stride: usize, view: Option<&guest_mem::RamView>, hash_bytes: impl FnOnce() -> (u64, usize)) -> u64 {
        let base = match view {
            Some(v) if span >= RANGE_MEMO => v.offset(addr, span),
            _ => None,
        };
        let (Some(view), Some(base)) = (view, base) else {
            let (h, n) = hash_bytes();
            self.hashed_bytes += n as u64;
            return h;
        };
        let g = self.generation;
        // The generations first, then the bytes (see `content_hash`).
        let mut watched = 0;
        let gens: Vec<u32> = (base / guest_mem::CHUNK..=(base + span - 1) / guest_mem::CHUNK)
            .map(|c| {
                let (gen, since) = self.chunk(view, c);
                watched = watched.max(since);
                gen
            })
            .collect();
        if let Some(m) = self.ranges.get_mut(&(base, span, stride)) {
            m.used = g;
            if m.hashed > watched && m.gens == gens {
                return m.hash;
            }
        }
        let (h, n) = hash_bytes();
        self.hashed_bytes += n as u64;
        self.ranges.insert((base, span, stride), RangeMemo { gens, hash: h, hashed: g, used: g });
        h
    }

    /// A hash of texture bytes `data`, read from RAM at `addr` through
    /// `view` (if they were): from its pieces' hashes for a large one
    /// ([`CHUNKED`]), hashing again only the pieces written since.
    ///
    /// A chunk watched for the first time in this generation may have been
    /// written as the watch began without its generation moving (see
    /// [`guest_mem::RamView`]); its pieces are hashed once more in a later
    /// generation, after which an unchanged generation means unchanged bytes.
    fn content_hash(&mut self, addr: u32, data: &[u8], view: Option<&guest_mem::RamView>) -> u64 {
        let base = match view {
            Some(v) if data.len() >= CHUNKED => v.offset(addr, data.len()),
            _ => None,
        };
        let (Some(view), Some(base)) = (view, base) else {
            self.hashed_bytes += data.len() as u64;
            return hash(data);
        };
        let g = self.generation;
        let mut h: u64 = 0xCBF2_9CE4_8422_2325 ^ data.len() as u64;
        let mut at = 0;
        while at < data.len() {
            let off = base + at;
            let end = (at + guest_mem::CHUNK - off % guest_mem::CHUNK).min(data.len());
            // The generation first, then the bytes: a write after this read
            // moves it, and the piece is hashed again next time.
            let (gen, watched) = self.chunk(view, off / guest_mem::CHUNK);
            let piece = self.pieces.entry((off, end - at)).or_insert(Piece { gen: gen.wrapping_sub(1), digest: 0, hashed: 0, used: g });
            piece.used = g;
            if piece.gen != gen || piece.hashed <= watched {
                *piece = Piece { gen, digest: hash(&data[at..end]), hashed: g, used: g };
                self.hashed_bytes += (end - at) as u64;
            }
            h = (h.rotate_left(5) ^ piece.digest).wrapping_mul(0x517C_C1B7_2722_0A95);
            at = end;
        }
        h
    }

    /// The texture id for `key`, decoding it from `data` (the bytes of each
    /// level, one after another) when its contents are new. `view`: what
    /// `data` was read through, when it is RAM read from the GX thread.
    pub fn lookup(&mut self, key: TexKey, data: &[u8], tlut: &[u8], view: Option<&guest_mem::RamView>) -> u32 {
        // The FIFO can load new palette bytes into the same TMEM slot mid-field.
        let palette_hash = if is_paletted(key.format) { hash(tlut) } else { 0 };
        if let Some(&(id, checked_palette)) = self.checked.get(&key) {
            if palette_hash == checked_palette {
                return id;
            }
        }
        if let Some(&EfbCopy { id, width, height, ram_hash }) = self.efb_copies.get(&key.addr) {
            let size = level_size(key.format, key.width.into(), key.height.into()).min(data.len());
            if width == key.width && height == key.height && self.range_hash(key.addr, size, 0, view, || (hash(&data[..size]), size)) == ram_hash {
                self.checked.insert(key, (id, palette_hash));
                return id;
            }
            let old = self.efb_copies.remove(&key.addr).unwrap();
            self.evicted.push(old.id);
        }
        let h = self.content_hash(key.addr, data, view) ^ palette_hash.rotate_left(17);
        let generation = self.generation;
        let id = match self.by_content.get_mut(&(key, h)) {
            Some(e) => {
                e.1 = generation;
                e.0
            }
            None => {
                let id = self.alloc_id();
                // A pack's image instead (its key hashed once, here); while
                // its file is read, the game's own.
                let mut pack_key = None;
                let mut replacement = None;
                if let Some(pack) = &mut self.pack {
                    let k = crate::replace::key(key.format, key.width.into(), key.height.into(), data, tlut);
                    match pack.find(&k) {
                        crate::replace::Found::Ready(image) => replacement = Some(image),
                        crate::replace::Found::Loading(at) => {
                            self.waiting.insert(id, (at, key.width, key.height));
                        }
                        crate::replace::Found::None => pack_key = Some(k).filter(|_| pack.dumping()),
                    }
                }
                if replacement.is_some() {
                    self.replaced.insert(id);
                }
                let mut levels = Vec::new();
                let (mut w, mut hgt, mut at) = (usize::from(key.width), usize::from(key.height), 0);
                let decode_levels = if replacement.is_some() { 0 } else { key.levels };
                for _ in 0..decode_levels {
                    let size = level_size(key.format, w, hgt);
                    let src = data.get(at..(at + size).min(data.len())).unwrap_or(&[]);
                    levels.push(decode(key.format, w, hgt, src, tlut, key.tlut_format));
                    self.decoded_bytes += size as u64;
                    at += size;
                    if w == 1 && hgt == 1 {
                        break;
                    }
                    w = (w / 2).max(1);
                    hgt = (hgt / 2).max(1);
                }
                if let (Some(k), Some(pack), Some(rgba)) = (pack_key, &mut self.pack, levels.first()) {
                    pack.dump(&k, key.levels > 1, rgba);
                }
                self.new.push(NewTexture { id, width: key.width.into(), height: key.height.into(), levels, replacement });
                self.by_content.insert((key, h), (id, generation));
                id
            }
        };
        self.checked.insert(key, (id, palette_hash));
        self.live.insert(key, (id, generation));
        id
    }

    /// The textures an EFB copy to `addr` patches (`w` x `h` texels in
    /// format `fmt`, rows `stride` bytes apart): each one used in this
    /// generation or the last whose RAM holds `addr`, in the same format,
    /// one level, `stride` its row of blocks, with the patch inside it.
    /// For each, its id and where the patch goes (texels).
    pub fn patch_targets(&self, addr: u32, fmt: u32, w: u32, h: u32, stride: u32) -> Vec<(u32, u32, u32)> {
        let (bw, bh, bytes) = block(fmt);
        let mut out = Vec::new();
        for (key, &(id, used)) in &self.live {
            if used + 1 < self.generation || key.levels != 1 || key.format != fmt || addr < key.addr {
                continue;
            }
            let (kw, kh) = (usize::from(key.width), usize::from(key.height));
            let per_row = kw.div_ceil(bw);
            let at = (addr - key.addr) as usize;
            if per_row * bytes != stride as usize || at >= level_size(fmt, kw, kh) || at % bytes != 0 {
                continue;
            }
            let block = at / bytes;
            let (x, y) = ((block % per_row * bw) as u32, (block / per_row * bh) as u32);
            if x + w <= u32::from(key.width) && y + h <= u32::from(key.height) {
                out.push((id, x, y));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fifo_palette_reload_changes_only_the_affected_texture() {
        const TEXELS: u32 = 0x1000;
        const RED: u32 = 0x2000;
        const GREEN: u32 = RED + 32;
        const BLUE: u32 = GREEN + 32;
        const SLOT: u32 = 0x100;
        let mut mem = guest_mem::Mem::new(Box::new(guest_mem::NullMmio));
        for (address, entry) in [(RED, 0xFC00), (GREEN, 0x83E0), (BLUE, 0x801F)] {
            mem.write_u16(address, entry).unwrap();
        }
        let feed_bp = |gpu: &mut crate::Gpu, writes: &[(u32, u32)]| {
            let mut bytes = Vec::new();
            for &(register, value) in writes {
                bytes.push(0x61);
                bytes.extend((register << 24 | value).to_be_bytes());
            }
            gpu.feed(&bytes, &mem, &mut Vec::new());
        };
        let load = |gpu: &mut crate::Gpu, address, slot| {
            feed_bp(gpu, &[(0x64, address >> 5), (0x65, slot | (1 << 10))]);
        };
        let mut gpu = crate::Gpu::default();
        let ci4 = (C4 << 20) | (7 << 10) | 7;
        feed_bp(
            &mut gpu,
            &[
                (0x88, ci4),
                (0x89, ci4),
                (0x94, TEXELS >> 5),
                (0x95, TEXELS >> 5),
                (0x98, SLOT | (2 << 10)),
                (0x99, (SLOT + 1) | (2 << 10)),
            ],
        );
        load(&mut gpu, RED, SLOT);
        load(&mut gpu, BLUE, SLOT + 1);
        let (red, _, _) = gpu.texture(0, &mem);
        let (blue, _, _) = gpu.texture(1, &mem);

        // Resolve the same texture register state after the FIFO changes TMEM.
        load(&mut gpu, GREEN, SLOT);
        let (green, _, _) = gpu.texture(0, &mem);
        assert_ne!(
            green, red,
            "a different palette in the same slot requires a new upload"
        );
        let hashed = gpu.textures.hashed_bytes;
        assert_eq!(gpu.texture(1, &mem).0, blue);
        assert_eq!(
            gpu.textures.hashed_bytes, hashed,
            "unaffected texels stay cached"
        );

        load(&mut gpu, RED, SLOT);
        assert_eq!(
            gpu.texture(0, &mem).0,
            red,
            "a prior palette reuses its upload"
        );
        assert_eq!(gpu.texture(1, &mem).0, blue);
        let output = gpu.take_output();
        assert_eq!(output.new_textures.len(), 3);
        for (id, rgba) in [
            (red, [255, 0, 0, 255]),
            (green, [0, 255, 0, 255]),
            (blue, [0, 0, 255, 255]),
        ] {
            let upload = output
                .new_textures
                .iter()
                .find(|upload| upload.id == id)
                .unwrap();
            assert_eq!(upload.levels[0], rgba.repeat(8 * 8));
        }
    }

    #[test]
    fn palette_validation_checks_partial_tiles_in_both_axes() {
        // 9x5 C8: only the top-left texel of the fourth tile is visible.
        let mut tiles = [0xff; 128];
        tiles[..32].fill(1);
        for offset in [32, 40, 48, 56, 96] {
            tiles[offset] = 1;
        }
        tiles[64..72].fill(1);
        assert!(palette_indices_fit(C8, 9, 5, &tiles, 2));
        tiles[96] = 2;
        assert!(!palette_indices_fit(C8, 9, 5, &tiles, 2));
    }

    #[test]
    fn exhaustion_does_not_reserve_the_no_texture_sentinel() {
        let mut cache = Cache {
            next_id: crate::NO_TEXTURE - 3,
            ..Default::default()
        };
        assert_eq!(cache.reserve_ids(3), None);
        assert_eq!(cache.alloc_id(), crate::NO_TEXTURE - 2);
        assert_eq!(
            cache.reserve_ids(1),
            Some(crate::NO_TEXTURE - 1..crate::NO_TEXTURE)
        );
        assert_eq!(cache.reserve_ids(1), None);
        assert_eq!(
            cache.reserve_ids(0),
            Some(crate::NO_TEXTURE..crate::NO_TEXTURE)
        );
    }

    #[test]
    fn i8_and_rgb5a3_tiles() {
        // I8 8x4 blocks: a 16x4 texture is two blocks side by side.
        let data: Vec<u8> = (0..64).collect();
        let px = decode(I8, 16, 4, &data, &[], 0);
        assert_eq!(px[(0 * 16 + 9) * 4], 33); // second block, row 0, column 1
        assert_eq!(px[(3 * 16 + 7) * 4], 31); // first block, last texel

        // RGB5A3: opaque white, then a translucent 3-bit-alpha texel.
        let mut d = vec![0u8; 32];
        d[0..2].copy_from_slice(&0xFFFFu16.to_be_bytes());
        d[2..4].copy_from_slice(&0x4F00u16.to_be_bytes()); // a=4, r=0xF, g=0, b=0
        let px = decode(RGB5A3, 4, 4, &d, &[], 0);
        assert_eq!(&px[0..4], &[255, 255, 255, 255]);
        assert_eq!(&px[4..8], &[255, 0, 0, 0x92]);
    }

    #[test]
    fn rgba8_and_cmpr() {
        let mut d = vec![0u8; 64];
        d[0] = 0x80; // A of texel 0
        d[1] = 0x10; // R
        d[32] = 0x20; // G
        d[33] = 0x30; // B
        assert_eq!(&decode(RGBA8, 4, 4, &d, &[], 0)[0..4], &[0x10, 0x20, 0x30, 0x80]);

        // CMPR, first 4x4 sub-block: c0 = red, c1 = blue (c0 > c1), texel 1 = index 1.
        let mut d = vec![0u8; 32];
        d[0..2].copy_from_slice(&0xF800u16.to_be_bytes());
        d[2..4].copy_from_slice(&0x001Fu16.to_be_bytes());
        d[4] = 0b0001_1011;
        let px = decode(CMPR, 8, 8, &d, &[], 0);
        assert_eq!(&px[0..4], &[255, 0, 0, 255]);
        assert_eq!(&px[4..8], &[0, 0, 255, 255]);
        assert_eq!(&px[8..12], &[170, 0, 85, 255]);
    }

    #[test]
    fn encode_inverts_decode() {
        let rgba: Vec<u8> = (0..16 * 8 * 4).map(|i| (i * 37 % 251) as u8).collect();
        for fmt in [I4, I8, IA4, IA8, RGB565, RGB5A3, RGBA8] {
            let once = decode(fmt, 16, 8, &encode(fmt, 16, 8, &rgba), &[], 0);
            let twice = decode(fmt, 16, 8, &encode(fmt, 16, 8, &once), &[], 0);
            assert_eq!(once, twice, "format {fmt}");
        }
        assert_eq!(&decode(RGBA8, 16, 8, &encode(RGBA8, 16, 8, &rgba), &[], 0), &rgba);
    }

    #[test]
    fn copy_patches_its_texture() {
        // A 1024x512 RGB5A3 atlas (256 blocks of 32 bytes a row) and a 32x32
        // copy into its blocks at (64, 8) texels.
        let mut c = Cache::default();
        let key = TexKey { addr: 0x10_0000, width: 1024, height: 512, format: RGB5A3, levels: 1, tlut: 0, tlut_format: 0 };
        let data = vec![0u8; level_size(RGB5A3, 1024, 512)];
        let id = c.lookup(key, &data, &[], None);
        let stride = 256 * 32;
        let addr = 0x10_0000 + 2 * stride + 16 * 32;
        assert_eq!(c.patch_targets(addr, RGB5A3, 32, 32, stride), vec![(id, 64, 8)]);
        // Another format, or rows the copy does not share, patch nothing.
        assert!(c.patch_targets(addr, RGBA8, 32, 32, stride).is_empty());
        assert!(c.patch_targets(addr, RGB5A3, 32, 32, stride / 2).is_empty());
        // Its rows in RAM: eight rows of 8 blocks, a stride apart.
        let rows: Vec<_> = copy_rows(RGB5A3, 32, 32, stride as usize).collect();
        assert_eq!((rows.len(), rows[1]), (8, (stride as usize, 256)));
        assert_eq!(copy_rows(RGB5A3, 32, 32, 0).nth(1), Some((256, 256)));
    }

    #[test]
    fn large_textures_hash_only_written_chunks() {
        use guest_mem::{Mem, NullMmio, Ram, CHUNK};
        let mut mem = Mem::new(Box::new(NullMmio));
        let view = mem.view();
        // A 1024x512 RGB5A3 texture: 1 MiB, sixteen chunks.
        let key = TexKey { addr: 0x0010_0000, width: 1024, height: 512, format: RGB5A3, levels: 1, tlut: 0, tlut_format: 0 };
        let size = level_size(RGB5A3, 1024, 512);
        let mut c = Cache::default();
        let mut look = |c: &mut Cache| {
            let data = view.ram(0x8010_0000, size).unwrap();
            c.lookup(key, data, &[], Some(&view))
        };
        let id = look(&mut c);
        // Hashed whole twice: when first watched, and once more after.
        c.next_generation();
        assert_eq!(look(&mut c), id);
        let after = c.hashed_bytes;
        c.next_generation();
        assert_eq!(look(&mut c), id);
        assert_eq!(c.hashed_bytes, after, "nothing written, nothing hashed");
        // A store into the fifth chunk: only it is hashed again, and the
        // texture is new.
        mem.write_u16(0x8010_0000 + 4 * CHUNK as u32 + 6, 0x1234).unwrap();
        c.next_generation();
        let new = look(&mut c);
        assert_ne!(new, id);
        assert_eq!(c.hashed_bytes - after, CHUNK as u64);
        // A bulk write (DMA) counts too, also once written after the hand-out.
        let after = c.hashed_bytes;
        mem.ram_mut(0x8010_0000 + 9 * CHUNK as u32, 64).unwrap()[3] = 7;
        mem.settle();
        c.next_generation();
        assert_ne!(look(&mut c), new);
        assert_eq!(c.hashed_bytes - after, CHUNK as u64);
    }

    #[test]
    fn copy_destinations_hash_again_only_once_written() {
        use guest_mem::{Mem, NullMmio, Ram};
        let mut mem = Mem::new(Box::new(NullMmio));
        let view = mem.view();
        let size = 64 << 10;
        let mut c = Cache::default();
        let mut take = |c: &mut Cache| {
            let bytes = view.ram(0x8020_0000, size).unwrap();
            c.range_hash(0x0020_0000, size, 0, Some(&view), || (hash(bytes), bytes.len()))
        };
        let h = take(&mut c);
        assert_eq!(h, hash(view.ram(0x8020_0000, size).unwrap()));
        c.next_generation();
        take(&mut c);
        let before = c.hashed_bytes;
        c.next_generation();
        assert_eq!(take(&mut c), h);
        assert_eq!(c.hashed_bytes, before, "unchanged: kept");
        mem.write_u8(0x8020_0000 + 100, 1).unwrap();
        c.next_generation();
        let new = take(&mut c);
        assert_ne!(new, h);
        assert_eq!(new, hash(view.ram(0x8020_0000, size).unwrap()));
    }

    #[test]
    fn cache_reuses_until_contents_change() {
        let mut c = Cache::default();
        let key = TexKey { addr: 0x100, width: 8, height: 4, format: I8, levels: 1, tlut: 0, tlut_format: 0 };
        let mut data = vec![7u8; 32];
        let a = c.lookup(key, &data, &[], None);
        assert_eq!(c.lookup(key, &data, &[], None), a);
        c.next_generation();
        assert_eq!(c.lookup(key, &data, &[], None), a);
        data[3] = 9;
        c.next_generation();
        assert_ne!(c.lookup(key, &data, &[], None), a);
        assert_eq!(c.new.len(), 2);
    }

    #[test]
    fn pack_replaces_by_contents() {
        use crate::replace::{Image, Pack};
        let mut c = Cache::default();
        let key = TexKey { addr: 0x100, width: 8, height: 4, format: I8, levels: 1, tlut: 0, tlut_format: 0 };
        let (data, other) = (vec![7u8; 32], vec![8u8; 32]);
        let old = c.lookup(key, &data, &[], None);
        let mut pack = Pack::new(None);
        pack.add(crate::replace::key(I8, 8, 4, &data, &[]), std::sync::Arc::new(Image::with_mips(16, 8, vec![1; 16 * 8 * 4])));
        c.set_pack(Some(pack));
        assert_eq!(c.evicted, vec![old]);
        let id = c.lookup(key, &data, &[], None);
        assert!(c.is_replaced(id) && id != old);
        let t = c.new.last().unwrap();
        assert!(t.levels.is_empty());
        assert_eq!(t.replacement.as_ref().map(|r| (r.width, r.levels.len())), Some((16, 5)));
        // Other contents at the same address: the game's own.
        c.next_generation();
        let id = c.lookup(key, &other, &[], None);
        assert!(!c.is_replaced(id) && c.new.last().unwrap().replacement.is_none());
    }

    #[test]
    fn pack_files_arrive_later_under_the_same_id() {
        use crate::replace::Pack;
        let dir = std::env::temp_dir().join(format!("nsmbw-cache-pack-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let data = vec![5u8; 32];
        let name = crate::replace::name(&crate::replace::key(I8, 8, 4, &data, &[]), false);
        let mut enc = png::Encoder::new(std::fs::File::create(dir.join(format!("{name}.png"))).unwrap(), 32, 16);
        enc.set_color(png::ColorType::Rgba);
        enc.write_header().unwrap().write_image_data(&[9; 32 * 16 * 4]).unwrap();
        let mut c = Cache::default();
        let mut pack = Pack::new(None);
        assert_eq!(pack.add_folder(&dir), 1);
        c.set_pack(Some(pack));
        let key = TexKey { addr: 0x100, width: 8, height: 4, format: I8, levels: 1, tlut: 0, tlut_format: 0 };
        // First the game's texture, decoded as always.
        let id = c.lookup(key, &data, &[], None);
        assert!(!c.is_replaced(id) && c.new[0].levels.len() == 1 && c.new[0].replacement.is_none());
        c.new.clear();
        // Then, once read, the pack's image under the same id.
        for _ in 0..500 {
            c.next_generation();
            if !c.new.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(c.new.len(), 1);
        assert_eq!((c.new[0].id, c.new[0].replacement.as_ref().map(|r| r.width)), (id, Some(32)));
        assert!(c.is_replaced(id) && c.lookup(key, &data, &[], None) == id);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
