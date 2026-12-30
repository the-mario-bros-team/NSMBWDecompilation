//! Vertex loader: reads vertices in the format the CP's VCD and VAT
//! registers describe (direct data in the stream, or 8/16-bit indices into
//! arrays in RAM) into floats.

use guest_mem::Ram;
#[cfg(test)]
use guest_mem::Mem;

/// Command-processor state the loader needs.
#[derive(Clone, Default)]
pub struct Cp {
    pub matidx_a: u32,
    pub matidx_b: u32,
    pub vcd_lo: u32,
    pub vcd_hi: u32,
    pub vat_a: [u32; 8],
    pub vat_b: [u32; 8],
    pub vat_c: [u32; 8],
    pub array_base: [u32; 16],
    pub array_stride: [u32; 16],
}

impl Cp {
    pub fn load(&mut self, reg: u8, v: u32) {
        let i = (reg & 7) as usize;
        match reg & 0xF0 {
            0x30 => self.matidx_a = v,
            0x40 => self.matidx_b = v,
            0x50 => self.vcd_lo = v,
            0x60 => self.vcd_hi = v,
            0x70 => self.vat_a[i] = v,
            0x80 => self.vat_b[i] = v,
            0x90 => self.vat_c[i] = v,
            0xA0 => self.array_base[(reg & 0xF) as usize] = v,
            0xB0 => self.array_stride[(reg & 0xF) as usize] = v & 0xFF,
            _ => {}
        }
    }
}

/// A vertex as loaded, before transform.
#[derive(Clone, Copy, Debug, Default)]
pub struct RawVertex {
    pub pnmtx: u8,
    pub texmtx: [u8; 8],
    pub pos: [f32; 3],
    /// Normal, tangent and binormal (NBT); only the normal without NBT.
    pub nbt: [[f32; 3]; 3],
    /// Colours 0 and 1, components 0..1. White when the vertex has none.
    pub color: [[f32; 4]; 2],
    pub tex: [[f32; 2]; 8],
}

/// How one attribute is stored: 0 absent, 1 direct, 2 index8, 3 index16.
fn desc(v: u32, shift: u32) -> u32 {
    (v >> shift) & 3
}

/// Component size for u8, s8, u16, s16, f32.
fn comp_size(fmt: u32) -> usize {
    [1, 1, 2, 2, 4, 0, 0, 0][(fmt & 7) as usize]
}

pub(crate) fn color_size(fmt: u32) -> usize {
    [2, 3, 4, 2, 3, 4, 0, 0][(fmt & 7) as usize]
}

fn index_size(d: u32, direct: usize) -> usize {
    match d {
        1 => direct,
        2 => 1,
        3 => 2,
        _ => 0,
    }
}

/// Format of one numeric attribute: element count, component format, and
/// fixed-point scale.
#[derive(Clone, Copy)]
struct Num {
    count: usize,
    fmt: u32,
    scale: f32,
}

impl Num {
    fn size(&self) -> usize {
        self.count * comp_size(self.fmt)
    }
}

/// The vertex layout for one VAT (kept until the CP registers change).
#[derive(Clone, Copy)]
pub struct Layout {
    pnmtx: bool,
    texmtx: [bool; 8],
    pos: (u32, Num),
    nrm: (u32, Num),
    /// NBT with three separate indices.
    nrm_index3: bool,
    color: [(u32, u32); 2],
    tex: [(u32, Num); 8],
    pub size: usize,
    /// The attributes in stream order, each at a fixed offset in the
    /// vertex ([`Layout::read_into`]); `None` for formats it does not
    /// cover (NBT with three indices), which take the general path.
    plan: Option<Plan>,
    /// The plan as the renderer's vertex stage reads it (vertex pulling).
    pull: Option<crate::pull::Format>,
}

/// Where one attribute goes in a [`RawVertex`].
#[derive(Clone, Copy, Default)]
enum Dst {
    #[default]
    Pnmtx,
    Texmtx(u8),
    Pos,
    Nbt,
    Color(u8),
    Tex(u8),
}

/// One attribute of a vertex format, compiled.
#[derive(Clone, Copy, Default)]
struct Step {
    dst: Dst,
    /// Byte offset in the vertex.
    at: u8,
    /// 1 direct, 2 index8, 3 index16.
    desc: u8,
    array: u8,
    /// Bytes of attribute data (direct or in the array).
    size: u8,
    fmt: u8,
    count: u8,
    scale: f32,
}

