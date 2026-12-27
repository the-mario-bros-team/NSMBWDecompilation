//! The memory image every test starts from, and what is read from it once:
//! where the functions are, which registers each one reads, which bytes are
//! code.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

pub const MEM1: u32 = 0x8000_0000;
pub const MEM2: u32 = 0x9000_0000;
pub const SDA2: u32 = 0x8043_3080;
pub const SDA: u32 = 0x8042_F680;
/// The tested function's entry `r1`.
pub const SP0: u32 = 0x8170_0000;
/// Where random pointers point.
pub const PTR_LO: u32 = 0x80D0_0000;
pub const PTR_HI: u32 = 0x8140_0000;

fn be32(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(b[at..at + 4].try_into().unwrap())
}

#[cfg(test)]
#[test]
fn zero_fill_splits_around_code_and_initialized_data() {
    let base = 0x8036_0000;
    let mut image = Image::program(base + 8, &[0x4e80_0020]);
    image.loaded.push((base + 17, base + 22));
    image.find_zero_fill(&[(base + 1, 32), (u32::MAX - 1, 8)]);
    assert_eq!(
        image.zero_fill,
        vec![
            (base + 4, base + 8),
            (base + 12, base + 16),
            (base + 24, base + 32)
        ]
    );
    image.zero_fill.clear();
    image.snapshot = true;
    image.find_zero_fill(&[(base, 32)]);
    assert!(image.zero_fill.is_empty());
}

pub fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

const FLOATS: [f32; 12] = [0.0, 1.0, -1.0, 0.5, 2.0, 10.0, 100.0, -100.0, 16.0, 0.25, 4096.0, 3.25];

pub fn nice_float(h: u64) -> f32 {
    if h & 3 == 0 {
        ((h >> 8) % 40000) as f32 / 100.0 - 200.0
    } else {
        FLOATS[((h >> 2) % FLOATS.len() as u64) as usize]
    }
}

/// How random words are made: percentages of pointers, zeros, small
/// integers and floats (the rest is noise), or byte flags.
#[derive(Clone, Copy)]
pub struct Profile {
    pointer: u64,
    zero: u64,
    small: u64,
    float: u64,
    flags: bool,
}

pub const PROFILES: [Profile; 5] = [
    Profile { pointer: 55, zero: 15, small: 15, float: 10, flags: false },
    Profile { pointer: 30, zero: 0, small: 0, float: 0, flags: true },
    Profile { pointer: 25, zero: 65, small: 5, float: 0, flags: false },
    Profile { pointer: 25, zero: 20, small: 45, float: 10, flags: false },
    Profile { pointer: 30, zero: 15, small: 10, float: 40, flags: false },
];

pub fn random_word(h: u64, p: Profile) -> u32 {
    let k = h % 100;
    let r = h >> 8;
    let pointer = || PTR_LO + ((r % u64::from(PTR_HI - PTR_LO)) as u32 & !3);
    if k < p.pointer {
        return pointer();
    }
    if p.flags {
        let mut w = [0u8; 4];
        for (i, b) in w.iter_mut().enumerate() {
            let v = (r >> (i * 8)) as u8;
            *b = match v % 10 {
                0..=5 => 0,
                6..=8 => 1,
                _ => 2 + (v >> 4) % 4,
            };
        }
        return u32::from_be_bytes(w);
    }
    let k = k - p.pointer;
    if k < p.zero {
        0
    } else if k < p.zero + p.small {
        match r % 8 {
            0 => (r >> 8) as u32 % 64,
            1 => u32::MAX,
            _ => (r >> 8) as u32 % 4,
        }
    } else if k < p.zero + p.small + p.float {
        nice_float(r).to_bits()
    } else {
        r as u32
    }
}

pub struct Section {
    pub module: u32,
    pub section: u32,
    /// Analysis (placeholder) start, as the Rust bodies name it.
    pub placeholder: u32,
    pub size: u32,
    /// Where it is in this image.
    pub base: u32,
}

