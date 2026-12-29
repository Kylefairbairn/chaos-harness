use super::*;

#[test]
fn advance_time_forward() {
    // Create a network
    let mut net = Network::new();
    // Advance to 100 microseconds
    let op = net.advance_to(Tick::from_micros(100));
    // Assert that the operation succeeded
    assert!(op.is_ok());
    // Assert that the current time is 100
    assert_eq!(net.now(), Tick::from_micros(100));
}

#[test]
fn receive_empty_queue() {
    let mut net = Network::new();
    assert_eq!(net.receive(), None);
}

#[test]
fn send_and_receive_packet() {
    let mut net = Network::new();

    let packet = Packet::new(vec![1, 2, 3, 4]);
    let tick = Tick::from_micros(100);

    let id = net.send(Direction::AtoB, packet, tick).unwrap();

    let delivery = net.receive().unwrap();

    assert_eq!(delivery.input_id, id);
    assert_eq!(delivery.direction, Direction::AtoB);
    assert_eq!(delivery.scheduled_tick, tick);
    assert_eq!(delivery.copy_index, 0);
    assert_eq!(delivery.packet.as_bytes(), &[1, 2, 3, 4]);

    assert_eq!(net.receive(), None);
}

#[test]
fn packets_delivered_in_submission_order() {
    // Create a network.
    let mut net = Network::new();

    // Send three different packets at the same tick.
    let packet1 = Packet::new(vec![1, 2, 3, 4]);
    let packet2 = Packet::new(vec![5, 6, 7, 8]);
    let packet3 = Packet::new(vec![9, 9, 9, 9]);

    let tick = Tick::from_micros(100);

    // Alternate directions: AtoB, BtoA, AtoB.

    let id1 = net.send(Direction::AtoB, packet1, tick).unwrap();
    let id2 = net.send(Direction::BtoA, packet2, tick).unwrap();
    let id3 = net.send(Direction::AtoB, packet3, tick).unwrap();

    for (id, direction, bytes) in [
        (id1, Direction::AtoB, [1, 2, 3, 4]),
        (id2, Direction::BtoA, [5, 6, 7, 8]),
        (id3, Direction::AtoB, [9, 9, 9, 9]),
    ] {
        let delivery = net.receive().unwrap();
        assert_eq!(delivery.input_id, id);
        assert_eq!(delivery.direction, direction);
        assert_eq!(delivery.scheduled_tick, tick);
        assert_eq!(delivery.packet.as_bytes(), bytes);
    }
    assert_eq!(net.receive(), None);
}

#[test]
fn input_ids_increment() {
    let mut net = Network::new();
    let tick = Tick::from_micros(100);
    for (expected, direction) in [
        (0, Direction::AtoB),
        (1, Direction::BtoA),
        (2, Direction::AtoB),
    ] {
        let id = net.send(direction, Packet::new(vec![1]), tick).unwrap();
        assert_eq!(id.get(), expected);
    }
}

#[test]
fn reject_send_in_the_past() {
    let mut net = Network::new();
    let current = Tick::from_micros(100);
    let requested = Tick::from_micros(50);
    let original = net
        .send(Direction::AtoB, Packet::new(vec![1, 2, 3, 4]), current)
        .unwrap();
    let result = net.send(Direction::AtoB, Packet::new(vec![1, 1, 1, 1]), requested);
    assert_eq!(
        result,
        Err(SimError::TimeWentBackwards { current, requested })
    );
    assert_eq!(net.now(), current);

    let delivery = net.receive().unwrap();
    assert_eq!(delivery.input_id, original);
    assert_eq!(delivery.packet.as_bytes(), &[1, 2, 3, 4]);
    assert_eq!(net.receive(), None);

    let next = net
        .send(Direction::BtoA, Packet::new(vec![2]), current)
        .unwrap();
    assert_eq!(next.get(), 1);
}

#[test]
fn reject_identifier_overflow() {
    let mut net = Network::new();
    net.next_input_id = u64::MAX;
    let result = net.send(
        Direction::AtoB,
        Packet::new(vec![1]),
        Tick::from_micros(100),
    );
    assert_eq!(result, Err(SimError::InputIdExhausted));
    assert_eq!(net.now(), Tick::from_micros(0));
    assert_eq!(net.next_input_id, u64::MAX);
    assert_eq!(net.receive(), None);
}

#[test]
fn advance_to_same_tick_succeeds() {
    let mut net = Network::new();
    let tick = Tick::from_micros(100);
    net.advance_to(tick).unwrap();
    assert_eq!(net.advance_to(tick), Ok(()));
    assert_eq!(net.now(), tick);
}

#[test]
fn reject_backward_advance() {
    let mut net = Network::new();
    let current = Tick::from_micros(100);
    let requested = Tick::from_micros(50);
    net.advance_to(current).unwrap();
    assert_eq!(
        net.advance_to(requested),
        Err(SimError::TimeWentBackwards { current, requested })
    );
    assert_eq!(net.now(), current);
}

#[test]
fn ready_delivery_keeps_its_tick_after_advance() {
    let mut net = Network::new();
    let sent = Tick::from_micros(10);
    let later = Tick::from_micros(20);
    assert_eq!(net.next_release(), None);
    net.send(Direction::AtoB, Packet::new(vec![1]), sent)
        .unwrap();
    assert_eq!(net.next_release(), None);
    net.advance_to(later).unwrap();
    assert_eq!(net.receive().unwrap().scheduled_tick, sent);
    assert_eq!(net.now(), later);
}