/// A vertex format's attributes, at most 1 + 8 + 1 + 1 + 2 + 8.
#[derive(Clone, Copy)]
struct Plan {
    steps: [Step; 21],
    len: u8,
    indexed_mesh: bool,
}

/// The element bit, format and fraction for TEX0 through TEX7.
pub(crate) fn texture_vat_fields([a, b, c]: [u32; 3]) -> [u32; 8] {
    const FIELD: u32 = 0x1ff;
    [
        (a >> 21) & FIELD,
        b & FIELD,
        (b >> 9) & FIELD,
        (b >> 18) & FIELD,
        ((b >> 27) & 0xf) | ((c & 0x1f) << 4),
        (c >> 5) & FIELD,
        (c >> 14) & FIELD,
        (c >> 23) & FIELD,
    ]
}

impl Layout {
    pub fn new(cp: &Cp, vat: usize) -> Self {
        let (lo, hi) = (cp.vcd_lo, cp.vcd_hi);
        let (a, b, c) = (cp.vat_a[vat], cp.vat_b[vat], cp.vat_c[vat]);
        let frac = |f: u32| 1.0 / (1u32 << (f & 31)) as f32;
        let fixed = |fmt: u32, f: u32| if fmt & 7 == 4 { 1.0 } else { frac(f) };
        let pos = Num { count: if a & 1 != 0 { 3 } else { 2 }, fmt: (a >> 1) & 7, scale: fixed((a >> 1) & 7, (a >> 4) & 31) };
        let nbt = (a >> 9) & 1 != 0;
        let nfmt = (a >> 10) & 7;
        let nscale = match comp_size(nfmt) {
            1 => 1.0 / 64.0,
            2 => 1.0 / 16384.0,
            _ => 1.0,
        };
        let nrm = Num { count: if nbt { 9 } else { 3 }, fmt: nfmt, scale: nscale };
        let t = texture_vat_fields([a, b, c]);
        let tex = std::array::from_fn(|i| {
            let field = t[i];
            let fmt = (field >> 1) & 7;
            (
                desc(hi, 2 * i as u32),
                Num { count: 1 + (field & 1) as usize, fmt, scale: fixed(fmt, field >> 4) },
            )
        });
        let mut l = Layout {
            pnmtx: lo & 1 != 0,
            texmtx: std::array::from_fn(|i| (lo >> (1 + i)) & 1 != 0),
            pos: (desc(lo, 9), pos),
            nrm: (desc(lo, 11), nrm),
            nrm_index3: nbt && (a >> 31) != 0,
            color: [(desc(lo, 13), (a >> 14) & 7), (desc(lo, 15), (a >> 18) & 7)],
            tex,
            size: 0,
            plan: None,
            pull: None,
        };
        let mut size = l.pnmtx as usize + l.texmtx.iter().filter(|&&t| t).count();
        size += index_size(l.pos.0, l.pos.1.size());
        size += match (l.nrm.0, l.nrm_index3) {
            (2, true) => 3,
            (3, true) => 6,
            (d, _) => index_size(d, l.nrm.1.size()),
        };
        for (d, f) in l.color {
            size += index_size(d, color_size(f));
        }
        for (d, n) in l.tex {
            size += index_size(d, n.size());
        }
        l.size = size;
        l.plan = l.compile();
        l.pull = l.plan.as_ref().map(|p| l.pull_format(p));
        l
    }

    /// `plan` as a [`crate::pull::Format`].
    fn pull_format(&self, plan: &Plan) -> crate::pull::Format {
        let mut f = [0u32; crate::pull::FORMAT_WORDS];
        f[0] = self.size as u32 | u32::from(plan.len) << 8;
        for (w, s) in f[1..].iter_mut().zip(&plan.steps[..plan.len as usize]) {
            let (dst, idx) = match s.dst {
                Dst::Pnmtx => (0, 0),
                Dst::Texmtx(i) => (1, i),
                Dst::Pos => (2, 0),
                Dst::Nbt => (3, 0),
                Dst::Color(c) => (4, c),
                Dst::Tex(t) => (5, t),
            };
            let scale = if matches!(s.dst, Dst::Pos | Dst::Nbt | Dst::Tex(_)) { s.scale } else { 1.0 };
            *w = crate::pull::step_word((dst, u32::from(idx)), u32::from(s.at), u32::from(s.desc), u32::from(s.array), u32::from(s.fmt), u32::from(s.count), scale);
        }
        f
    }

    /// The format for the renderer's vertex stage, for formats with a plan.
    pub(crate) fn pulled(&self) -> Option<&crate::pull::Format> {
        self.pull.as_ref()
    }