pub struct Image {
    pub mem1: Vec<u8>,
    /// Zero when empty.
    pub mem2: Vec<u8>,
    pub snapshot: bool,
    pub rel_sections: Vec<Section>,
    /// Executable ranges `start..end`.
    text: Vec<(u32, u32)>,
    /// Function starts, sorted.
    starts: Vec<u32>,
    /// Parts of the small data areas that no file initialises.
    pub unset_small_data: Vec<(u32, u32)>,
    /// Aligned, file-free parts of the DOL BSS and REL zero-fill tails.
    pub zero_fill: Vec<(u32, u32)>,
    /// What the game's files fill.
    loaded: Vec<(u32, u32)>,
    /// Object addresses in a snapshot, by the vtable they point at.
    pub objects: Vec<(u32, u32)>,
    live: RefCell<HashMap<u32, u32>>,
}

/// `(address, bytes, memory size, executable)`.
type Segment = (u32, Vec<u8>, u32, bool);

fn dol_segments(dol: &[u8]) -> Vec<Segment> {
    (0..18)
        .filter_map(|i| {
            let (off, addr, size) = (be32(dol, i * 4), be32(dol, 0x48 + i * 4), be32(dol, 0x90 + i * 4));
            (size != 0).then(|| (addr, dol[off as usize..(off + size) as usize].to_vec(), size, i < 7))
        })
        .collect()
}

fn elf_segments(elf: &[u8]) -> Vec<Segment> {
    let phoff = be32(elf, 0x1C) as usize;
    let size = u16::from_be_bytes(elf[0x2A..0x2C].try_into().unwrap()) as usize;
    let count = u16::from_be_bytes(elf[0x2C..0x2E].try_into().unwrap()) as usize;
    (0..count)
        .filter_map(|i| {
            let h = phoff + i * size;
            if be32(elf, h) != 1 {
                return None;
            }
            let (off, addr, filesz, memsz, flags) =
                (be32(elf, h + 4), be32(elf, h + 8), be32(elf, h + 16), be32(elf, h + 20), be32(elf, h + 24));
            Some((addr, elf[off as usize..(off + filesz) as usize].to_vec(), memsz, flags & 1 != 0))
        })
        .collect()
}

impl Image {
    /// Fallback writes whole aligned ranges. Reject even a partial overlap
    /// with a loaded section, including executable space without file bytes.
    pub fn free_range(&self, start: u32, end: u32) -> bool {
        start < end
            && start % 4 == 0
            && end % 4 == 0
            && self.free(start)
            && self.free(end - 4)
            && !self
                .loaded
                .iter()
                .chain(&self.text)
                .any(|&(a, b)| start < b && end > a)
    }

    #[cfg(test)]
    pub fn program(pc: u32, words: &[u32]) -> Self {
        // Poison unseeded pointers and loop bounds outside the argument pages.
        let mut mem1 = vec![0x41; guest_mem::MEM1_SIZE];
        let offset = (pc - MEM1) as usize;
        for (i, word) in words.iter().enumerate() {
            let at = offset + i * 4;
            mem1[at..at + 4].copy_from_slice(&word.to_be_bytes());
        }
        let code = (pc, pc + words.len() as u32 * 4);
        Self {
            mem1,
            mem2: Vec::new(),
            snapshot: false,
            rel_sections: Vec::new(),
            text: vec![code],
            starts: vec![pc],
            unset_small_data: Vec::new(),
            zero_fill: Vec::new(),
            loaded: vec![code],
            objects: Vec::new(),
            live: RefCell::default(),
        }
    }

