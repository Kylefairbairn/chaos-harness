use crate::SimError;

const MAX_ALLOWED: u16 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Probability {
    basis_points: u16,
}

impl Probability {
    // const MAX_ALLOWED:u16 = 10000;
    pub const NEVER: Self = Self { basis_points: 0 };
    // TODO how to check that it is less than 10k
    pub const ALWAYS: Self = Self {
        basis_points: MAX_ALLOWED,
    };
    // TODO how to check that it is less than 10k
    pub fn from_basis_points(basis: u16) -> Result<Self, SimError> {
        if basis <= MAX_ALLOWED {
            Ok(Self {
                basis_points: basis,
            })
        } else {
            Err(SimError::InvalidProbability {
                basis_points: basis,
            })
        }
    }
    pub fn as_basis_points(&self) -> u16 {
        self.basis_points
    }
}
#[cfg(test)]
mod tests;
