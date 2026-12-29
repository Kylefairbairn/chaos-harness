use crate::{Direction, InputId, Tick};

/// Outcome for one accepted input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Drop,
    Pass,
    Duplicate,
}

/// In-memory decision metadata. Payloads are never recorded here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecisionRecord {
    pub input_id: InputId,
    pub direction: Direction,
    pub tick: Tick,
    pub decision: Decision,
}
