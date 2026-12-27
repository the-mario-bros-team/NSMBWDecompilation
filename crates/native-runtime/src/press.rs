use crate::Input;
use std::{collections::BTreeMap, str::FromStr};

/// Frame-addressed sideways Wii Remote input for up to four native seats.
/// Overlapping presses are combined. The schedule stores edges, not frames.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PressScript {
    edges: Vec<(u64, [u16; 4])>,
    players: u8,
}

const LEFT: usize = 0;
const RIGHT: usize = 1;
const JUMP: usize = 2;
const CROUCH: usize = 3;
const SPIN: usize = 4;
const BUBBLE: usize = 5;
const INTERACT: usize = 6;

impl PressScript {
    pub fn players(&self) -> u8 {
        self.players.max(1)
    }

    pub fn inputs_at(&self, frame: u64) -> [Input; 4] {
        let held = |frame| {
            let end = self.edges.partition_point(|(edge, _)| *edge <= frame);
            end.checked_sub(1).map_or([0; 4], |i| self.edges[i].1)
        };
        let now = held(frame);
        let last = frame.checked_sub(1).map_or([0; 4], held);
        std::array::from_fn(|seat| {
            let down = |button| now[seat] & (1u16 << button) != 0;
            let pressed = |button| down(button) && last[seat] & (1u16 << button) == 0;
            Input {
                left: down(LEFT),
                right: down(RIGHT),
                jump: pressed(JUMP),
                jump_held: down(JUMP),
                crouch: down(CROUCH),
                spin: pressed(SPIN),
                bubble: pressed(BUBBLE),
                interact: pressed(INTERACT),
                ..Input::default()
            }
        })
    }
}

impl FromStr for PressScript {
    type Err = String;

