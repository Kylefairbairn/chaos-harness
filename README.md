# Chaos Harness

Chaos Harness is a Rust library for testing how applications handle lost and duplicated UDP packets. Feed it packets in memory, advance virtual time, and inspect which packets reach the receiver. Tests run without sockets, an async runtime, or real-time waits.

The project grew out of testing a push-to-talk application. One useful question is whether a receiver plays a voice frame twice when the network duplicates it. Chaos Harness gives both copies the same input ID so a test can track what happened to each frame.

**Status:** In development. Seeded loss, duplication, and in-memory decision recording work today. Delayed delivery, persistent replay, and a live UDP proxy are planned.

## Try it locally

Use a Rust toolchain that supports edition 2024. From the repository root, run the test suite with `cargo test --locked`.

Save the following as `examples/voice.rs` (create the `examples` directory first), then run `cargo run --locked --example voice`.

```rust
use chaos_harness::{Direction, ImpairmentProfile, Network, Packet, Probability, Tick};

fn main() {
    // Drop 5% of inputs on average and duplicate 10% of survivors.
    let loss = Probability::from_basis_points(500).unwrap();
    let duplication = Probability::from_basis_points(1_000).unwrap();
    let profile = ImpairmentProfile::new(loss, duplication);
    let mut net = Network::with_profile(profile, 42);
    net.set_recording(true);

    // Simulate 50 numbered frames spaced 20 ms apart.
    for frame in 0..50_u8 {
        let at = Tick::from_micros(u64::from(frame) * 20_000);
        net.send(Direction::AtoB, Packet::new(vec![frame]), at).unwrap();
    }

    let records = net.take_records();
    assert_eq!(records.len(), 50);
    for record in records {
        println!("input {} -> {:?}", record.input_id.get(), record.decision);
    }

    while let Some(delivery) = net.receive() {
        println!("frame {}, copy {}", delivery.packet.as_bytes()[0], delivery.copy_index);
    }
}
```

Run it twice to compare decisions. Then change only `duplication` to `Probability::ALWAYS`. The same inputs will be dropped, and every surviving frame will have copies 0 and 1.

## How it works

- **Virtual time.** `Network::new()` starts at tick zero with no impairments. Each tick is one microsecond. Both `send()` and `advance_to()` accept equal timestamps and reject backward moves.
- **Decisions.** Probabilities range from 0 to 10,000 basis points. The engine checks loss first and samples duplication only for survivors. Each direction has separate random streams for loss and duplication.
- **Delivery.** Every accepted input gets a unique ID within the simulation, including dropped packets. `receive()` returns ready deliveries in submission order across both directions. All surviving packets are currently ready immediately.
- **Recording.** `set_recording(true)` records the input ID, direction, tick, and decision. `take_records()` transfers the records to the caller and leaves recording enabled. Drain records and deliveries regularly during long runs to limit memory use.

## Reproducibility

With the same engine version, profile, seed, initial state, and ordered inputs, the simulation produces the same decisions. A seed alone cannot reproduce live socket timing or application behavior. Decision records contain no payload bytes, so keep the input packets or a way to regenerate them.

## Roadmap

The next milestones cover delay and jitter, bounded scheduling, and replay from versioned decision logs. A live UDP adapter and CLI will follow. See [DESIGN.md](DESIGN.md) for the proposed behavior and acceptance criteria.

## Development checks

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```
