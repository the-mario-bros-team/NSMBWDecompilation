use crate::{press::PressScript, GameSession, Input, SessionTick};

pub const QUICK_SLOTS: usize = 10;

#[derive(Clone)]
struct Checkpoint {
    bytes: Vec<u8>,
    frame: u64,
}

/// Ten in-memory runtime checkpoints. Positions are zero-based. Capture and
/// load preserve the playback cursor along with the complete runtime image.
#[derive(Clone, Default)]
pub struct QuickSlots {
    slots: [Option<Checkpoint>; QUICK_SLOTS],
    next: usize,
    frame: u64,
}

impl QuickSlots {
    pub fn frame(&self) -> u64 {
        self.frame
    }

    pub fn is_occupied(&self, slot: usize) -> bool {
        self.slots.get(slot).is_some_and(Option::is_some)
    }

    pub fn save(&mut self, session: &GameSession) -> usize {
        let slot = self.next;
        self.slots[slot] = Some(Checkpoint {
            bytes: session.snapshot(),
            frame: self.frame,
        });
        self.next = (slot + 1) % QUICK_SLOTS;
        slot
    }

    pub fn load(&mut self, slot: usize, session: &mut GameSession) -> Result<(), &'static str> {
        let checkpoint = self
            .slots
            .get(slot)
            .ok_or("quick-save slot out of range")?
            .as_ref()
            .ok_or("quick-save slot is empty")?;
        *session = GameSession::from_snapshot(&checkpoint.bytes)
            .map_err(|_| "invalid quick-save snapshot")?;
        self.frame = checkpoint.frame;
        Ok(())
    }

    pub fn step(
        &mut self,
        session: &mut GameSession,
        inputs: &[Input],
    ) -> Result<SessionTick, &'static str> {
        let next = self
            .frame
            .checked_add(1)
            .ok_or("quick-save frame overflow")?;
        let frame = session.tick(inputs)?;
        self.frame = next;
        Ok(frame)
    }

    pub fn step_press(
        &mut self,
        session: &mut GameSession,
        script: &PressScript,
        players: u8,
    ) -> Result<SessionTick, &'static str> {
        if !(script.players()..=4).contains(&players) {
            return Err("press script requires more player seats");
        }
        self.step(
            session,
            &script.inputs_at(self.frame)[..usize::from(players)],
        )
    }
}
