use crate::{Decision, Direction, ImpairmentProfile, Probability};
use rand_chacha::{
    ChaCha8Rng,
    rand_core::{RngCore, SeedableRng},
};

#[derive(Debug)]
struct Streams {
    loss: ChaCha8Rng,
    duplication: ChaCha8Rng,
}

impl Streams {
    fn new(seed: u64, first_stream: u64) -> Self {
        let stream = |id| {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            rng.set_stream(id);
            rng
        };
        Self {
            loss: stream(first_stream),
            duplication: stream(first_stream + 1),
        }
    }
}

// Reject the short final group so every basis point has the same chance.
fn roll(rng: &mut ChaCha8Rng, probability: Probability) -> bool {
    let range = u32::from(Probability::ALWAYS.as_basis_points());
    let limit = u32::MAX - u32::MAX % range;
    loop {
        let sample = rng.next_u32();
        if sample < limit {
            return sample % range < u32::from(probability.as_basis_points());
        }
    }
}

#[derive(Debug)]
pub(crate) struct ImpairmentEngine {
    profile: ImpairmentProfile,
    forward: Streams,
    reverse: Streams,
}
impl ImpairmentEngine {
    pub(crate) fn new(profile: ImpairmentProfile, seed: u64) -> Self {
        Self {
            profile,
            forward: Streams::new(seed, 0),
            reverse: Streams::new(seed, 2),
        }
    }

    pub(crate) fn decide(&mut self, direction: Direction) -> Decision {
        let streams = match direction {
            Direction::AtoB => &mut self.forward,
            Direction::BtoA => &mut self.reverse,
        };
        if roll(&mut streams.loss, self.profile.loss()) {
            return Decision::Drop;
        }
        if roll(&mut streams.duplication, self.profile.duplication()) {
            Decision::Duplicate
        } else {
            Decision::Pass
        }
    }
}