    /// Per array this format indexes, over `n` vertices at `data`: the lowest
    /// and highest index used and the attribute's size in bytes; `None` for
    /// arrays it does not index.
    pub(crate) fn index_ranges(&self, data: &[u8], n: usize) -> [Option<(u32, u32, u32)>; 12] {
        let mut out = [None; 12];
        let Some(plan) = &self.plan else { return out };
        for s in &plan.steps[..plan.len as usize] {
            if s.desc < 2 {
                continue;
            }
            let at = s.at as usize;
            let (mut lo, mut hi) = (u32::MAX, 0);
            for v in data.chunks_exact(self.size.max(1)).take(n) {
                let i = if s.desc == 2 { u32::from(v[at]) } else { u32::from(u16::from_be_bytes([v[at], v[at + 1]])) };
                lo = lo.min(i);
                hi = hi.max(i);
            }
            if lo <= hi {
                out[s.array as usize] = Some((lo, hi, u32::from(s.size)));
            }
        }
        out
    }

    /// The attributes as [`Step`]s, in the order the stream has them.
    fn compile(&self) -> Option<Plan> {
        if self.nrm_index3 && self.nrm.0 >= 2 {
            return None;
        }
        let mut p = Plan {
            steps: [Step::default(); 21],
            len: 0,
            indexed_mesh: false,
        };
        let mut at = 0usize;
        let mut push = |p: &mut Plan, step: Step, bytes: usize| {
            p.steps[p.len as usize] = Step { at: at as u8, ..step };
            p.len += 1;
            at += bytes;
        };
        if self.pnmtx {
            push(&mut p, Step { dst: Dst::Pnmtx, desc: 1, size: 1, ..Step::default() }, 1);
        }
        for (i, &enabled) in self.texmtx.iter().enumerate() {
            if enabled {
                push(&mut p, Step { dst: Dst::Texmtx(i as u8), desc: 1, size: 1, ..Step::default() }, 1);
            }
        }
        let num = |dst: Dst, d: u32, array: usize, n: Num| Step { dst, desc: d as u8, array: array as u8, size: n.size() as u8, fmt: n.fmt as u8, count: n.count as u8, scale: n.scale, at: 0 };
        let (pd, pn) = self.pos;
        if pd != 0 {
            push(&mut p, num(Dst::Pos, pd, 0, pn), index_size(pd, pn.size()));
        }
        let (nd, nn) = self.nrm;
        if nd != 0 {
            push(&mut p, num(Dst::Nbt, nd, 1, nn), index_size(nd, nn.size()));
        }
        for (c, &(d, f)) in self.color.iter().enumerate() {
            if d != 0 {
                let step = Step { dst: Dst::Color(c as u8), desc: d as u8, array: 2 + c as u8, size: color_size(f) as u8, fmt: f as u8, ..Step::default() };
                push(&mut p, step, index_size(d, color_size(f)));
            }
        }
        for (t, &(d, n)) in self.tex.iter().enumerate() {
            if d != 0 {
                push(&mut p, num(Dst::Tex(t as u8), d, 4 + t, n), index_size(d, n.size()));
            }
        }
        // Indexed XYZ, normal, RGBA8 and ST. Four steps leave no room for
        // matrix indices or additional attributes in front of those four.
        let (td, tn) = self.tex[0];
        p.indexed_mesh = p.len == 4
            && pd >= 2
            && pn.count == 3
            && matches!(pn.fmt, 3 | 4)
            && nd >= 2
            && nn.count == 3
            && nn.fmt == 3
            && self.color[0] == (2, 5)
            && td >= 2
            && tn.count == 2
            && matches!(tn.fmt, 2 | 3);
        (at == self.size).then_some(p)
    }

    pub fn has_normal(&self) -> bool {
        self.nrm.0 != 0
    }

    pub fn has_color(&self, i: usize) -> bool {
        self.color[i].0 != 0
    }

    /// The vertices carry a position matrix index.
    pub fn has_pnmtx(&self) -> bool {
        self.pnmtx
    }

    /// The vertices carry a position or texture matrix index.
    pub fn has_matrix_indices(&self) -> bool {
        self.pnmtx || self.texmtx.contains(&true)
    }

