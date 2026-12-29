use chaos_harness::{
    Decision, Direction::*, ImpairmentProfile, Network, Packet, Probability, Tick,
};

#[test]
fn loss_precedes_duplication_and_drops_still_get_ids() {
    for (loss, duplication, expected, copies) in [
        (Probability::NEVER, Probability::NEVER, Decision::Pass, 1),
        (
            Probability::NEVER,
            Probability::ALWAYS,
            Decision::Duplicate,
            2,
        ),
        (Probability::ALWAYS, Probability::NEVER, Decision::Drop, 0),
        (Probability::ALWAYS, Probability::ALWAYS, Decision::Drop, 0),
    ] {
        let mut net = Network::with_profile(ImpairmentProfile::new(loss, duplication), 42);
        net.set_recording(true);
        for i in 0..2 {
            let tick = Tick::from_micros(i);
            let id = net.send(AtoB, Packet::new(vec![42]), tick).unwrap();
            assert_eq!(id.get(), i);
            let records = net.take_records();
            assert_eq!(records.len(), 1);
            assert_eq!(records[0].decision, expected);
            assert_eq!(records[0].input_id, id);
            for copy in 0..copies {
                let d = net.receive().unwrap();
                assert_eq!(
                    (d.input_id, d.copy_index, d.direction, d.scheduled_tick),
                    (id, copy, AtoB, tick)
                );
                assert_eq!(d.packet.as_bytes(), &[42]);
            }
            assert_eq!(net.receive(), None);
        }
    }
}

fn run(
    duplication: Probability,
    reverse: bool,
    record: bool,
) -> (Vec<Decision>, Vec<chaos_harness::DecisionRecord>) {
    let profile =
        ImpairmentProfile::new(Probability::from_basis_points(3500).unwrap(), duplication);
    let mut net = Network::with_profile(profile, 42);
    net.set_recording(record);
    let mut outcomes = Vec::new();
    for i in 1..=256 {
        let tick = Tick::from_micros(i);
        if reverse {
            net.send(BtoA, Packet::new(vec![]), tick).unwrap();
            while net.receive().is_some() {}
        }
        net.send(AtoB, Packet::new(vec![]), tick).unwrap();
        outcomes.push(match std::iter::from_fn(|| net.receive()).count() {
            0 => Decision::Drop,
            1 => Decision::Pass,
            2 => Decision::Duplicate,
            _ => panic!(),
        });
    }
    (outcomes, net.take_records())
}

#[test]
fn seeded_runs_repeat_and_reverse_traffic_and_logging_do_not_change_results() {
    let half = Probability::from_basis_points(5000).unwrap();
    let (outcomes, records) = run(half, false, true);
    for decision in [Decision::Drop, Decision::Pass, Decision::Duplicate] {
        assert!(outcomes.contains(&decision));
    }
    assert_eq!(
        records.iter().map(|r| r.decision).collect::<Vec<_>>(),
        outcomes
    );
    assert_eq!(run(half, true, true).0, outcomes);
    assert_eq!(run(half, false, false), (outcomes.clone(), vec![]));
    assert_eq!(run(half, false, true), (outcomes, records));
}

#[test]
fn duplication_does_not_change_loss_selection() {
    let losses = |dup| {
        run(dup, false, false)
            .0
            .into_iter()
            .map(|d| d == Decision::Drop)
            .collect::<Vec<_>>()
    };
    assert_eq!(losses(Probability::NEVER), losses(Probability::ALWAYS));
}
