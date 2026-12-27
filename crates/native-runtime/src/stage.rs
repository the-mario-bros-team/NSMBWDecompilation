use crate::{
    actor::{Aabb, ActorId, ActorKind, ActorPhase, ActorRegistry, ProfileId, Vec3},
    pipes::TransitionKind,
};
use game_files::course::{Area, StageFile};
use std::collections::BTreeMap;

const FIXED_DT: f32 = 1.0 / 60.0;
pub const COURSE_CELL: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EntranceResult {
    SpawnHere {
        entrance: u8,
        area: u8,
        position: Vec3,
    },
    LoadFile {
        file_number: u8,
        entrance: Option<u8>,
    },
}

/// A party exit in one authored area, leading to a local entrance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AreaLink {
    pub source_area: u8,
    pub trigger: Aabb,
    pub kind: TransitionKind,
    pub entrance: u8,
}

pub fn validate_area_links(file: &StageFile, links: &[AreaLink]) -> Result<(), &'static str> {
    let has_area = |id| file.course.areas.iter().any(|area| area.id == id);
    for link in links {
        let Aabb { min, max } = link.trigger;
        if ![min.x, min.y, min.z, max.x, max.y, max.z]
            .into_iter()
            .all(f32::is_finite)
            || min.x >= max.x
            || min.y >= max.y
            || min.z > max.z
            || !has_area(link.source_area)
        {
            return Err("invalid area link trigger");
        }
        let target = file
            .course
            .entrances
            .iter()
            .find(|entry| entry.id == link.entrance);
        if !target.is_some_and(|entry| entry.dest_file == 0 && has_area(entry.area)) {
            return Err("area link requires a local destination entrance");
        }
    }
    Ok(())
}

#[derive(Default)]
pub(crate) struct ParkedArea {
    actors: ActorRegistry,
    object_actors: BTreeMap<usize, ActorId>,
}

impl ParkedArea {
    pub(crate) fn contains(&self, id: ActorId) -> bool {
        self.actors.get(id).is_some()
    }
}

crate::snapshot::state_fields!(AreaLink {
    source_area,
    trigger,
    kind,
    entrance
});
crate::snapshot::state_fields!(ParkedArea {
    actors,
    object_actors
});

#[derive(Clone, Debug, PartialEq)]
pub struct TickReport {
    pub phases: Vec<ActorPhase>,
    pub area: u8,
    pub camera: Vec3,
}

/// Zone references used for procedural scenery. The archive's opaque background
/// payloads are retained as data and do not select any bundled artwork.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZoneScenery {
    pub color: u16,
    pub layers: [Option<u16>; 2],
}

/// Live native state for one parsed course file.
pub struct StageRuntime {
    pub file_number: u8,
    pub actors: ActorRegistry,
    course: StageFile,
    object_profiles: BTreeMap<u16, ProfileId>,
    object_actors: BTreeMap<usize, ActorId>,
    current_area: u8,
    camera_target: Vec3,
    camera: Vec3,
    pub(crate) parked: BTreeMap<u8, ParkedArea>,
}

crate::snapshot::state_fields!(StageRuntime {
    file_number,
    actors,
    course,
    object_profiles,
    object_actors,
    current_area,
    camera_target,
    camera;
    default parked
});