    /// Reads one vertex from `data` (exactly `self.size` bytes); indexed
    /// attributes come from `arrays` (made for this layout from `mem`).
    pub fn read<'a>(&self, cp: &Cp, data: &'a [u8], arrays: &Arrays<'a>, mem: &'a dyn Ram, default_pnmtx: u8, default_texmtx: [u8; 8]) -> RawVertex {
        let mut v = Self::template(default_pnmtx, default_texmtx);
        self.read_into(&mut v, cp, data, arrays, mem);
        v
    }

    /// A vertex with no attributes read yet: the default matrices, white.
    pub fn template(default_pnmtx: u8, default_texmtx: [u8; 8]) -> RawVertex {
        RawVertex { pnmtx: default_pnmtx, texmtx: default_texmtx, color: [[1.0; 4]; 2], ..Default::default() }
    }

    /// [`Layout::read`] into `v`, which holds [`Layout::template`]: only the
    /// attributes the vertex has are written. Built on the stack and copied
    /// out, every vertex stalled on reading back its own fresh stores.
    pub fn read_into<'a>(&self, v: &mut RawVertex, cp: &Cp, data: &'a [u8], arrays: &Arrays<'a>, mem: &'a dyn Ram) {
        match &self.plan {
            Some(plan) if data.len() >= self.size => Self::read_planned(plan, v, cp, data, arrays, mem),
            _ => self.read_general(v, cp, data, arrays, mem),
        }
    }

    /// [`Layout::read_into`] by the compiled plan: each attribute at its
    /// fixed offset, with the same conversions as the general path.
    #[inline(always)]
    fn read_planned<'a>(plan: &Plan, v: &mut RawVertex, cp: &Cp, data: &'a [u8], arrays: &Arrays<'a>, mem: &'a dyn Ram) {
        let indexed = |attr: &Step, array: usize, size: usize| {
            let at = attr.at as usize;
            let idx = if attr.desc == 2 {
                u32::from(data[at])
            } else {
                u32::from(u16::from_be_bytes([data[at], data[at + 1]]))
            };
            let off = (idx * cp.array_stride[array]) as usize;
            match arrays.bank[array] {
                Some(bank) => bank.get(off..off + size),
                None => mem.ram(cp.array_base[array].wrapping_add(off as u32), size),
            }
            .unwrap_or(&ZEROS[..size.min(ZEROS.len())])
        };
        if plan.indexed_mesh {
            let [pos, nrm, rgba, tex, ..] = &plan.steps;
            if pos.fmt == 4 {
                comps(indexed(pos, 0, 12), 4, pos.scale, &mut v.pos);
            } else {
                comps(indexed(pos, 0, 6), 3, pos.scale, &mut v.pos);
            }
            comps(indexed(nrm, 1, 6), 3, nrm.scale, &mut v.nbt[0]);
            v.color[0] = color(indexed(rgba, 2, 4), 5);
            if tex.fmt == 3 {
                comps(indexed(tex, 4, 4), 3, tex.scale, &mut v.tex[0]);
            } else {
                comps(indexed(tex, 4, 4), 2, tex.scale, &mut v.tex[0]);
            }
            return;
        }
        for s in &plan.steps[..plan.len as usize] {
            let at = s.at as usize;
            let size = s.size as usize;
            let b: &[u8] = match s.desc {
                1 => &data[at..at + size],
                _ => indexed(s, s.array as usize, size),
            };
            let (fmt, count, scale) = (u32::from(s.fmt), s.count as usize, s.scale);
            match s.dst {
                Dst::Pnmtx => v.pnmtx = b[0] & 0x3F,
                Dst::Texmtx(i) => v.texmtx[i as usize] = b[0] & 0x3F,
                Dst::Pos => comps(b, fmt, scale, &mut v.pos[..count]),
                Dst::Nbt => comps(b, fmt, scale, &mut v.nbt.as_flattened_mut()[..count]),
                Dst::Color(c) => v.color[c as usize] = color(b, fmt),
                Dst::Tex(t) => comps(b, fmt, scale, &mut v.tex[t as usize][..count]),
            }
        }
    }

    /// [`Layout::read_into`] for any format, reading the attributes in turn.
    fn read_general<'a>(&self, v: &mut RawVertex, cp: &Cp, data: &'a [u8], arrays: &Arrays<'a>, mem: &'a dyn Ram) {
        let mut cur = Cursor { data, at: 0 };
        if self.pnmtx {
            v.pnmtx = cur.take(1).first().copied().unwrap_or(0) & 0x3F;
        }
        for i in 0..8 {
            if self.texmtx[i] {
                v.texmtx[i] = cur.take(1).first().copied().unwrap_or(0) & 0x3F;
            }
        }
        // Bytes of attribute `array` under descriptor `d`: inline, or indexed
        // (borrowed, not copied: this runs for every attribute of every vertex).
        let fetch = |d: u32, array: usize, offset: usize, size: usize, cur: &mut Cursor<'a>| -> &'a [u8] {
            match d {
                1 => cur.take(size),
                2 | 3 => {
                    let ib = cur.take(if d == 2 { 1 } else { 2 });
                    let idx = ib.iter().fold(0u32, |a, &b| (a << 8) | u32::from(b));
                    let off = (idx * cp.array_stride[array]) as usize + offset;
                    match arrays.bank[array] {
                        Some(bank) => bank.get(off..off + size),
                        None => mem.ram(cp.array_base[array].wrapping_add(off as u32), size),
                    }
                    .unwrap_or(&ZEROS[..size.min(ZEROS.len())])
                }
                _ => &[],
            }
        };
        let (pd, pn) = self.pos;
        if pd != 0 {
            let b = fetch(pd, 0, 0, pn.size(), &mut cur);
            comps(b, pn.fmt, pn.scale, &mut v.pos[..pn.count]);
        }
        let (nd, nn) = self.nrm;
        if nd != 0 {
            let mut three = [0u8; 36];
            let b: &[u8] = if self.nrm_index3 && nd >= 2 {
                // Each index selects an NBT record. Vector k starts k vectors into it.
                let one = 3 * comp_size(nn.fmt);
                for k in 0..3 {
                    let at = k * one;
                    let part = fetch(nd, 1, at, one, &mut cur);
                    let n = part.len().min(three.len() - at);
                    three[at..at + n].copy_from_slice(&part[..n]);
                }
                &three[..(3 * one).min(three.len())]
            } else {
                fetch(nd, 1, 0, nn.size(), &mut cur)
            };
            comps(b, nn.fmt, nn.scale, &mut v.nbt.as_flattened_mut()[..nn.count]);
        }
        for c in 0..2 {
            let (d, f) = self.color[c];
            if d != 0 {
                let b = fetch(d, 2 + c, 0, color_size(f), &mut cur);
                v.color[c] = color(b, f);
            }
        }
        for t in 0..8 {
            let (d, n) = self.tex[t];
            if d != 0 {
                let b = fetch(d, 4 + t, 0, n.size(), &mut cur);
                comps(b, n.fmt, n.scale, &mut v.tex[t][..n.count]);
            }
        }
    }
}

