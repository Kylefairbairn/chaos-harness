use crate::{Direction, InputId, Packet, Tick};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delivery {
    pub direction: Direction,
    pub input_id: InputId,
    pub copy_index: u8,
    pub scheduled_tick: Tick,
    pub packet: Packet,
}
