//! Host-owned accessibility, controls, audio and hint-shop preferences.
use crate::accessibility::HudPalette;

pub const HINTS: [(&str, u16); 3] = [
    ("Jump timing", 1),
    ("Platform timing", 3),
    ("Co-op rescue", 5),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub swap_jump_interact: bool,
    pub music: u8,
    pub effects: u8,
    pub palette: HudPalette,
    pub captions: bool,
    hints: [u8; 3],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            swap_jump_interact: false,
            music: 10,
            effects: 10,
            palette: HudPalette::Standard,
            captions: false,
            hints: [0; 3],
        }
    }
}

impl Settings {
    pub fn valid(self) -> bool {
        self.music <= 10 && self.effects <= 10
    }

    pub fn hint_owned(self, slot: u8, hint: u8) -> bool {
        usize::from(hint) < HINTS.len()
            && self
                .hints
                .get(usize::from(slot))
                .is_some_and(|flags| flags & (1 << hint) != 0)
    }

    pub fn hint_budget(self, slot: u8, medals: u16) -> u16 {
        let spent = (0..HINTS.len() as u8)
            .filter(|&hint| self.hint_owned(slot, hint))
            .map(|hint| HINTS[usize::from(hint)].1)
            .sum();
        medals.saturating_sub(spent)
    }

    pub fn unlock_hint(&mut self, slot: u8, hint: u8, medals: u16) -> Result<(), &'static str> {
        let (_, price) = HINTS.get(usize::from(hint)).ok_or("unknown hint movie")?;
        if usize::from(slot) >= self.hints.len() {
            return Err("unknown hint profile");
        }
        if !self.hint_owned(slot, hint) {
            if self.hint_budget(slot, medals) < *price {
                return Err("more Star Coins are needed");
            }
            self.hints[usize::from(slot)] |= 1 << hint;
        }
        Ok(())
    }

    pub fn copy_hints(&mut self, from: u8, to: u8) {
        if let Some(source) = self.hints.get(usize::from(from)).copied() {
            if let Some(target) = self.hints.get_mut(usize::from(to)) {
                *target = source;
            }
        }
    }

    pub fn erase_hints(&mut self, slot: u8) {
        if let Some(hints) = self.hints.get_mut(usize::from(slot)) {
            *hints = 0;
        }
    }

    pub fn to_bytes(self) -> [u8; 17] {
        let mut data = [0; 17];
        data[..5].copy_from_slice(b"NSET\x01");
        data[5] = u8::from(self.swap_jump_interact);
        data[6] = self.music;
        data[7] = self.effects;
        data[8] = self.palette as u8;
        data[9] = u8::from(self.captions);
        data[10..13].copy_from_slice(&self.hints);
        let checksum = digest(&data[..13]);
        data[13..].copy_from_slice(&checksum.to_le_bytes());
        data
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self, &'static str> {
        if data.len() != 17 || &data[..5] != b"NSET\x01" {
            return Err("unsupported settings image");
        }
        if digest(&data[..13]).to_le_bytes() != data[13..] {
            return Err("settings checksum mismatch");
        }
        let palette = match data[8] {
            0 => HudPalette::Standard,
            1 => HudPalette::HighContrast,
            2 => HudPalette::Colorblind,
            _ => return Err("invalid display palette"),
        };
        if data[5] > 1 || data[9] > 1 || data[10..13].iter().any(|bits| bits & !7 != 0) {
            return Err("invalid settings flags");
        }
        let settings = Self {
            swap_jump_interact: data[5] != 0,
            music: data[6],
            effects: data[7],
            palette,
            captions: data[9] != 0,
            hints: data[10..13].try_into().unwrap(),
        };
        if !settings.valid() {
            return Err("invalid audio volume");
        }
        Ok(settings)
    }
}

fn digest(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811c9dc5u32, |hash, &byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x01000193)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_volume_input_display_and_captions() {
        let settings = Settings {
            swap_jump_interact: true,
            music: 1,
            effects: 2,
            palette: HudPalette::HighContrast,
            captions: true,
            ..Settings::default()
        };
        assert_eq!(Settings::from_bytes(&settings.to_bytes()), Ok(settings));
    }

    #[test]
    fn damaged_settings_are_rejected_by_checksum() {
        let mut data = Settings::default().to_bytes();
        data[6] = 5;
        assert_eq!(
            Settings::from_bytes(&data),
            Err("settings checksum mismatch")
        );
    }

    #[test]
    fn version_and_length_mismatch_are_rejected() {
        let mut data = Settings::default().to_bytes();
        assert!(Settings::from_bytes(&data[..12]).is_err());
        data[4] += 1;
        assert!(Settings::from_bytes(&data).is_err());
    }

    #[test]
    fn even_valid_checksum_cannot_set_an_out_of_range_volume() {
        let data = Settings {
            music: 11,
            ..Settings::default()
        }
        .to_bytes();
        assert_eq!(Settings::from_bytes(&data), Err("invalid audio volume"));
    }

    #[test]
    fn an_owned_hint_is_not_charged_twice() {
        let mut settings = Settings::default();
        settings.unlock_hint(0, 0, 1).unwrap();
        settings.unlock_hint(0, 0, 1).unwrap();
        assert_eq!(settings.hint_budget(0, 1), 0);
        assert!(settings.hint_owned(0, 0));
    }

    #[test]
    fn hint_purchases_are_independent_between_profiles() {
        let mut settings = Settings::default();
        settings.unlock_hint(0, 2, 5).unwrap();
        assert_eq!(settings.hint_budget(1, 5), 5);
        assert!(!settings.hint_owned(1, 2));
        assert!(settings.unlock_hint(0, 0, 5).is_err());
        assert_eq!(Settings::from_bytes(&settings.to_bytes()), Ok(settings));
    }

    #[test]
    fn copy_and_erase_are_scoped_to_the_requested_slot() {
        let mut settings = Settings::default();
        settings.unlock_hint(0, 1, 6).unwrap();
        settings.copy_hints(0, 2);
        settings.erase_hints(0);
        assert!(!settings.hint_owned(0, 1));
        assert!(settings.hint_owned(2, 1));
    }
}
