//! Three-component vectors and the two-lane intermediates left by the SDK.
use super::*;

struct Vector {
    xy: Pair,
    z: f64,
}
impl Vector {
    fn read(m: &Mem, src: u32) -> Option<Self> {
        m.ram(src, 12)?;
        Some(Self {
            xy: load(m, src),
            z: single(word(m, src + 8)?),
        })
    }
}
struct Row {
    xy: Pair,
    zw: Pair,
}
impl Row {
    fn read(m: &Mem, src: u32) -> Self {
        Self {
            xy: load(m, src),
            zw: load(m, src + 8),
        }
    }
    fn project(&self, c: &mut Cpu, start: usize) {
        let xy = products(self.xy, c.fpr[0]);
        let total = add_products(self.zw, c.fpr[1], xy);
        c.fpr[start] = self.xy;
        c.fpr[start + 1] = self.zw;
        c.fpr[start + 2] = xy;
        c.fpr[start + 3] = total;
        c.fpr[start + 4] = [add(total[0], total[1]), round(c.fpr[start + 4][1])];
    }
}
fn products(a: Pair, b: Pair) -> Pair {
    std::array::from_fn(|i| product(a[i], b[i]))
}
fn add_products(a: Pair, b: Pair, d: Pair) -> Pair {
    std::array::from_fn(|i| round(fp::fma(a[i], fp::force25(b[i]), d[i])))
}
pub(super) fn transform(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, true)?;
    let src = c.gpr[3];
    let v = Vector::read(m, c.gpr[4])?;
    let out = c.gpr[5];
    m.ram(src, 48)?;
    m.ram(out, 12)?;
    c.fpr[0] = v.xy;
    c.fpr[1] = [v.z, 1.0];
    Row::read(m, src).project(c, 2);
    Row::read(m, src + 16).project(c, 8);
    emit(m, out, c.fpr[6][0]);
    Row::read(m, src + 32).project(c, 2);
    emit(m, out + 4, c.fpr[12][0]);
    emit(m, out + 8, c.fpr[6][0]);
    Some(c.lr & !3)
}
pub(super) fn cross(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, true)?;
    let a = Vector::read(m, c.gpr[3])?;
    let b = Vector::read(m, c.gpr[4])?;
    let out = c.gpr[5];
    m.ram(out, 12)?;
    c.fpr[0] = a.xy;
    c.fpr[1] = b.xy;
    c.fpr[2] = [a.z; 2];
    c.fpr[3] = [b.z; 2];
    c.fpr[4] = products(b.xy, c.fpr[2]);
    c.fpr[6] = [b.xy[1], b.xy[0]];
    c.fpr[7] = products(b.xy, [a.xy[0]; 2]);
    c.fpr[5] = add_products(a.xy, c.fpr[3], c.fpr[4].map(|v| -v));
    c.fpr[8] = add_products(a.xy, c.fpr[6], c.fpr[7].map(|v| -v));
    c.fpr[9] = [c.fpr[5][1]; 2];
    c.fpr[10] = [-c.fpr[5][0], -c.fpr[8][1]];
    emit(m, out, c.fpr[9][0]);
    save(m, out + 4, c.fpr[10]);
    Some(c.lr & !3)
}

struct Refinement {
    half_estimate: f64,
    correction: f64,
    reciprocal: f64,
}
impl Refinement {
    fn new(squared: f64, half: f64, three: f64) -> Self {
        let estimate = fp::rsqrt_estimate(squared);
        let square = product(estimate, estimate);
        let half_estimate = product(estimate, half);
        // The fused subtract propagates the first NaN before the result
        // is negated. Negating the addend first changes its sign bit.
        let term = fp::force25(squared);
        let diff = [square, term, three]
            .into_iter()
            .find(|v| v.is_nan())
            .unwrap_or_else(|| fp::fma(square, term, -three));
        let correction = round(-diff);
        Self {
            half_estimate,
            correction,
            reciprocal: product(correction, half_estimate),
        }
    }
}
fn squared(v: &Vector) -> (Pair, f64) {
    let xy = products(v.xy, v.xy);
    let xz = round(fp::fma(v.z, fp::force25(v.z), xy[0]));
    (xy, add(xz, xy[1]))
}
pub(super) fn normalize(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, true)?;
    let v = Vector::read(m, c.gpr[3])?;
    let out = c.gpr[4];
    m.ram(out, 12)?;
    let half = single(word(m, c.gpr[2].wrapping_sub(0x4f18))?);
    let three = single(word(m, c.gpr[2].wrapping_sub(0x4f14))?);
    let (_, norm) = squared(&v);
    let scale = Refinement::new(norm, half, three);
    c.fpr[0] = [scale.half_estimate; 2];
    c.fpr[1] = [three; 2];
    c.fpr[2] = products(v.xy, [scale.reciprocal; 2]);
    c.fpr[3] = products([v.z, 1.0], [scale.reciprocal; 2]);
    c.fpr[4] = [norm, 1.0];
    c.fpr[5] = [scale.reciprocal; 2];
    c.fpr[6] = [scale.correction; 2];
    save(m, out, c.fpr[2]);
    emit(m, out + 8, c.fpr[3][0]);
    Some(c.lr & !3)
}
pub(super) fn magnitude(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    paired(c, true, false)?;
    let v = Vector::read(m, c.gpr[3])?;
    let half = single(word(m, c.gpr[2].wrapping_sub(0x4f18))?);
    let (xy, norm) = squared(&v);
    c.fpr[0] = xy;
    c.fpr[1] = [norm, round(xy[1])];
    // Subtract the live constant even if the caller supplied infinity.
    c.fpr[2] = [round(half - half); 2];
    c.fpr[4] = [half; 2];
    let cc = fp::compare(norm, c.fpr[2][0]);
    c.cr = (c.cr & 0x0fff_ffff) | (cc << 28);
    c.fpscr = (c.fpscr & !0xf000) | (cc << 12);
    Some(if cc == 2 { c.lr & !3 } else { c.pc + 36 })
}
pub(super) fn length(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let three = single(word(m, c.gpr[2].wrapping_sub(0x4f14))?);
    let norm = c.fpr[1][0];
    let scale = Refinement::new(norm, c.fpr[4][0], three);
    c.fpr[0] = [scale.reciprocal; 2];
    c.fpr[1] = [product(norm, scale.reciprocal); 2];
    c.fpr[2] = [scale.correction; 2];
    c.fpr[3] = [three; 2];
    Some(c.lr & !3)
}