    fn from_str(source: &str) -> Result<Self, Self::Err> {
        let mut delta = BTreeMap::<u64, Vec<(usize, u16, i32)>>::new();
        let mut script = Self::default();
        for (line, text) in source.lines().enumerate() {
            for token in text
                .split('#')
                .next()
                .unwrap_or_default()
                .split_whitespace()
            {
                let bad = || format!("invalid .press command at line {}: {token}", line + 1);
                let mut fields = token.split(':');
                let first = fields.next().ok_or_else(bad)?;
                let (seat, frame) = if let Some(seat) = first.strip_prefix('p') {
                    let seat: u8 = seat.parse().map_err(|_| bad())?;
                    if !(1..=4).contains(&seat) {
                        return Err(bad());
                    }
                    (seat, fields.next().ok_or_else(bad)?)
                } else {
                    (1, first)
                };
                script.players = script.players.max(seat);
                let start: u64 = frame.parse().map_err(|_| bad())?;
                let buttons = fields.next().ok_or_else(bad)?;
                let frames = fields
                    .next()
                    .map(str::parse)
                    .transpose()
                    .map_err(|_| bad())?
                    .unwrap_or(6);
                if frames == 0 || fields.next().is_some() {
                    return Err(bad());
                }
                let end = start.checked_add(frames).ok_or_else(bad)?;
                let mut mask = 0;
                if !buttons.is_empty() {
                    for button in buttons.split('+') {
                        let bit = match button.to_ascii_lowercase().as_str() {
                            "up" => LEFT,
                            "down" => RIGHT,
                            "2" => JUMP,
                            "right" => CROUCH,
                            "shake" => SPIN,
                            "a" => BUBBLE,
                            "1" | "b" => INTERACT,
                            "left" | "home" | "plus" | "minus" => continue,
                            _ => return Err(bad()),
                        };
                        mask |= 1u16 << bit;
                    }
                }
                if mask != 0 {
                    let seat = usize::from(seat - 1);
                    delta.entry(start).or_default().push((seat, mask, 1));
                    delta.entry(end).or_default().push((seat, mask, -1));
                }
            }
        }
        let mut counts = [[0i32; 7]; 4];
        for (frame, changes) in delta {
            for (seat, mask, change) in changes {
                for (bit, count) in counts[seat].iter_mut().enumerate() {
                    if mask & (1u16 << bit) != 0 {
                        *count += change;
                    }
                }
            }
            let seats = counts.map(|buttons| {
                buttons.iter().enumerate().fold(0, |mask, (bit, count)| {
                    mask | (u16::from(*count > 0) << bit)
                })
            });
            script.edges.push((frame, seats));
        }
        Ok(script)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_holds_and_jump_edge() {
        let script: PressScript = "1:down:10 4:2:4".parse().unwrap();
        assert_eq!(script.inputs_at(0), [Input::default(); 4]);
        assert!(script.inputs_at(4)[0].jump && script.inputs_at(4)[0].right);
        assert!(!script.inputs_at(5)[0].jump && script.inputs_at(5)[0].jump_held);
        assert!(!script.inputs_at(8)[0].jump_held);
        assert!(script.inputs_at(10)[0].right);
        assert!(!script.inputs_at(11)[0].right);
    }

    #[test]
    fn seat_prefixes_comments_and_default_duration() {
        let script: PressScript = "# start\r\np4:0: # remote on\np2:3:up+2\r\n"
            .parse()
            .unwrap();
        assert_eq!(script.players(), 4);
        assert!(script.inputs_at(3)[1].left && script.inputs_at(3)[1].jump);
        assert!(script.inputs_at(8)[1].jump_held);
        assert_eq!(script.inputs_at(9), [Input::default(); 4]);
    }

    #[test]
    fn overlap_preserves_edge_until_all_holds_end() {
        let script: PressScript = "0:2:2 1:2:3 4:2:1 6:2:1".parse().unwrap();
        assert!(script.inputs_at(0)[0].jump);
        for tick in 1..5 {
            assert!(script.inputs_at(tick)[0].jump_held);
            assert!(!script.inputs_at(tick)[0].jump);
        }
        assert!(script.inputs_at(6)[0].jump);
    }

    #[test]
    fn simultaneous_gameplay_buttons_and_order_independence() {
        let one: PressScript = "6:b+a+shake+right:2 6:down:4".parse().unwrap();
        let two: PressScript = "6:down:4 6:right+shake+a+1:2".parse().unwrap();
        assert_eq!(one, two);
        let first = one.inputs_at(6)[0];
        assert!(first.interact && first.bubble && first.spin && first.crouch && first.right);
        let held = one.inputs_at(7)[0];
        assert!(!held.interact && !held.bubble && !held.spin && held.crouch);
    }

    #[test]
    fn remote_only_buttons_are_neutral_in_the_stage_driver() {
        let script: PressScript = "0:home+plus+minus+left 2:".parse().unwrap();
        assert_eq!(script.inputs_at(2), [Input::default(); 4]);
    }

    #[test]
    fn huge_gap_stores_only_two_edges() {
        let script: PressScript = "900000000000:up:2".parse().unwrap();
        assert_eq!(script.edges.len(), 2);
        assert!(script.inputs_at(900000000001)[0].left);
    }

    macro_rules! rejected {
        ($($name:ident: $value:literal),* $(,)?) => {$(
            #[test]
            fn $name() {
                let err = format!("# header\n{}", $value).parse::<PressScript>().unwrap_err();
                assert!(err.contains("line 2"));
            }
        )*};
    }
    rejected! {
        rejects_player_zero: "p0:0:2",
        rejects_player_five: "p5:0:2",
        rejects_frame_overflow: "18446744073709551615:2",
        rejects_empty_hold: "0:2:0",
        rejects_extra_field: "0:2:1:1",
        rejects_unknown_button: "0:start",
        rejects_bad_combination: "0:up+",
        rejects_emulator_restart: "0:restart",
        rejects_missing_button_field: "0",
    }
}
