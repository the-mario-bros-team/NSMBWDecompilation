use std::sync::OnceLock;

/// NW4R SinCosDeg within the supported unsigned 16-bit lookup index range.
pub(crate) fn sin_cos_degrees(degrees: f32) -> Option<(f32, f32)> {
    const SAMPLES: usize = 256;
    static TABLE: OnceLock<[[f32; 4]; SAMPLES]> = OnceLock::new();
    let index = degrees * (SAMPLES as f32 / 360.0);
    let magnitude = index.abs();
    if !(0.0..65_536.0).contains(&magnitude) {
        return None;
    }
    let table = TABLE.get_or_init(|| {
        // Generate the six-decimal sine, cosine and forward differences.
        let step = std::f64::consts::TAU / SAMPLES as f64;
        let rounded = |value: f64| ((value * 1_000_000.0).round() / 1_000_000.0) as f32;
        std::array::from_fn(|index| {
            let (sin, cos) = (index as f64 * step).sin_cos();
            let (next_sin, next_cos) = ((index + 1) as f64 * step).sin_cos();
            [
                rounded(sin),
                rounded(cos),
                rounded(next_sin - sin),
                rounded(next_cos - cos),
            ]
        })
    });
    let whole = magnitude as usize;
    let fraction = magnitude - whole as f32;
    let [sin, cos, dsin, dcos] = table[whole % SAMPLES];
    let sin = fraction.mul_add(dsin, sin);
    Some((
        if index < 0.0 { -sin } else { sin },
        fraction.mul_add(dcos, cos),
    ))
}
