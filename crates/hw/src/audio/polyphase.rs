//! Signed Q15 sample-rate conversion from the caller's DSP coefficient image.

pub(super) const TAPS: usize = 4;
const PHASES: usize = 128;
const BANKS: usize = 3; // AX uses selectors 0, 1 and 2.
const BANK_BYTES: usize = PHASES * TAPS * 2;
const IMAGE_BYTES: usize = 4096;

pub(super) struct Coefficients(Box<[Bank; BANKS]>);
pub(super) struct Bank([[i16; TAPS]; PHASES]);

impl Coefficients {
    pub(super) fn configure(slot: &mut Option<Self>, image: Option<&[u8]>) -> bool {
        *slot = if let Some(image) = image {
            let Some(coefficients) = Self::from_image(image) else {
                return false;
            };
            Some(coefficients)
        } else {
            None
        };
        true
    }

    pub(super) fn from_image(image: &[u8]) -> Option<Self> {
        if image.len() != IMAGE_BYTES {
            return None;
        }
        let (banks, _) = image.as_chunks::<BANK_BYTES>();
        Some(Self(Box::new(std::array::from_fn(|bank| {
            let (rows, _) = banks[bank].as_chunks::<{ TAPS * 2 }>();
            Bank(std::array::from_fn(|phase| {
                std::array::from_fn(|tap| {
                    i16::from_be_bytes([rows[phase][2 * tap], rows[phase][2 * tap + 1]])
                })
            }))
        }))))
    }

    pub(super) fn bank(&self, selector: u16) -> Option<&Bank> {
        self.0.get(usize::from(selector))
    }
}

impl Bank {
    pub(super) fn sample(&self, history: &[i16; TAPS], phase: u32) -> i16 {
        let taps = self.0[(phase >> 9) as usize];
        let sum = history
            .iter()
            .zip(taps)
            .map(|(&sample, tap)| i64::from(sample) * i64::from(tap))
            .sum::<i64>();
        (sum >> 15).clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16
    }
}