/// Stands in for array data outside RAM.
static ZEROS: [u8; 64] = [0; 64];

/// For one draw, each indexed attribute array's RAM from its base to the
/// end of the bank it is in (MEM1, MEM2 or the locked cache), looked up once
/// instead of per vertex. An index reaches at most 65535 * 255 bytes past
/// the base, never into another bank, so an attribute is in RAM exactly when
/// it lies inside this slice. Arrays based outside RAM are read per access.
pub struct Arrays<'a> {
    bank: [Option<&'a [u8]>; 12],
}

impl<'a> Arrays<'a> {
    pub fn new(cp: &Cp, layout: &Layout, mem: &'a dyn Ram) -> Self {
        let mut bank = [None; 12];
        let mut used = [false; 12];
        used[0] = layout.pos.0 >= 2;
        used[1] = layout.nrm.0 >= 2;
        for c in 0..2 {
            used[2 + c] = layout.color[c].0 >= 2;
        }
        for t in 0..8 {
            used[4 + t] = layout.tex[t].0 >= 2;
        }
        for (a, slot) in bank.iter_mut().enumerate() {
            if used[a] {
                let base = cp.array_base[a];
                *slot = bank_rest(base).and_then(|n| mem.ram(base, n));
            }
        }
        Self { bank }
    }
}

/// Bytes from `addr` to the end of the RAM bank it would be in, at any of
/// the bank's addresses (`guest_mem` maps MEM1 at 0x0, 0x8 and 0xC
/// prefixes, MEM2 at 0x1, 0x9 and 0xD, the locked cache at 0xE).
fn bank_rest(addr: u32) -> Option<usize> {
    let low = (addr & 0x0FFF_FFFF) as usize;
    let size = match addr >> 28 {
        0x0 | 0x8 | 0xC => guest_mem::MEM1_SIZE,
        0x1 | 0x9 | 0xD => guest_mem::MEM2_SIZE,
        0xE => guest_mem::LOCKED_CACHE_SIZE,
        _ => return None,
    };
    (low < size).then(|| size - low)
}

struct Cursor<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let s = &self.data[self.at.min(self.data.len())..(self.at + n).min(self.data.len())];
        self.at += n;
        s
    }
}

