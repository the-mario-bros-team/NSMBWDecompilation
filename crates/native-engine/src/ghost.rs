use crate::{EngineError, NativeEngine};
use native_runtime::{
    party_replay::PartyReplay, speedrun::Split, ActorId, AudioCue, CourseId, RenderFrame, Sprite,
    Vec3,
};
use native_ui::{accessibility::SoundCaption, screens::Screen};

pub(crate) const GHOST_RESOURCE: u32 = 0x40_0000;
const MAX_GHOST_TICKS: u32 = 200_000;

#[derive(Debug)]
pub(crate) struct Ghost {
    course: CourseId,
    frames: Vec<(u8, Vec3)>,
    finish_ticks: Option<u64>,
}

impl Ghost {
    pub(crate) fn replay(engine: &NativeEngine, tape: &PartyReplay) -> Result<Self, EngineError> {
        let course = engine
            .selected_course()
            .filter(|_| engine.screen().screen == Screen::Stage)
            .ok_or(EngineError::Stage("ghost replay requires an active course"))?;
        if !(1..=MAX_GHOST_TICKS).contains(&tape.ticks())
            || usize::from(tape.players()) != engine.session().players.len()
        {
            return Err(EngineError::Stage(
                "ghost replay has an invalid length or party",
            ));
        }
        if engine.demo_tick().is_some() {
            return Err(EngineError::Stage(
                "ghost replay requires live player control",
            ));
        }
        if tape
            .digests()
            .is_some_and(|digest| digest.initial_state != engine.session().snapshot_digest())
        {
            return Err(EngineError::Stage(
                "ghost replay starts from a different course or save",
            ));
        }
        let mut shadow = NativeEngine::from_snapshot(&engine.snapshot())
            .map_err(|_| EngineError::Stage("ghost start snapshot is invalid"))?;
        shadow.state.ghost = None;
        shadow.state.speedrun = None;
        let mut frames = Vec::with_capacity(tape.ticks() as usize);
        let mut finish_ticks = None;
        for tick in 0..tape.ticks() {
            let input = tape
                .input_at(tick)
                .ok_or(EngineError::Stage("ghost replay ended early"))?;
            shadow.tick(None, &input)?;
            let position = shadow.session().players[0].position;
            if ![position.x, position.y, position.z]
                .into_iter()
                .all(f32::is_finite)
            {
                return Err(EngineError::Stage("ghost replay has a non-finite position"));
            }
            let area = shadow
                .session()
                .active_stage()
                .ok_or(EngineError::Stage("ghost replay left its course"))?
                .current_area();
            frames.push((area, position));
            if shadow.screen().screen != Screen::Stage {
                if shadow.screen().screen == Screen::CourseClear {
                    finish_ticks = Some(u64::from(tick) + 1);
                }
                break;
            }
        }
        if tape
            .digests()
            .is_some_and(|digest| digest.final_state != shadow.session().snapshot_digest())
        {
            return Err(EngineError::Stage(
                "ghost replay does not reproduce its recorded state",
            ));
        }
        Ok(Self {
            course,
            frames,
            finish_ticks,
        })
    }

    pub(crate) fn finish_for(&self, course: CourseId) -> Option<u64> {
        (course == self.course)
            .then_some(self.finish_ticks)
            .flatten()
    }

    pub(crate) fn overlay(&self, world: &mut RenderFrame, split: Split, area: u8) {
        if split.course != self.course {
            return;
        }
        let Some(index) = split
            .course_ticks
            .checked_sub(1)
            .and_then(|tick| usize::try_from(tick).ok())
        else {
            return;
        };
        if let Some(&(_, position)) = self.frames.get(index).filter(|(zone, _)| *zone == area) {
            world.sprites.push(Sprite {
                actor: ActorId(u64::MAX - 128),
                position,
                resource: GHOST_RESOURCE,
                layer: 1,
            });
        }
    }
}

pub(crate) fn caption(cue: AudioCue) -> SoundCaption {
    match cue {
        AudioCue::Jump => SoundCaption::Jump,
        AudioCue::Coin => SoundCaption::Coin,
        AudioCue::Stomp => SoundCaption::Impact,
        AudioCue::PowerUp => SoundCaption::PowerUp,
        AudioCue::Checkpoint => SoundCaption::Checkpoint,
        AudioCue::Goal => SoundCaption::Goal,
        AudioCue::HurryUp | AudioCue::BattleCountdown => SoundCaption::Countdown,
        AudioCue::AreaChange | AudioCue::ArenaOpen | AudioCue::ArenaPhase => {
            SoundCaption::Transition
        }
        AudioCue::RushClear => SoundCaption::Goal,
    }
}