    /// Random memory with the game's files loaded over it, or a RAM dump
    /// (`--dump-ram`: MEM1 then MEM2) with the modules where it linked them.
    pub fn load(dol: &Path, rels: &Path, snapshot: Option<&Path>, bodies: &[u32]) -> Result<Image, String> {
        let read = |p: &Path| std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
        let dol = read(dol)?;
        let segments = dol_segments(&dol);
        let mem1_len = guest_mem::MEM1_SIZE;
        let mut image = Image {
            mem1: Vec::new(),
            mem2: Vec::new(),
            snapshot: snapshot.is_some(),
            rel_sections: Vec::new(),
            text: segments.iter().filter(|s| s.3).map(|s| (s.0, s.0 + s.2)).collect(),
            starts: Vec::new(),
            unset_small_data: Vec::new(),
            zero_fill: Vec::new(),
            loaded: Vec::new(),
            objects: Vec::new(),
            live: RefCell::new(HashMap::new()),
        };
        if let Some(path) = snapshot {
            let mut ram = read(path)?;
            if ram.len() != mem1_len + guest_mem::MEM2_SIZE {
                return Err(format!("{}: not a MEM1 + MEM2 dump", path.display()));
            }
            image.mem2 = ram.split_off(mem1_len);
            image.mem1 = ram;
            image.find_modules()?;
        } else {
            image.mem1 = vec![0; mem1_len];
            for (i, w) in image.mem1.chunks_exact_mut(4).enumerate() {
                w.copy_from_slice(&random_word(splitmix(i as u64), PROFILES[0]).to_be_bytes());
            }
            let mut put = |addr: u32, bytes: &[u8]| {
                let at = (addr - MEM1) as usize;
                image.mem1[at..at + bytes.len()].copy_from_slice(bytes);
            };
            // The stack starts empty, so a slot neither side writes reads alike.
            put(SP0 - 0x1_0000, &[0; 0x1_1000]);
            let mut loaded = Vec::new();
            let mut bss = vec![(be32(&dol, 0xd8), be32(&dol, 0xdc))];
            for (addr, bytes, _, _) in &segments {
                put(*addr, bytes);
                loaded.push((*addr, *addr + bytes.len() as u32));
            }
            for (module, name) in ["d_profileNP", "d_basesNP", "d_enemiesNP", "d_en_bossNP"].iter().enumerate() {
                let elf = read(&rels.join(format!("{name}.elf")))?;
                for (addr, bytes, memsz, exec) in elf_segments(&elf) {
                    put(addr, &bytes);
                    loaded.push((addr, addr + bytes.len() as u32));
                    let size = bytes.len() as u32;
                    if !exec && size < memsz {
                        bss.push((addr + size, memsz - size));
                    }
                    if exec {
                        image.text.push((addr, addr + memsz));
                    }
                }
                for &(start, size, id, section) in nsmbw::platform::REL_SECTIONS {
                    if id == module as u32 + 1 {
                        image.rel_sections.push(Section { module: id, section, placeholder: start, size, base: start });
                    }
                }
            }
            image.loaded = loaded;
            image.find_zero_fill(&bss);
        }
        image.find_starts(bodies);
        image.find_unset_small_data(&segments);
        if image.snapshot {
            image.find_objects();
        }
        Ok(image)
    }

    /// Walks the module list OSLink keeps at `0x800030C8`.
    fn find_modules(&mut self) -> Result<(), String> {
        let mut module = self.word(0x8000_30C8).unwrap_or(0);
        while module != 0 && self.rel_sections.len() < 64 {
            let id = self.word(module).ok_or("bad module list")?;
            let count = self.word(module + 12).ok_or("bad module list")?;
            let table = self.word(module + 16).ok_or("bad module list")?;
            for &(start, size, rel_id, section) in nsmbw::platform::REL_SECTIONS {
                if rel_id == id && section < count {
                    let entry = self.word(table + section * 8).ok_or("bad section table")?;
                    let base = entry & !1;
                    if base != 0 {
                        self.rel_sections.push(Section { module: id, section, placeholder: start, size, base });
                        if entry & 1 != 0 {
                            self.text.push((base, base + size));
                        }
                    }
                }
            }
            module = self.word(module + 4).ok_or("bad module list")?;
        }
        if self.rel_sections.is_empty() {
            return Err("the dump has no linked REL modules".into());
        }
        Ok(())
    }

    pub fn word(&self, addr: u32) -> Option<u32> {
        let (ram, at) = match addr {
            MEM1..=0x817F_FFFC => (&self.mem1, addr - MEM1),
            MEM2..=0x93FF_FFFC => (&self.mem2, addr - MEM2),
            _ => return None,
        };
        ram.get(at as usize..at as usize + 4).map(|b| be32(b, 0))
    }

    /// Whether steering may write the word at `addr`. Not one the files fill:
    /// a Rust body has the game's constants as literals. Nothing in a
    /// snapshot, which is there to be real.
    pub fn free(&self, addr: u32) -> bool {
        let word = addr & !3;
        !self.snapshot && self.word(word).is_some() && !self.loaded.iter().any(|&(a, b)| word + 4 > a && word < b)
    }

    pub fn is_code(&self, addr: u32) -> bool {
        addr % 4 == 0 && self.text.iter().any(|&(a, b)| addr >= a && addr < b)
    }

