# Architecture decision records

Each decision, what forced it, and what it costs. The design ([`../DESIGN.md`](../DESIGN.md)) says how the pieces fit;
these say why each is the way it is. All were accepted by the owner on 2026-12-25 with the design's decisions O1 to O10.

| ADR | status | decides |
|---|---|---|
| [ADR-ArmsCountThroughRecords](ADR-ArmsCountThroughRecords.md) | Accepted | an arm is a collaborator typed by a trait; a record's arms count for its holder, so bundling them hides nothing (O1) |
| [ADR-ACrossingIsAPathWritingTwoArms](ADR-ACrossingIsAPathWritingTwoArms.md) | Accepted, amended in 0.1.1 and 0.1.2 | a crossing is a path writing two arms, read from the receivers, so a dispatch is a route and a read never crosses (O2, O3, O5) |
| [ADR-RefusedWhenReached](ADR-RefusedWhenReached.md) | Accepted | crossings and the knot refused at thresholds whose value is the first refused, arms reported, a baseline that only falls, composition roots exempt from crossings (O4, O6, O7) |
| [ADR-EveryRefusalProposesAMove](ADR-EveryRefusalProposesAMove.md) | Accepted | every refused body comes with its pairs and the moves that would unwind it, each scored before it is made |
| [ADR-ReadWithSyn](ADR-ReadWithSyn.md) | Accepted, amended in 0.1.1 | the bodies read with syn, hand-offs followed within the crate, no semantic index (O9) |
