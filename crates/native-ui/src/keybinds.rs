//! Conflict checks for a shared keyboard or separately addressed controllers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Left,
    Right,
    Jump,
    Interact,
    Pause,
}

impl Control {
    const ALL: [Self; 5] = [
        Self::Left,
        Self::Right,
        Self::Jump,
        Self::Interact,
        Self::Pause,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Jump => "Jump",
            Self::Interact => "Interact",
            Self::Pause => "Pause",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Keyboard,
    Controller(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    pub device: Device,
    pub code: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindError {
    InvalidSeat,
    InvalidInput,
    Conflict { seat: u8, control: Control },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Keybinds([[Option<Binding>; 5]; 4]);

impl Keybinds {
    pub fn get(&self, seat: u8, control: Control) -> Option<Binding> {
        self.0
            .get(usize::from(seat))
            .and_then(|row| row[control as usize])
    }
    pub fn assign(
        &mut self,
        seat: u8,
        control: Control,
        binding: Option<Binding>,
    ) -> Result<(), BindError> {
        if usize::from(seat) >= self.0.len() {
            return Err(BindError::InvalidSeat);
        }
        if let Some(binding) = binding {
            if binding.code == 0 || matches!(binding.device, Device::Controller(id) if id >= 4) {
                return Err(BindError::InvalidInput);
            }
            for (other_seat, row) in (0..4_u8).zip(&self.0) {
                for (other_control, current) in Control::ALL.into_iter().zip(row) {
                    if *current == Some(binding) && (other_seat, other_control) != (seat, control) {
                        return Err(BindError::Conflict {
                            seat: other_seat,
                            control: other_control,
                        });
                    }
                }
            }
        }
        self.0[usize::from(seat)][control as usize] = binding;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(code: u16) -> Option<Binding> {
        Some(Binding {
            device: Device::Keyboard,
            code,
        })
    }

    #[test]
    fn conflicting_same_seat_controls_leave_the_old_binding_in_place() {
        let mut map = Keybinds::default();
        map.assign(0, Control::Jump, key(10)).unwrap();
        map.assign(0, Control::Interact, key(11)).unwrap();
        assert_eq!(
            map.assign(0, Control::Interact, key(10)),
            Err(BindError::Conflict {
                seat: 0,
                control: Control::Jump
            })
        );
        assert_eq!(map.get(0, Control::Interact), key(11));
    }

    #[test]
    fn keyboard_is_shared_across_all_four_seats() {
        let mut map = Keybinds::default();
        map.assign(3, Control::Pause, key(42)).unwrap();
        assert_eq!(
            map.assign(0, Control::Left, key(42)),
            Err(BindError::Conflict {
                seat: 3,
                control: Control::Pause
            })
        );
    }

    #[test]
    fn independently_addressed_pads_can_share_a_button_number() {
        let mut map = Keybinds::default();
        for seat in 0..4 {
            let button = Some(Binding {
                device: Device::Controller(seat),
                code: 12,
            });
            assert_eq!(map.assign(seat, Control::Jump, button), Ok(()));
        }
    }

    #[test]
    fn two_players_on_one_pad_cannot_share_the_same_button() {
        let mut map = Keybinds::default();
        let button = Some(Binding {
            device: Device::Controller(0),
            code: 12,
        });
        map.assign(0, Control::Jump, button).unwrap();
        assert!(matches!(
            map.assign(1, Control::Jump, button),
            Err(BindError::Conflict { .. })
        ));
    }

    #[test]
    fn unbinding_frees_the_old_key_for_another_player() {
        let mut map = Keybinds::default();
        map.assign(0, Control::Jump, key(99)).unwrap();
        map.assign(0, Control::Jump, None).unwrap();
        map.assign(1, Control::Interact, key(99)).unwrap();
        assert_eq!(map.get(1, Control::Interact), key(99));
    }

    #[test]
    fn assigning_the_same_key_to_its_current_control_is_idempotent() {
        let mut map = Keybinds::default();
        map.assign(0, Control::Left, key(9)).unwrap();
        let saved = map.clone();
        map.assign(0, Control::Left, key(9)).unwrap();
        assert_eq!(map, saved);
    }

    #[test]
    fn invalid_pad_and_seat_are_rejected_independently() {
        let mut map = Keybinds::default();
        assert_eq!(
            map.assign(4, Control::Right, key(10)),
            Err(BindError::InvalidSeat)
        );
        assert_eq!(
            map.assign(
                3,
                Control::Right,
                Some(Binding {
                    device: Device::Controller(4),
                    code: 1
                })
            ),
            Err(BindError::InvalidInput)
        );
        assert_eq!(
            map.assign(3, Control::Right, key(0)),
            Err(BindError::InvalidInput)
        );
    }
}
