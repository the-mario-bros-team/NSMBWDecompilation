//! Pipe and door links represented as native entrance transitions.
use crate::{actor::Vec3, stage::EntranceResult};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionKind {
    Pipe,
    Door,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transition {
    pub kind: TransitionKind,
    pub source_area: u8,
    pub destination_file: u8,
    pub destination_entrance: u8,
    pub position: Vec3,
    pub camera_snap: Vec3,
}
impl Transition {
    pub fn activate(self, current_file: u8, destination_area: u8) -> EntranceResult {
        if self.destination_file != 0 && self.destination_file != current_file {
            EntranceResult::LoadFile {
                file_number: self.destination_file,
                entrance: (self.destination_entrance != u8::MAX)
                    .then_some(self.destination_entrance),
            }
        } else {
            EntranceResult::SpawnHere {
                entrance: self.destination_entrance,
                area: destination_area,
                position: self.position,
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_file_transition_spawns_in_area() {
        let t = Transition {
            kind: TransitionKind::Pipe,
            source_area: 0,
            destination_file: 1,
            destination_entrance: 2,
            position: Vec3 {
                x: 10.,
                y: 20.,
                z: 0.,
            },
            camera_snap: Vec3::ZERO,
        };
        assert!(matches!(
            t.activate(1, 2),
            EntranceResult::SpawnHere { area: 2, .. }
        ));
    }
    #[test]
    fn external_file_transition_requests_load() {
        let t = Transition {
            kind: TransitionKind::Door,
            source_area: 0,
            destination_file: 3,
            destination_entrance: 7,
            position: Vec3::ZERO,
            camera_snap: Vec3::ZERO,
        };
        assert_eq!(
            t.activate(1, 0),
            EntranceResult::LoadFile {
                file_number: 3,
                entrance: Some(7)
            }
        );
    }
    #[test]
    fn no_destination_entrance_is_none() {
        let t = Transition {
            kind: TransitionKind::Door,
            source_area: 0,
            destination_file: 2,
            destination_entrance: u8::MAX,
            position: Vec3::ZERO,
            camera_snap: Vec3::ZERO,
        };
        assert_eq!(
            t.activate(1, 0),
            EntranceResult::LoadFile {
                file_number: 2,
                entrance: None
            }
        );
    }
}