/// `out.len()` components of format `fmt` from `b`, each [`comp`] times
/// `scale` (the same values), with the format chosen once for all of them:
/// this runs for every attribute of every vertex, and a call to `comp` per
/// component was most of the GX decode thread's time on the world map.
#[inline(always)]
pub(crate) fn comps(b: &[u8], fmt: u32, scale: f32, out: &mut [f32]) {
    fn each<const N: usize>(b: &[u8], scale: f32, out: &mut [f32], f: impl Fn([u8; N]) -> f32) {
        for (i, o) in out.iter_mut().enumerate() {
            *o = b.get(i * N..i * N + N).map_or(0.0, |c| f(c.try_into().unwrap())) * scale;
        }
    }
    match fmt {
        0 => each::<1>(b, scale, out, |c| f32::from(c[0])),
        1 => each::<1>(b, scale, out, |c| f32::from(c[0] as i8)),
        2 => each::<2>(b, scale, out, |c| f32::from(u16::from_be_bytes(c))),
        3 => each::<2>(b, scale, out, |c| f32::from(i16::from_be_bytes(c))),
        4 => each::<4>(b, scale, out, |c| f32::from_bits(u32::from_be_bytes(c))),
        _ => out.iter_mut().for_each(|o| *o = 0.0 * scale),
    }
}

/// Component `i` of format `fmt` (u8, s8, u16, s16, f32) as an unscaled float.
#[cfg(test)]
fn comp(b: &[u8], i: usize, fmt: u32) -> f32 {
    let s = comp_size(fmt);
    let Some(c) = b.get(i * s..i * s + s) else { return 0.0 };
    match fmt {
        0 => f32::from(c[0]),
        1 => f32::from(c[0] as i8),
        2 => f32::from(u16::from_be_bytes([c[0], c[1]])),
        3 => f32::from(i16::from_be_bytes([c[0], c[1]])),
        4 => f32::from_bits(u32::from_be_bytes([c[0], c[1], c[2], c[3]])),
        _ => 0.0,
    }
}

/// A colour in format `fmt` (RGB565, RGB888, RGB888x, RGBA4444, RGBA6, RGBA8888).
pub(crate) fn color(b: &[u8], fmt: u32) -> [f32; 4] {
    color_u8(b, fmt).map(|x| x as f32 / 255.0)
}

/// [`color`]'s components as the 8-bit integers they are made from.
fn color_u8(b: &[u8], fmt: u32) -> [u32; 4] {
    let g = |i: usize| u32::from(b.get(i).copied().unwrap_or(0));
    let (r, gg, bb, a) = match fmt {
        0 => {
            let v = g(0) << 8 | g(1);
            (((v >> 11) & 31) * 255 / 31, ((v >> 5) & 63) * 255 / 63, (v & 31) * 255 / 31, 255)
        }
        1 | 2 => (g(0), g(1), g(2), 255),
        3 => {
            let v = g(0) << 8 | g(1);
            (((v >> 12) & 15) * 17, ((v >> 8) & 15) * 17, ((v >> 4) & 15) * 17, (v & 15) * 17)
        }
        4 => {
            let v = g(0) << 16 | g(1) << 8 | g(2);
            let x = |s: u32| ((v >> s) & 63) * 255 / 63;
            (x(18), x(12), x(6), x(0))
        }
        _ => (g(0), g(1), g(2), g(3)),
    };
    [r, gg, bb, a]
}

