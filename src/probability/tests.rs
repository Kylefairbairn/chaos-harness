use super::*;

#[test]
fn accepts_zero() {
    let probability = Probability::from_basis_points(0).unwrap();
    assert_eq!(probability.as_basis_points(), 0);
}

#[test]
fn accepts_one_basis_point() {
    let probability = Probability::from_basis_points(1).unwrap();
    assert_eq!(probability.as_basis_points(), 1);
}

#[test]
fn accepts_five_percent() {
    let probability = Probability::from_basis_points(500).unwrap();
    assert_eq!(probability.as_basis_points(), 500);
}

#[test]
fn accepts_one_hundred_percent() {
    let probability = Probability::from_basis_points(10_000).unwrap();
    assert_eq!(probability.as_basis_points(), 10_000);
}

#[test]
fn rejects_one_over_limit() {
    let basis_points = 10_001;
    assert_eq!(
        Probability::from_basis_points(basis_points),
        Err(SimError::InvalidProbability { basis_points })
    );
}

#[test]
fn rejects_u16_max() {
    let basis_points = u16::MAX;
    assert_eq!(
        Probability::from_basis_points(basis_points),
        Err(SimError::InvalidProbability { basis_points })
    );
}

#[test]
fn never_is_zero_basis_points() {
    assert_eq!(Probability::NEVER.as_basis_points(), 0);
}

#[test]
fn always_is_ten_thousand_basis_points() {
    assert_eq!(Probability::ALWAYS.as_basis_points(), 10_000);
}
