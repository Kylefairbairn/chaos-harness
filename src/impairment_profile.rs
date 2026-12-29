use crate::Probability;

/// Shared settings for both directions. Duplication applies only to survivors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImpairmentProfile {
    loss: Probability,
    duplication: Probability,
}
impl ImpairmentProfile {
    pub const fn new(loss: Probability, duplication: Probability) -> Self {
        Self { loss, duplication }
    }
    pub const fn loss(&self) -> Probability {
        self.loss
    }
    pub const fn duplication(&self) -> Probability {
        self.duplication
    }
}
impl Default for ImpairmentProfile {
    fn default() -> Self {
        Self::new(Probability::NEVER, Probability::NEVER)
    }
}
