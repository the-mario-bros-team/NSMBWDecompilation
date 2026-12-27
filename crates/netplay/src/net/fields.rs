//! Acceptance rules shared by the host and joiners. A field is immutable
//! once sampled. Out-of-order delivery may fill a gap, never erase a sample.
use super::*;

impl Session {
    pub(super) fn missing(&self, field: u64) -> Option<usize> {
        let row = self.inputs.get(&field);
        (0..REMOTES).find(|&s| self.active(s, field) && row.is_none_or(|r| r[s].is_none()))
    }

    pub(super) fn accept_input(
        &mut self,
        field: u64,
        slot: usize,
        input: Input,
        at: Instant,
    ) -> Result<(), String> {
        if slot >= REMOTES || slot == self.slot {
            return Err("net: invalid input seat".into());
        }
        if field < self.next_field {
            return Ok(());
        }
        if field - self.next_field > wire::WINDOW || !self.active(slot, field) {
            return Err("net: input outside active window".into());
        }
        let value = &mut self.inputs.entry(field).or_default()[slot];
        if let Some(old) = value {
            if *old != input || old.tilt.to_bits() != input.tilt.to_bits() {
                return Err(format!("net: conflicting input at field {field}"));
            }
            return Ok(());
        }
        *value = Some(input);
        let last = self.arrived.entry(field).or_insert(at);
        *last = (*last).max(at);
        Ok(())
    }

    // A dropped peer cannot fill a gap. Drain only its uninterrupted prefix
    // and discard later samples so they cannot leak into a reused seat.
    pub(super) fn disconnect_at(&mut self, slot: usize, index: u64) -> u64 {
        let mut end = self.active_from[slot].unwrap_or(index).max(index);
        while self.inputs.get(&end).is_some_and(|r| r[slot].is_some()) {
            end += 1;
        }
        self.close_seat(slot, end);
        end
    }

    fn close_seat(&mut self, slot: usize, end: u64) {
        self.active_until[slot] = Some(end);
        for (_, row) in self.inputs.range_mut(end..) {
            row[slot] = None;
        }
    }

    fn remote(&self, seat: u64) -> Result<usize, String> {
        if !(1..REMOTES as u64).contains(&seat) || seat == self.slot as u64 {
            return Err("net: invalid remote assignment".into());
        }
        Ok(seat as usize)
    }

    pub(super) fn leave(&mut self, seat: u64, end: u64) -> Result<(), String> {
        let s = self.remote(seat)?;
        if self.active_from[s].is_none()
            || self.active_until[s].is_some()
            || end < self.next_field
            || end - self.next_field > wire::WINDOW
        {
            return Err("net: invalid leave".into());
        }
        self.close_seat(s, end);
        Ok(())
    }

    pub(super) fn schedule(
        &mut self,
        seat: u64,
        save: u64,
        from: u64,
        exit: bool,
    ) -> Result<(), String> {
        let s = self.remote(seat)?;
        if save < self.next_field
            || from <= save
            || from - save > MAX_DELAY
            || from - self.next_field > wire::WINDOW
            || self.active_from[s].is_some() && self.active_until[s].is_none_or(|end| end > save)
            || self.saves.len() >= REMOTES
            || self.saves.last().is_some_and(|(f, _)| *f > save)
        {
            return Err("net: invalid join schedule".into());
        }
        if let (Some(start), Some(end)) = (self.active_from[s], self.active_until[s]) {
            if end > self.next_field && end > start {
                self.draining[s].push_back((start, end));
            }
        }
        self.active_from[s] = Some(from);
        self.active_until[s] = None;
        self.saves.push((save, exit));
        Ok(())
    }
}