    /// Placeholder address (as the adapter tables list it) to image address.
    pub fn real(&self, addr: u32) -> Option<u32> {
        if addr < 0x8050_0000 || addr >= 0x80C8_0000 {
            return Some(addr);
        }
        self.rel_sections
            .iter()
            .find(|s| addr >= s.placeholder && addr - s.placeholder < s.size)
            .map(|s| s.base + (addr - s.placeholder))
    }

    /// The reverse of [`Image::real`], for messages.
    pub fn placeholder(&self, addr: u32) -> u32 {
        self.rel_sections
            .iter()
            .find(|s| addr >= s.base && addr - s.base < s.size)
            .map_or(addr, |s| s.placeholder + (addr - s.base))
    }

    fn find_starts(&mut self, bodies: &[u32]) {
        let mut starts: Vec<u32> = bodies.iter().filter_map(|&a| self.real(a)).collect();
        for &(a, b) in &self.text {
            starts.push(a);
            for at in (a..b).step_by(4) {
                let Some(w) = self.word(at) else { continue };
                if w >> 26 == 18 && w & 3 == 1 {
                    let d = ((w & 0x03FF_FFFC) << 6) as i32 >> 6;
                    starts.push(at.wrapping_add(d as u32));
                }
            }
        }
        starts.sort_unstable();
        starts.dedup();
        starts.retain(|&a| self.is_code(a));
        self.starts = starts;
    }

    /// The start of the function holding `addr`.
    pub fn function_of(&self, addr: u32) -> Option<u32> {
        if !self.is_code(addr) {
            return None;
        }
        let i = self.starts.partition_point(|&s| s <= addr);
        i.checked_sub(1).map(|i| self.starts[i])
    }

    pub fn function_end(&self, start: u32) -> u32 {
        let next = self.starts.get(self.starts.partition_point(|&s| s <= start)).copied().unwrap_or(u32::MAX);
        let text = self.text.iter().find(|&&(a, b)| start >= a && start < b).map_or(start + 4, |t| t.1);
        next.min(text)
    }

    fn find_zero_fill(&mut self, regions: &[(u32, u32)]) {
        // The DOL's BSS envelope can include initialized .sdata and .sdata2.
        // Split around them rather than zeroing the whole envelope.
        let mut covered: Vec<_> = self.loaded.iter().chain(&self.text).copied().collect();
        covered.sort_unstable();
        for &(base, size) in regions {
            let Some(end) = base.checked_add(size) else {
                continue;
            };
            let mut at = base;
            for (lo, hi) in covered.iter().copied().chain([(end, end)]) {
                if at >= end {
                    break;
                }
                let Some(start) = at.checked_next_multiple_of(4) else {
                    break;
                };
                let stop = lo.min(end) & !3;
                if self.free_range(start, stop) {
                    self.zero_fill.push((start, stop));
                }
                at = at.max(hi);
            }
        }
    }

    fn find_unset_small_data(&mut self, segments: &[Segment]) {
        for (lo, hi) in [(SDA - 0x8000, SDA + 0x8000), (SDA2 - 0x8000, SDA2 + 0x8000)] {
            let mut at = lo;
            let mut covered: Vec<(u32, u32)> = segments.iter().map(|s| (s.0, s.0 + s.2)).collect();
            covered.sort_unstable();
            // Only the zero-initialised area (.bss/.sbss): random otherwise.
            for (a, b) in covered.into_iter().chain([(hi, hi)]) {
                if a > at {
                    let (from, to) = (at.max(0x8035_1680), a.min(hi).min(0x8043_FC40));
                    if from < to && !self.unset_small_data.iter().any(|&(x, y)| from < y && x < to) {
                        self.unset_small_data.push((from, to));
                    }
                }
                at = at.max(b);
            }
        }
    }

    /// Heap words that point at vtables in loaded data: `(vtable, object)`.
    fn find_objects(&mut self) {
        let data: Vec<(u32, u32)> = self
            .rel_sections
            .iter()
            .filter(|s| s.section >= 4)
            .map(|s| (s.base, s.base + s.size))
            .chain([(0x802E_DCC0, 0x8035_1680)])
            .collect();
        let vtable = |w: u32| w % 4 == 0 && data.iter().any(|&(a, b)| w >= a && w < b);
        let mut objects = Vec::new();
        for (base, ram, from) in [(MEM1, &self.mem1, 0x80_0000usize), (MEM2, &self.mem2, 0)] {
            for at in (from..ram.len()).step_by(4) {
                let w = be32(ram, at);
                if vtable(w) && at >= 0x60 {
                    let addr = base + at as u32;
                    // Actors keep their vtable at +0x60, others at +0.
                    objects.push((w, addr - 0x60));
                    objects.push((w, addr));
                }
            }
        }
        objects.sort_unstable();
        self.objects = objects;
    }

