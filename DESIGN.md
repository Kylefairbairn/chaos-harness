# Chaos Simulation Harness

Draft for v0.1 · Host-side Rust library · Two UDP endpoints

## Purpose

Turn an intermittent network failure into a regression test. Save the delivery
pattern that stalled a push-to-talk jitter buffer, supply the same frames from
a fixture, and assert that the buffer recovers after a fix.

The working hypothesis is that developers want a short path from an observed
failure to a portable test. Validate it by checking a small trace and synthetic
packet fixture into a repository and running the test offline in CI.

[TickChaos](https://github.com/mirotvoretts/tickchaos) addresses market-data testing.
[quinn-netem](https://docs.rs/quinn-netem/latest/quinn_netem/engine/struct.Impairer.html)
exposes a reusable decision engine alongside its Quinn integration. Use it
for comparison. Building our own models is a learning goal.

## Reproducibility contract

| Level | Guarantee |
| --- | --- |
| Decision | Identical ordered inputs produce identical impairment decisions. |
| Simulation | The same decisions produce identical admission outcomes, delivery order and virtual release times under the same scheduling rules. |
| Application | Outside the guarantee. Socket timing, OS scheduling and peers can vary. |

For generation, fix the rules version, engine and RNG versions, profile, seed,
queue limits, initial state and ordered input sequence. Each input specifies
direction, tick and length. Equal bytes are also required for identical
fingerprints and delivered bytes. Start empty at tick zero. Compare complete
runs after draining all scheduled events.

For replay, supply a supported trace and matching packet fixture. No RNG is
needed. A live capture describes what the proxy observed and scheduled.
It cannot establish what the remote application received.

## Architecture

    Test fixture or future Tokio adapter
                    |
             Simulation core ---> trace records ---> JSONL writer
                    |
             Decision source
             /             \
       Seeded models     Trace replay

The caller supplies time and owns I/O. The core owns packet identity,
admission, virtual time, scheduling and delivery. It emits records in memory.
Serialization and files live outside the core. No Tokio, sockets, threads
or system clock are required.

The engine receives metadata and proposes zero or more deliveries. Only
the core applies capacity limits. Replay supplies recorded proposals and
checks actual outcomes against the trace. This exercises the scheduler
during regression tests. Introduce a trait when the second source makes
the shared interface clear.

## Proposed v0.1 semantics

- One tick is one microsecond. Reject backward time without changing state.
  Reject arithmetic overflow. Never wrap time or identifiers.
- Sending at T first advances to T, releasing previous submissions due through
  T. Then evaluate the new input. Zero-delay copies are due immediately.
- Assign a global input ID and per-direction sequence starting at zero,
  including inputs lost by the model. Order deliveries by
  `(release_tick, input_id, copy_index)`. Receive reports the scheduled
  tick even when the caller advances past it.
- Start with one shared profile and separate deterministic streams per
  direction and model. Version the established seeded RNG, stream derivation
  and integer probability thresholds before freezing fixtures.
- Evaluate loss once per original. For survivors, optionally create one
  duplicate. Sample nonnegative delay independently for each copy. Variable
  delay can reorder packets without an explicit swapping model.
- Bound pending future deliveries by a configurable count per direction.
  Admit the original first. Drop each new future copy that exceeds capacity.
  Immediate copies bypass the limit. Due events leave the pending queue
  when time advances, even if the caller has yet to receive them.
- Consumers must drain ready events and trace records to bound total memory.
  The pending count alone places no bound on retained output or payload bytes.

## Provisional API

These signatures describe behavior for review. The developer chooses the
Rust types, storage, errors and construction API for replay.

```rust
// Illustrative signatures only
fn new(profile: Profile, seed: u64) -> Result<Self, ConfigError>;
fn send(&mut self, direction: Direction, packet: Packet, at: Tick)
    -> Result<InputId, SimError>;
fn advance_to(&mut self, at: Tick) -> Result<(), SimError>;
fn receive(&mut self) -> Option<Delivery>;
fn next_release(&self) -> Option<Tick>;
fn take_records(&mut self) -> Vec<Record>;
fn finish_replay(&self) -> Result<(), ReplayError>;
```

Packets own their bytes. Deliveries include direction, input ID, copy index,
scheduled tick and packet. Loss and queue drops are valid outcomes.
Recording is opt-in and independent of receiving deliveries.

## Recording and replay

Use versioned UTF-8 JSON Lines with fixed field order, decimal integers and
LF endings. The header names the schema and rules versions, tick unit,
initial state, queue limits, fingerprint algorithm, profile, seed and
engine/RNG identifiers. Record one line per input. End with a required
footer containing the input count to detect truncation.

Example with a placeholder fingerprint and one free slot

```json
{"input_id":7,"direction":"AtoB","seq":4,"tick":100,"size":80,"fingerprint":"<digest>","model_loss":false,"copies":[{"copy_index":0,"release_tick":140,"outcome":"admitted"},{"copy_index":1,"release_tick":150,"outcome":"queue_full"}]}
```

Model loss yields an empty copies list. A pass has one admitted copy released
at the input tick. Reordering follows from release times. Copy outcomes keep
model loss distinct from queue overflow.

Use a stable full-payload digest for mismatch detection. Payloads stay out
of the log by default. A digest cannot reconstruct audio. Supply original
bytes separately or regenerate a matching synthetic fixture. Fresh encrypted
sessions may produce different bytes. Test the jitter buffer at a boundary
where frame bytes can be reproduced.

Validate schema, rules, ordering, copy indices and timestamps. Match each
input's identity, direction, tick, length and digest before applying its
record. Stop at the first mismatch and report input ID and differing field.
Reject extra inputs, unused records, missing footers and inconsistent counts.

## Invariants and regression cases

1. Logging on and off yields identical deliveries. Identical recorded runs
   produce byte-identical logs under the same format version.
2. Toggling duplication preserves original model loss selections. Capacity
   drops may change. Reverse traffic cannot perturb forward model draws.
3. Extra advances and different receive polling frequencies preserve the
   ordered delivery sequence for the same input schedule.
4. At capacity one, schedule A for tick 10. Send B at tick 10 for tick 20
   without receiving A. B must be admitted. Receive A before B.
5. With one free slot and two delayed copies, admit copy zero and record
   overflow for copy one. Replay both outcomes with zero RNG calls.
6. Equal release ticks across directions follow global input order, then
   copy index. A rejected backward advance leaves subsequent output unchanged.

## Milestones and acceptance criteria

| Release | Milestone | Evidence of completion |
| --- | --- | --- |
| 0.1 | 1. Virtual time and pass-through | Send A→B, B→A and A→B at tick 10. Receive all three in submission order with tick 10, then none. Reject tick 9. |
| 0.1 | 2. Loss and duplication | Test 0% and 100% boundaries, repeat seeded traces and verify independent streams and logging invariance. |
| 0.1 | 3. Delay and scheduling | Force reordering and ties. Pass the capacity and time-step cases above. |
| 0.1 | 4. Record and replay | Check in a fixture and trace. Reproduce deliveries without RNG calls. Reject changed bytes, missing or extra inputs and truncated traces. |
| 0.2 | 5. Tokio adapter and CLI | Forward loopback traffic both ways and release delayed packets during input silence. Keep wall-clock timing out of exact assertions. |
| 0.3 | 6. Rate limits, burst loss and outages | Test refill boundaries, burst transitions and blackout edges. Rerun prior invariants. |
| 0.4 | 7. Audio and benchmarks | Assert recovery against a recorded scenario. Measure throughput, peak memory and scheduling cost as load grows. |
| 1.0 | Stable release | Document API compatibility, trace support and reproducibility across supported targets. |

At milestones 2, 3 and 6 compare overlapping models with quinn-netem using
equivalent inputs and predeclared statistical tolerances. Use hand-computed
examples for correctness. Different engines may select different packets.

## Outside v0.1

Live sockets, Tokio, CLI, multiple peer pairs, protocol parsing, payload
corruption, bandwidth shaping, burst models, blackouts, application-level
determinism and performance tuning are deferred. The first release is complete
when the offline regression fixture passes milestone 4.