impl guest_mem::snap::Snapshot for Cp {
    fn snap(&mut self, s: &mut guest_mem::snap::Snap) {
        guest_mem::snap!(s; self.matidx_a, self.matidx_b, self.vcd_lo, self.vcd_hi, self.vat_a, self.vat_b, self.vat_c, self.array_base, self.array_stride);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `comps` gives `comp`'s values times the scale, bit for bit, for every
    /// format, short buffers included.
    #[test]
    fn comps_match_comp() {
        let bytes: Vec<u8> = (0..40u32).map(|i| (i.wrapping_mul(97) ^ 0xA5) as u8).collect();
        for fmt in 0..8 {
            for count in 1..=9 {
                for len in [0, 3, 7, 40] {
                    for scale in [1.0, 1.0 / 64.0, 1.0 / 16384.0, 0.25] {
                        let b = &bytes[..len];
                        let mut out = [7.0f32; 9];
                        comps(b, fmt, scale, &mut out[..count]);
                        for (i, o) in out[..count].iter().enumerate() {
                            assert_eq!(o.to_bits(), (comp(b, i, fmt) * scale).to_bits(), "fmt {fmt} count {count} len {len} i {i}");
                        }
                    }
                }
            }
        }
    }

    /// The compiled plan reads every format exactly as the general path,
    /// bit for bit, with direct, index8 and index16 attributes, arrays in
    /// RAM and outside it.
    #[test]
    fn planned_matches_general() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        for i in 0..0x4000u32 {
            mem.write_u32(0x8000_1000 + 4 * i, i.wrapping_mul(0x9E37_79B9) ^ 0x5A5A_1234).unwrap();
        }
        let mut seed = 0x1234_5678u32;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        let (mut planned, mut checked, mut pulled) = (0, 0, 0);
        for _ in 0..4000 {
            let mut cp = Cp { vcd_lo: rnd() & 0x1_FFFF, vcd_hi: rnd() & 0xFFFF, ..Cp::default() };
            cp.vat_a[0] = rnd();
            cp.vat_b[0] = rnd();
            cp.vat_c[0] = rnd();
            for a in 0..16 {
                // Most arrays in RAM; some at an unmapped base.
                cp.array_base[a] = if rnd() % 8 == 0 { 0x0D00_0000 } else { 0x1000 + (rnd() & 0x3FFF) };
                cp.array_stride[a] = rnd() & 0x3F;
            }
            let l = Layout::new(&cp, 0);
            if l.plan.is_some() {
                planned += 1;
            }
            let arrays = Arrays::new(&cp, &l, &mem);
            let data: Vec<u8> = (0..l.size).map(|_| rnd() as u8).collect();
            let (mut a, mut b) = (Layout::template(3, [1; 8]), Layout::template(3, [1; 8]));
            l.read_into(&mut a, &cp, &data, &arrays, &mem);
            l.read_general(&mut b, &cp, &data, &arrays, &mem);
            assert_eq!(format!("{a:?}"), format!("{b:?}"), "vcd {:x}/{:x} vat {:x} {:x} {:x}", cp.vcd_lo, cp.vcd_hi, cp.vat_a[0], cp.vat_b[0], cp.vat_c[0]);
            // Pulled (the draw's vertex bytes and arrays copied as they
            // are) and read as the renderer reads them, it is the same.
            if let Some(f) = l.pulled() {
                let mut pull = data.clone();
                let mut d = [0u32; crate::pull::DRAW_WORDS];
                for (a, r) in l.index_ranges(&data, 1).iter().enumerate() {
                    let Some((lo, hi, size)) = *r else { continue };
                    let stride = cp.array_stride[a];
                    let (start, end) = (cp.array_base[a].wrapping_add(lo * stride), cp.array_base[a].wrapping_add(hi * stride + size));
                    // Outside RAM the renderer is not given the draw.
                    let Some(bytes) = mem.ram(start, (end - start) as usize) else { continue };
                    if arrays.bank[a].is_none() {
                        continue;
                    }
                    d[crate::pull::DRAW_ARRAYS + a] = (pull.len() as u32).wrapping_sub(lo * stride);
                    d[crate::pull::DRAW_STRIDES + a / 4] |= stride << (8 * (a % 4));
                    pull.extend_from_slice(bytes);
                }
                let all_in_ram = l.index_ranges(&data, 1).iter().enumerate().all(|(a, r)| r.is_none() || (arrays.bank[a].is_some() && { let (lo, hi, size) = r.unwrap(); let st = cp.array_stride[a]; mem.ram(cp.array_base[a].wrapping_add(lo * st), (hi * st + size - lo * st) as usize).is_some() }));
                if all_in_ram {
                    let p = crate::pull::read_pulled(f, &d, &pull, 0, &Layout::template(3, [1; 8]));
                    assert_eq!(format!("{p:?}"), format!("{a:?}"), "pulled: vcd {:x}/{:x} vat {:x} {:x} {:x}", cp.vcd_lo, cp.vcd_hi, cp.vat_a[0], cp.vat_b[0], cp.vat_c[0]);
                    pulled += 1;
                }
            }
            checked += 1;
        }
        assert!(planned > checked / 2, "{planned} of {checked} formats planned");
        assert!(pulled > checked / 4, "{pulled} of {checked} formats pulled");
    }