    /// The registers the function at `addr` may read before writing them:
    /// bits 3..=10 are r3..r10, bits 17..=24 are f1..f8. `None` if `addr`
    /// is not code.
    pub fn live_in(&self, addr: u32) -> Option<u32> {
        if !self.is_code(addr) {
            return None;
        }
        Some(self.live(addr, 0))
    }

    fn live(&self, entry: u32, depth: u32) -> u32 {
        if let Some(&m) = self.live.borrow().get(&entry) {
            return m;
        }
        // The save/restore helpers and anything too deep: nothing.
        if depth > 12 || (0x802D_CA00..0x802D_CE00).contains(&entry) {
            return 0;
        }
        self.live.borrow_mut().insert(entry, 0);
        let start = self.function_of(entry).unwrap_or(entry);
        let end = self.function_end(start);
        const VOLATILE: u64 = 0x1FF9 | (0x3FFF << 32); // r0, r3..r12, f0..f13
        let mut result = 0u64;
        // Registers surely written on every path to each instruction.
        let mut written: HashMap<u32, u64> = HashMap::new();
        let mut work = vec![(entry, 0u64)];
        while let Some((at, mut have)) = work.pop() {
            if let Some(&old) = written.get(&at) {
                if old & have == old {
                    continue;
                }
                have &= old;
            }
            written.insert(at, have);
            let Some(w) = self.word(at) else { continue };
            let op = w >> 26;
            if op == 16 || op == 18 {
                let d = if op == 18 {
                    ((w & 0x03FF_FFFC) << 6) as i32 >> 6
                } else {
                    i32::from((w & 0xFFFC) as i16)
                };
                let target = if w & 2 != 0 { d as u32 } else { at.wrapping_add(d as u32) };
                let conditional = op == 16 && (w >> 21) & 20 != 20;
                if w & 1 != 0 {
                    result |= u64::from(self.live(target, depth + 1)) & !have;
                    work.push((at + 4, have | VOLATILE));
                } else {
                    if target >= start && target < end {
                        work.push((target, have));
                    } else {
                        result |= u64::from(self.live(target, depth + 1)) & !have;
                    }
                    if conditional {
                        work.push((at + 4, have));
                    }
                }
                continue;
            }
            if op == 19 && matches!((w >> 1) & 0x3FF, 16 | 528) {
                let ctr = (w >> 1) & 0x3FF == 528;
                if w & 1 != 0 {
                    result |= (1 << 3) & !have; // an indirect call: at least `this`
                    work.push((at + 4, have | VOLATILE));
                } else {
                    if ctr {
                        // A jump table: any later instruction.
                        for next in (at + 4..end).step_by(4) {
                            work.push((next, have));
                        }
                    }
                    if (w >> 21) & 20 != 20 {
                        work.push((at + 4, have));
                    }
                }
                continue;
            }
            let (uses, defs) = registers(w);
            result |= uses & !have;
            if at + 4 < end {
                work.push((at + 4, have | defs));
            }
        }
        let mask = (result as u32 & 0x7F8) | (((result >> 33) as u32 & 0xFF) << 17);
        self.live.borrow_mut().insert(entry, mask);
        mask
    }
}

