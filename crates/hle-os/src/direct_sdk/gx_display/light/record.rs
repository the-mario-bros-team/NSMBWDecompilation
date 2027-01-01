//! E1 GXLightObj values. The first twelve bytes are reserved. The remaining
//! words are a color followed by four vectors in XF register order.
use super::Mem;
use crate::direct_sdk::ipc::records::observe;

unsafe extern "C" {
    fn ogws_gx_spot(out: *mut f32, mode: i32, cosine: f32, constants: *const f32);
    fn ogws_gx_distance(
        out: *mut f32,
        mode: u32,
        distance: f32,
        brightness: f32,
        zero: f32,
        one: f32,
        half: f32,
    );
}

#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub color: u32,
    pub spot: [f32; 3],
    pub distance: [f32; 3],
    pub position: [f32; 3],
    pub direction: [f32; 3],
}

impl Light {
    /// Read the current XF fields through either RAM mirror.
    ///
    /// # Original
    /// E1 0x801C6430 through 0x801C6880.
    /// # Confidence
    /// The immediate load transfers one color word and twelve floats.
    pub fn observe(m: &Mem, base: u32) -> Option<Self> {
        observe(m, base.wrapping_add(12), |bytes: &[u8; 52]| {
            let words = bytes.as_chunks::<4>().0;
            let vector =
                |start: usize| std::array::from_fn(|i| f32::from_be_bytes(words[start + i]));
            Self {
                color: u32::from_be_bytes(words[0]),
                spot: vector(1),
                distance: vector(4),
                position: vector(7),
                direction: vector(10),
            }
        })
    }

    /// Compute the three spotlight coefficients using E1's cosine result.
    ///
    /// # Original
    /// E1 GXInitLightSpot 0x801C64C0..0x801C65E8.
    /// # Confidence
    /// The caller supplies zero, one, two, four, both flat coefficients,
    /// minus four and minus two from the small data area.
    pub fn spotlight(mode: i32, cosine: f32, constants: [f32; 8]) -> [f32; 3] {
        let mut out = [0.0; 3];
        // SAFETY: the C helper reads eight constants and fills three floats.
        unsafe { ogws_gx_spot(out.as_mut_ptr(), mode, cosine, constants.as_ptr()) };
        out
    }

    /// Compute the constant, linear and quadratic distance terms.
    ///
    /// # Original
    /// E1 GXInitLightDistAttn at 0x801C6610.
    /// # Confidence
    /// Invalid distance or brightness selects the constant falloff.
    pub fn falloff(
        mode: u32,
        distance: f32,
        brightness: f32,
        [zero, one, half]: [f32; 3],
    ) -> [f32; 3] {
        let mut out = [0.0; 3];
        // SAFETY: only scalar arguments and the three writable floats cross the ABI.
        unsafe {
            ogws_gx_distance(
                out.as_mut_ptr(),
                mode,
                distance,
                brightness,
                zero,
                one,
                half,
            )
        };
        out
    }
}