    #[test]
    fn indexed_mesh_matches_general_for_all_widths_and_missing_arrays() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        for (i, word) in [0x8040_ff01, 0x7fc0_0001, 0xbf80_0000]
            .into_iter()
            .enumerate()
        {
            mem.write_u32(0x8000_1010 + i as u32 * 4, word).unwrap();
        }
        // Three independently sized indices, two position formats and two ST formats.
        for flags in 0..32u32 {
            let widths = [
                2 + (flags & 1),
                2 + (flags >> 1 & 1),
                2,
                2 + (flags >> 2 & 1),
            ];
            let mut cp = Cp {
                vcd_lo: (widths[0] << 9) | (widths[1] << 11) | (widths[2] << 13),
                vcd_hi: widths[3],
                array_stride: [16; 16],
                ..Cp::default()
            };
            let pos = 3 + (flags >> 3 & 1);
            let tex = 2 + (flags >> 4 & 1);
            cp.vat_a[0] = 1
                | (pos << 1)
                | (5 << 4)
                | (3 << 10)
                | (5 << 14)
                | (1 << 21)
                | (tex << 22)
                | (8 << 25);
            let layout = Layout::new(&cp, 0);
            assert!(layout.plan.as_ref().unwrap().indexed_mesh);
            let mut data = Vec::new();
            for width in widths {
                if width == 3 {
                    data.push(0);
                }
                data.push(1);
            }
            assert_eq!(layout.size, data.len());
            for base in [0x8000_1000, 0x817f_fff0, 0x0d00_0000] {
                cp.array_base = [base; 16];
                let arrays = Arrays::new(&cp, &layout, &mem);
                let mut v = Layout::template(5, [3; 8]);
                layout.read_general(&mut v, &cp, &data, &arrays, &mem);
                let got = layout.read(&cp, &data, &arrays, &mem, 5, [3; 8]);
                assert_eq!(got.pos.map(f32::to_bits), v.pos.map(f32::to_bits));
                assert_eq!(got.nbt, v.nbt);
                assert_eq!(got.color, v.color);
                assert_eq!(got.tex, v.tex);
                assert_eq!((got.pnmtx, got.texmtx), (v.pnmtx, v.texmtx));
            }
            cp.vcd_lo |= 1;
            assert!(!Layout::new(&cp, 0).plan.unwrap().indexed_mesh);
        }
    }

    #[test]
    fn three_normal_indices_select_vector_within_each_record() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        // Three nine-byte NBT records with padding. Read N2, B0 and T1.
        mem.write_u8(0x1020, 64).unwrap();
        mem.write_u8(0x1004, 192).unwrap();
        mem.write_u8(0x1018, 32).unwrap();
        for (desc, data) in [(2, &[2, 0, 1][..]), (3, &[0, 2, 0, 0, 0, 1][..])] {
            let mut cp = Cp { vcd_lo: desc << 11, ..Cp::default() };
            cp.vat_a[0] = (1 << 31) | (1 << 10) | (1 << 9);
            cp.array_base[1] = 0x1000;
            cp.array_stride[1] = 16;
            let layout = Layout::new(&cp, 0);
            assert_eq!(layout.size, data.len());
            let arrays = Arrays::new(&cp, &layout, &mem);
            let v = layout.read(&cp, data, &arrays, &mem, 0, [0; 8]);
            assert_eq!(v.nbt, [[1., 0., 0.], [0., -1., 0.], [0., 0., 0.5]]);
        }
    }

    #[test]
    fn direct_and_indexed_attributes() {
        let mut mem = Mem::new(Box::new(guest_mem::NullMmio));
        // Position direct s16 XYZ frac 4; colour0 index8 RGBA8888; tex0 direct f32 ST.
        let mut cp = Cp { vcd_lo: (1 << 9) | (2 << 13), vcd_hi: 1, ..Cp::default() };
        cp.vat_a[2] = 1 | (3 << 1) | (4 << 4) | (5 << 14) | (1 << 21) | (4 << 22);
        cp.array_base[2] = 0x1000;
        cp.array_stride[2] = 4;
        mem.write_u32(0x8000_1008, 0x11223344).unwrap(); // colour index 2
        let l = Layout::new(&cp, 2);
        assert_eq!(l.size, 6 + 1 + 8);
        let arrays = Arrays::new(&cp, &l, &mem);
        let mut d = Vec::new();
        for c in [16i16, -32, 8] {
            d.extend(c.to_be_bytes());
        }
        d.push(2);
        d.extend(0.5f32.to_be_bytes());
        d.extend(2.0f32.to_be_bytes());
        let v = l.read(&cp, &d, &arrays, &mem, 0, [0; 8]);
        assert_eq!(v.pos, [1.0, -2.0, 0.5]);
        assert_eq!(v.color[0], [0x11 as f32 / 255.0, 0x22 as f32 / 255.0, 0x33 as f32 / 255.0, 0x44 as f32 / 255.0]);
        assert_eq!(v.color[1], [1.0; 4]);
        assert_eq!(v.tex[0], [0.5, 2.0]);
    }
}