/// The registers an instruction reads and writes: bit `n` is `rn`, bit
/// `32 + n` is `fn`.
fn registers(w: u32) -> (u64, u64) {
    let op = w >> 26;
    let (d, a, b, c) = ((w >> 21) & 31, (w >> 16) & 31, (w >> 11) & 31, (w >> 6) & 31);
    let r = |n: u32| 1u64 << n;
    let f = |n: u32| 1u64 << (32 + n);
    let ra0 = if a == 0 { 0 } else { r(a) };
    match op {
        7 | 8 | 12 | 13 => (r(a), r(d)),
        14 | 15 => (ra0, r(d)),
        10 | 11 => (r(a), 0),
        20 => (r(d) | r(a), r(a)),
        21 | 24..=29 => (r(d), r(a)),
        23 => (r(d) | r(b), r(a)),
        32 | 34 | 40 | 42 => (ra0, r(d)),
        33 | 35 | 41 | 43 => (r(a), r(d) | r(a)),
        36 | 38 | 44 => (r(d) | ra0, 0),
        37 | 39 | 45 => (r(d) | r(a), r(a)),
        46 => (ra0, !0u64 << d & 0xFFFF_FFFF),
        47 => (ra0, 0),
        48 | 50 => (ra0, f(d)),
        49 | 51 => (r(a), f(d) | r(a)),
        52 | 54 => (ra0 | f(d), 0),
        53 | 55 => (r(a) | f(d), r(a)),
        56 => (ra0, f(d)),
        57 => (r(a), f(d) | r(a)),
        60 => (ra0 | f(d), 0),
        61 => (r(a) | f(d), r(a)),
        4 => match (w >> 1) & 0x3F {
            // psq_lx / psq_stx and their update forms
            6 | 38 => (ra0 | r(b), f(d)),
            7 | 39 => (ra0 | r(b) | f(d), 0),
            // ps_sum0 d,a,c,b: d.ps0 = a.ps0 + b.ps1 and d.ps1 = c.ps1, so c's
            // first slot (the value a call passes and the checker compares)
            // is not read.
            10 => (f(a) | f(b), f(d)),
            11..=15 | 23..=31 => (f(a) | f(b) | f(c), f(d)),
            18..=21 => (f(a) | f(b), f(d)),
            _ => match (w >> 1) & 0x3FF {
                1014 => (ra0 | r(b), 0),
                0 | 32 | 64 | 96 => (f(a) | f(b), 0),
                528 | 560 | 592 | 624 => (f(a) | f(b), f(d)),
                _ => (f(b), f(d)),
            },
        },
        59 => match (w >> 1) & 0x1F {
            24 | 26 => (f(b), f(d)),
            25 => (f(a) | f(c), f(d)),
            18 | 20 | 21 => (f(a) | f(b), f(d)),
            _ => (f(a) | f(b) | f(c), f(d)),
        },
        63 => match (w >> 1) & 0x3FF {
            0 | 32 => (f(a) | f(b), 0),
            12 | 14 | 15 | 40 | 72 | 136 | 264 => (f(b), f(d)),
            583 => (0, f(d)),
            711 => (f(b), 0),
            38 | 70 | 134 | 64 => (0, 0),
            _ => match (w >> 1) & 0x1F {
                26 => (f(b), f(d)),
                25 => (f(a) | f(c), f(d)),
                18 | 20 | 21 => (f(a) | f(b), f(d)),
                _ => (f(a) | f(b) | f(c), f(d)),
            },
        },
        31 => match (w >> 1) & 0x3FF {
            0 | 4 | 32 => (r(a) | r(b), 0),
            19 | 83 | 339 | 371 | 595 | 659 => (0, r(d)),
            144 | 146 | 210 | 467 => (r(d), 0),
            20 | 23 | 87 | 279 | 343 | 534 | 790 | 310 => (ra0 | r(b), r(d)),
            55 | 119 | 311 | 375 => (r(a) | r(b), r(d) | r(a)),
            151 | 215 | 407 | 662 | 918 | 150 | 438 => (r(d) | ra0 | r(b), 0),
            183 | 247 | 439 => (r(d) | r(a) | r(b), r(a)),
            535 | 599 => (ra0 | r(b), f(d)),
            567 | 631 => (r(a) | r(b), f(d) | r(a)),
            663 | 727 | 983 => (f(d) | ra0 | r(b), 0),
            695 | 759 => (f(d) | r(a) | r(b), r(a)),
            24 | 28 | 60 | 124 | 284 | 316 | 412 | 444 | 476 | 536 | 792 => (r(d) | r(b), r(a)),
            26 | 824 | 922 | 954 => (r(d), r(a)),
            54 | 86 | 246 | 278 | 470 | 758 | 854 | 982 | 1014 => (ra0 | r(b), 0),
            597 => (ra0, !0u64 << d & 0xFFFF_FFFF),
            x => match x & 0x1FF {
                104 | 200 | 202 | 232 | 234 => (r(a), r(d)),
                8 | 10 | 11 | 40 | 75 | 136 | 138 | 235 | 266 | 459 | 491 => (r(a) | r(b), r(d)),
                _ => (0, 0),
            },
        },
        _ => (0, 0),
    }
}