impl StageRuntime {
    pub fn boot(
        course: StageFile,
        object_profiles: BTreeMap<u16, ProfileId>,
    ) -> Result<Self, &'static str> {
        let start = course.course.settings.start_entrance;
        let mut runtime = Self {
            file_number: course.number,
            actors: ActorRegistry::default(),
            course,
            object_profiles,
            object_actors: BTreeMap::new(),
            current_area: 0,
            camera_target: Vec3::ZERO,
            camera: Vec3::ZERO,
            parked: BTreeMap::new(),
        };
        match runtime.enter(start)? {
            EntranceResult::SpawnHere { .. } => Ok(runtime),
            EntranceResult::LoadFile { .. } => {
                Err("start entrance points to a different course file")
            }
        }
    }

    pub fn has_area(&self, id: u8) -> bool {
        self.course.course.areas.iter().any(|area| area.id == id)
    }

    pub fn current_area(&self) -> u8 {
        self.current_area
    }
    pub fn camera(&self) -> Vec3 {
        self.camera
    }
    pub fn area(&self) -> Option<&Area> {
        self.course
            .course
            .areas
            .iter()
            .find(|area| area.id == self.current_area)
    }
    pub fn zone_scenery(&self) -> Option<ZoneScenery> {
        let area = self.area()?;
        let layers = [
            self.course
                .course
                .backgrounds_a
                .iter()
                .find(|record| record.id == u16::from(area.background_a))
                .map(|record| record.id),
            self.course
                .course
                .backgrounds_b
                .iter()
                .find(|record| record.id == u16::from(area.background_b))
                .map(|record| record.id),
        ];
        (area.color_obj != 0 || layers.iter().any(Option::is_some)).then_some(ZoneScenery {
            color: area.color_obj,
            layers,
        })
    }

    pub fn set_camera_target(&mut self, target: Vec3) {
        self.camera_target = target;
    }

    pub fn enter(&mut self, entrance_id: u8) -> Result<EntranceResult, &'static str> {
        let entrance = self
            .course
            .course
            .entrances
            .iter()
            .find(|entrance| entrance.id == entrance_id)
            .copied()
            .ok_or("entrance not found")?;
        if entrance.dest_file != 0 {
            return Ok(EntranceResult::LoadFile {
                file_number: entrance.dest_file,
                entrance: (entrance.dest_entrance != u8::MAX).then_some(entrance.dest_entrance),
            });
        }
        self.activate_area(entrance.area)?;
        let position = Vec3 {
            x: f32::from(entrance.x) * COURSE_CELL,
            y: f32::from(entrance.y) * COURSE_CELL,
            z: 0.0,
        };
        self.camera_target = position;
        self.clamp_camera();
        Ok(EntranceResult::SpawnHere {
            entrance: entrance.id,
            area: entrance.area,
            position,
        })
    }

    /// Replaces this stage file after the caller loads the requested parsed
    /// file. State changes only after the destination entrance is valid.
    pub fn load_destination_file(
        &mut self,
        course: StageFile,
        entrance_id: Option<u8>,
    ) -> Result<EntranceResult, &'static str> {
        let target = entrance_id.unwrap_or(course.course.settings.start_entrance);
        let mut replacement = Self {
            file_number: course.number,
            actors: ActorRegistry::default(),
            course,
            object_profiles: self.object_profiles.clone(),
            object_actors: BTreeMap::new(),
            current_area: 0,
            camera_target: Vec3::ZERO,
            camera: Vec3::ZERO,
            parked: BTreeMap::new(),
        };
        let result = replacement.enter(target)?;
        if !matches!(result, EntranceResult::SpawnHere { .. }) {
            return Err("destination entrance points to another course file");
        }
        *self = replacement;
        Ok(result)
    }

    pub(crate) fn validate_links(&self, links: &[AreaLink]) -> Result<(), &'static str> {
        validate_area_links(&self.course, links)
    }

    /// A linked visit parks the source actors and resumes any prior destination visit.
    pub(crate) fn follow_link(&mut self, link: AreaLink) -> Result<Vec3, &'static str> {
        self.validate_links(&[link])?;
        if self.current_area != link.source_area {
            return Err("area link is in another area");
        }
        let entry = self
            .course
            .course
            .entrances
            .iter()
            .find(|entry| entry.id == link.entrance)
            .copied()
            .ok_or("entrance not found")?;
        if self.current_area != entry.area {
            let serial = self.actors.last_serial();
            let parked = ParkedArea {
                actors: std::mem::take(&mut self.actors),
                object_actors: std::mem::take(&mut self.object_actors),
            };
            self.parked.insert(self.current_area, parked);
            self.actors.reserve_after(serial);
            if let Some(parked) = self.parked.remove(&entry.area) {
                self.actors = parked.actors;
                self.actors.reserve_after(serial);
                self.object_actors = parked.object_actors;
                self.current_area = entry.area;
            } else {
                self.activate_area(entry.area)?;
            }
        }
        let spawn = Vec3 {
            x: f32::from(entry.x) * COURSE_CELL,
            y: f32::from(entry.y) * COURSE_CELL,
            z: 0.0,
        };
        self.camera_target = spawn;
        self.clamp_camera();
        Ok(spawn)
    }

    pub fn activate_area(&mut self, area_id: u8) -> Result<(), &'static str> {
        if !self
            .course
            .course
            .areas
            .iter()
            .any(|area| area.id == area_id)
        {
            return Err("area not found");
        }
        for id in self.object_actors.values().copied().collect::<Vec<_>>() {
            self.actors.request_delete(id);
        }
        self.actors.flush_deletes();
        self.object_actors.clear();
        self.current_area = area_id;
        for (index, object) in self.course.course.objects.iter().enumerate() {
            if object.area != area_id {
                continue;
            }
            let Some(profile) = self.object_profiles.get(&object.kind).copied() else {
                continue;
            };
            let id = self.actors.spawn(
                ActorKind::Profile(profile),
                Vec3 {
                    x: f32::from(object.x) * COURSE_CELL,
                    y: f32::from(object.y) * COURSE_CELL,
                    z: 0.0,
                },
                Vec3 {
                    x: 8.0,
                    y: 8.0,
                    z: 8.0,
                },
                None,
            );
            self.object_actors.insert(index, id);
        }
        Ok(())
    }

    pub(crate) fn flush_actor_deletes(&mut self) {
        self.actors.flush_deletes();
        self.object_actors
            .retain(|_, id| self.actors.get(*id).is_some());
    }

    pub fn tick(&mut self) -> TickReport {
        let phases = self.actors.tick(FIXED_DT);
        self.clamp_camera();
        TickReport {
            phases,
            area: self.current_area,
            camera: self.camera,
        }
    }

    pub fn draw_phase(&self) -> Vec<ActorPhase> {
        self.actors.draw_phase()
    }

    fn clamp_camera(&mut self) {
        let Some(area) = self.area() else {
            self.camera = self.camera_target;
            return;
        };
        let min_x = f32::from(area.x);
        let min_y = f32::from(area.y);
        let max_x = min_x + f32::from(area.width);
        let max_y = min_y + f32::from(area.height);
        self.camera = Vec3 {
            x: self.camera_target.x.clamp(min_x, max_x.max(min_x)),
            y: self.camera_target.y.clamp(min_y, max_y.max(min_y)),
            z: self.camera_target.z,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_files::course::{Course, Entrance, Object, Settings};

    fn fixture() -> StageFile {
        let mut settings = Settings {
            unk_0: [0; 16],
            start_entrance: 2,
            unk_11: [0; 3],
        };
        settings.start_entrance = 2;
        StageFile {
            number: 1,
            course: Course {
                tilesets: [[0; 0x20]; 4],
                settings,
                scroll_limits: vec![],
                block3: vec![],
                backgrounds_a: vec![],
                backgrounds_b: vec![],
                entrances: vec![
                    Entrance {
                        x: 100,
                        y: 50,
                        unk_4: [0; 4],
                        id: 2,
                        dest_file: 0,
                        dest_entrance: 0xff,
                        kind: 0,
                        unk_c: 0,
                        area: 1,
                        unk_e: 0,
                        unk_f: 0,
                        flags: 0,
                        unk_12: [0; 2],
                    },
                    Entrance {
                        x: 1,
                        y: 2,
                        unk_4: [0; 4],
                        id: 3,
                        dest_file: 2,
                        dest_entrance: 0xff,
                        kind: 0,
                        unk_c: 0,
                        area: 2,
                        unk_e: 0,
                        unk_f: 0,
                        flags: 0,
                        unk_12: [0; 2],
                    },
                ],
                objects: vec![
                    Object {
                        kind: 7,
                        x: 4,
                        y: 5,
                        unk_6: [0; 6],
                        area: 1,
                        unk_d: [0; 3],
                    },
                    Object {
                        kind: 7,
                        x: 9,
                        y: 9,
                        unk_6: [0; 6],
                        area: 2,
                        unk_d: [0; 3],
                    },
                ],
                object_kinds: vec![],
                areas: vec![
                    Area {
                        x: 0,
                        y: 0,
                        width: 120,
                        height: 80,
                        color_obj: 0,
                        unk_a: 0,
                        id: 1,
                        unk_d: 0,
                        zoom_type: 0,
                        zoom_id: 0,
                        zoom_change: 0,
                        mask_no: 0,
                        background_a: 0,
                        background_b: 0,
                        direction: 0,
                        unk_15: 0,
                        bgm: 0,
                        bgm_mode: 0,
                    },
                    Area {
                        x: 120,
                        y: 0,
                        width: 100,
                        height: 80,
                        color_obj: 0,
                        unk_a: 0,
                        id: 2,
                        unk_d: 0,
                        zoom_type: 0,
                        zoom_id: 0,
                        zoom_change: 0,
                        mask_no: 0,
                        background_a: 0,
                        background_b: 0,
                        direction: 0,
                        unk_15: 0,
                        bgm: 0,
                        bgm_mode: 0,
                    },
                ],
                block10: vec![],
                scroll_areas: vec![],
                runs: vec![],
                nodes: vec![],
            },
            layers: [None, None, None],
        }
    }

    #[test]
    fn boot_spawns_area_and_fixed_tick_clamps_camera() {
        let mut profiles = BTreeMap::new();
        profiles.insert(7, ProfileId(700));
        let mut stage = StageRuntime::boot(fixture(), profiles).unwrap();
        assert_eq!(stage.current_area(), 1);
        assert_eq!(stage.actors.len(), 1);
        let report = stage.tick();
        assert_eq!(report.phases.len(), 2);
        stage.set_camera_target(Vec3 {
            x: 1000.0,
            y: -10.0,
            z: 3.0,
        });
        assert_eq!(
            stage.tick().camera,
            Vec3 {
                x: 120.0,
                y: 0.0,
                z: 3.0
            }
        );
        assert!(matches!(
            stage.enter(3).unwrap(),
            EntranceResult::LoadFile {
                file_number: 2,
                entrance: None
            }
        ));
        assert_eq!(stage.current_area(), 1);
        assert!(matches!(
            stage.enter(2).unwrap(),
            EntranceResult::SpawnHere { area: 1, .. }
        ));
        stage.activate_area(2).unwrap();
        assert_eq!(stage.actors.len(), 1);
    }
}
