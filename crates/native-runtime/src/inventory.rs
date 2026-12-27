//! Typed stock slots and their saved player equipment.

use game_files::save::Powerup;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum StockItem {
    Mushroom,
    Fire,
    Mini,
    Propeller,
    Penguin,
    Ice,
    Star,
}

impl StockItem {
    pub const ALL: [Self; 7] = [
        Self::Mushroom,
        Self::Fire,
        Self::Mini,
        Self::Propeller,
        Self::Penguin,
        Self::Ice,
        Self::Star,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub(crate) fn equipment(self) -> Option<Powerup> {
        Some(match self {
            Self::Mushroom => Powerup::Super,
            Self::Fire => Powerup::Fire,
            Self::Mini => Powerup::Mini,
            Self::Propeller => Powerup::Propeller,
            Self::Penguin => Powerup::Penguin,
            Self::Ice => Powerup::Ice,
            Self::Star => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StockUse {
    Equipped,
    StarReady,
}
