use crate::Tick;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimError {
    TimeWentBackwards { current: Tick, requested: Tick },
    InputIdExhausted,
    InvalidProbability { basis_points: u16 },
}
