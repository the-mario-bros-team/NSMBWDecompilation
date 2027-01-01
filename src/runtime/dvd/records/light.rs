//! GXLightObj colors and vectors in XF order. Leave the first three
//! reserved words alone and fall back to the addressed word for short views.
use crate::platform;
#[cfg(feature = "guest-memory")]
use hle_os::direct_sdk::GxLight;

#[cfg(all(test, feature = "guest-memory"))]
mod tests;

#[derive(Clone, Copy)]
pub(in crate::runtime::dvd) struct Light(u32);

impl Light {
    pub(in crate::runtime::dvd) fn at(base: usize) -> Self {
        Self(base as u32)
    }

    unsafe fn word(self, index: usize) -> u32 {
        let a = self.0.wrapping_add(12 + 4 * index as u32) as usize;
        #[cfg(feature = "guest-memory")]
        {
            platform::access_guest_memory(a, false, |m, addr| {
                let Some(light) = GxLight::observe(m, self.0) else {
                    return m.read_u32(addr);
                };
                Ok(match index {
                    0 => light.color,
                    1..=3 => light.spot[index - 1].to_bits(),
                    4..=6 => light.distance[index - 4].to_bits(),
                    7..=9 => light.position[index - 7].to_bits(),
                    _ => light.direction[index - 10].to_bits(),
                })
            })
        }
        #[cfg(not(feature = "guest-memory"))]
        platform::read_u32(a)
    }

    unsafe fn write(self, index: usize, value: u32) {
        let a = self.0.wrapping_add(12 + 4 * index as u32) as usize;
        #[cfg(feature = "guest-memory")]
        platform::access_guest_memory(a, true, |m, addr| {
            m.write_u32(addr, value)?;
            GxLight::observe(m, self.0);
            Ok(())
        });
        #[cfg(not(feature = "guest-memory"))]
        platform::write_u32(a, value);
    }

    unsafe fn vector(self, index: usize, values: [f32; 3]) {
        for (i, value) in values.into_iter().enumerate() {
            self.write(index + i, value.to_bits());
        }
    }

    pub(in crate::runtime::dvd) unsafe fn set_color(self, value: u32) {
        self.write(0, value);
    }

    pub(in crate::runtime::dvd) unsafe fn set_spot(self, values: [f32; 3]) {
        self.vector(1, values);
    }

    pub(in crate::runtime::dvd) unsafe fn set_distance(self, values: [f32; 3]) {
        self.vector(4, values);
    }

    pub(in crate::runtime::dvd) unsafe fn set_position(self, values: [f32; 3]) {
        self.vector(7, values);
    }

    pub(in crate::runtime::dvd) unsafe fn set_direction(self, values: [f32; 3]) {
        self.vector(10, values);
    }

    pub(in crate::runtime::dvd) unsafe fn position(self, axis: usize) -> u32 {
        self.word(7 + axis)
    }

    pub(in crate::runtime::dvd) unsafe fn direction(self) -> [f32; 3] {
        core::array::from_fn(|i| f32::from_bits(self.word(10 + i)))
    }

    pub(in crate::runtime::dvd) unsafe fn xf(self) -> (u32, [f32; 12]) {
        (
            self.word(0),
            core::array::from_fn(|i| f32::from_bits(self.word(1 + i))),
        )
    }
}
