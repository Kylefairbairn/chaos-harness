use crate::{Decision, DecisionRecord, ImpairmentProfile, impairment_engine::ImpairmentEngine};
use crate::{Delivery, Direction, InputId, Packet, SimError, Tick};
use std::cmp::Ordering;
use std::collections::VecDeque;

#[derive(Debug, Default)]
pub struct Network {
    engine: Option<ImpairmentEngine>,
    recording: bool,
    records: Vec<DecisionRecord>,
    current_tick: Tick,
    next_input_id: u64,
    ready_queue: VecDeque<Delivery>,
}

impl Network {
    pub fn new() -> Self {
        Self::default()
    }
    /// Start a reproducible simulation with independent streams per direction and model.
    pub fn with_profile(profile: ImpairmentProfile, seed: u64) -> Self {
        Self {
            engine: Some(ImpairmentEngine::new(profile, seed)),
            ..Self::default()
        }
    }

    /// Toggle future recording. Drain records regularly to limit memory use.
    pub fn set_recording(&mut self, enabled: bool) {
        self.recording = enabled;
    }

    /// Take all recorded decisions without changing recording mode.
    pub fn take_records(&mut self) -> Vec<DecisionRecord> {
        std::mem::take(&mut self.records)
    }

    pub fn now(&self) -> Tick {
        self.current_tick
    }

    /// Accepted inputs receive an ID even when the model drops them.
    /// Errors leave the network unchanged but consume the supplied packet.
    pub fn send(
        &mut self,
        direction: Direction,
        packet: Packet,
        at: Tick,
    ) -> Result<InputId, SimError> {
        // Validate identifier availability without modifying state.
        let next_id = self
            .next_input_id
            .checked_add(1)
            .ok_or(SimError::InputIdExhausted)?;

        // Validate and advance current_tick.
        self.advance_to(at)?;

        // Assign the current identifier.
        let uid = InputId::new(self.next_input_id);

        self.next_input_id = next_id;
        let decision = self
            .engine
            .as_mut()
            .map_or(Decision::Pass, |engine| engine.decide(direction));
        if self.recording {
            self.records.push(DecisionRecord {
                input_id: uid,
                direction,
                tick: at,
                decision,
            });
        }
        if decision == Decision::Drop {
            return Ok(uid);
        }

        let delivery = Delivery {
            direction,
            input_id: uid,
            copy_index: 0,
            scheduled_tick: at,
            packet,
        };
        if decision == Decision::Duplicate {
            self.ready_queue.push_back(delivery.clone());
            self.ready_queue.push_back(Delivery {
                copy_index: 1,
                ..delivery
            });
        } else {
            self.ready_queue.push_back(delivery);
        }
        Ok(uid)
    }

    /// Equal ticks are valid. Reject earlier ticks without mutation.
    pub fn advance_to(&mut self, at: Tick) -> Result<(), SimError> {
        match at.cmp(&self.now()) {
            Ordering::Greater => {
                self.current_tick = at;
                Ok(())
            }
            Ordering::Equal => Ok(()),
            Ordering::Less => Err(SimError::TimeWentBackwards {
                current: self.current_tick,
                requested: at,
            }),
        }
    }

    /// Return the oldest ready delivery without advancing time.
    pub fn receive(&mut self) -> Option<Delivery> {
        self.ready_queue.pop_front()
    }

    /// Strictly future releases only. Always None in milestone 1.
    pub fn next_release(&self) -> Option<Tick> {
        None
    }
}

#[cfg(test)]
mod tests;
