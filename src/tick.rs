#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tick(u64);
impl Tick {
    pub const fn from_micros(value: u64) -> Self {
        Self(value)
    }
    pub const fn as_micros(self) -> u64 {
        self.0
    }
    pub fn checked_add(self, micros: u64) -> Option<Self> {
        self.0.checked_add(micros).map(Self)
    }
}
