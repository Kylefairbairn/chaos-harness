//! Deterministic UDP simulation.

mod delivery;
mod direction;
mod error;
mod input_id;
mod network;
mod packet;
mod probability;
mod tick;

pub use delivery::Delivery;
pub use direction::Direction;
pub use error::SimError;
pub use input_id::InputId;
pub use network::Network;
pub use packet::Packet;
pub use probability::Probability;
pub use tick::Tick;

mod decision;
mod impairment_engine;
mod impairment_profile;
pub use decision::{Decision, DecisionRecord};
pub use impairment_profile::ImpairmentProfile;
